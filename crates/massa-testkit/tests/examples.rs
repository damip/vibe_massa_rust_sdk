use std::fs;
use std::path::PathBuf;

use massa_testkit::TestRuntime;
use massa_types::Args;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn args_demo_process() {
    let targets = ["wasm32v1-none", "wasm32-unknown-unknown"];
    let mut wasm_path = None;
    for target in targets {
        let path = workspace_root().join(format!("target/{}/release/args_demo.wasm", target));
        if path.exists() {
            wasm_path = Some(path);
            break;
        }
    }

    let wasm_path = wasm_path.expect("missing wasm: build args-demo for wasm32v1-none");
    let wasm = fs::read(wasm_path).expect("read wasm");
    let runtime = TestRuntime::new();

    let mut args = Args::new();
    args.add_u64(5)
        .add_u64(7)
        .add_string("demo")
        .add_bytes(b"payload");

    let response = runtime
        .execute(&wasm, "process", &args.into_bytes())
        .expect("runtime execute");

    let mut out = Args::from_bytes(response.ret);
    let sum = out.next_u64().expect("sum");
    let hash = out.next_bytes().expect("hash");
    let label = out.next_string().expect("label");

    assert_eq!(sum, 12);
    assert_eq!(hash.len(), 32);
    assert_eq!(label, "demo:12");

    let events = runtime.interface.events();
    assert!(events.iter().any(|e| e.contains("sum=12")));
}
