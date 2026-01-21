# Massa Rust smart contracts (AS-compatible)

This workspace provides a Rust drop-in for the current AssemblyScript smart-contract runtime.
It is designed to be call-compatible with AssemblyScript contracts while giving Rust developers
high performance and a smooth DX.

Current crates:

- `massa-sc-sdk`: no-std SDK with AS-compatible ABI and memory layout
- `massa-export`: proc-macro to export Rust functions without `no_mangle` or pointer juggling
- `massa-args`: shared Args serialization compatible with AS/JS
- `massa-cli`: deploy/call/events tooling in Rust (JSON-RPC)
- `massa-testkit`: test framework that runs contracts with `massa-sc-runtime`
- `examples/*`: ready-to-build contracts

Key constraints supported:
- AS ABI compatibility (imports, string encoding, buffer layout)
- no-std contracts
- stub, non-deallocating allocator
- exported functions take `&[u8]` and return `Vec<u8>`

## Welcome

If you are new here, start with:

- Build + deploy in `## Quick start`
- Contract authoring in `## Writing a contract`
- Runtime testing in `## Testing with massa-sc-runtime`
- Rustdoc entry point: `cargo doc --workspace --no-deps --open`

This repository contains:

- A no-std SDK that mirrors the AssemblyScript memory model and ABI
- A procedural macro that removes the need for `#[no_mangle]`/FFI boilerplate
- A shared `Args` encoder/decoder compatible with `massa-web3` and AS
- A lightweight Rust CLI for deploy/call/events (JSON-RPC)
- A runtime testkit that runs contracts against `massa-sc-runtime`

## Quick start`
- Contract authoring in `## Writing a contract`
- Runtime testing in `## Testing with massa-sc-runtime`
- Rustdoc entry point: `cargo doc --workspace --no-deps --open`

This repository contains:

- A no-std SDK that mirrors the AssemblyScript memory model and ABI
- A procedural macro that removes the need for `#[no_mangle]`/FFI boilerplate
- A shared `Args` encoder/decoder compatible with `massa-web3` and AS
- A lightweight Rust CLI for deploy/call/events (JSON-RPC)
- A runtime testkit that runs contracts against `massa-sc-runtime`

## Quick start`
- Contract authoring in `## Writing a contract`
- Runtime testing in `## Testing with massa-sc-runtime`
- Rustdoc entry point: `cargo doc --workspace --no-deps --open`

This repository contains:

- A no-std SDK that mirrors the AssemblyScript memory model and ABI
- A procedural macro that removes the need for `#[no_mangle]`/FFI boilerplate
- A shared `Args` encoder/decoder compatible with `massa-web3` and AS
- A lightweight Rust CLI for deploy/call/events (JSON-RPC)
- A runtime testkit that runs contracts against `massa-sc-runtime`

## Quick start`
- Contract authoring in `## Writing a contract`
- Runtime testing in `## Testing with massa-sc-runtime`
- Rustdoc entry point: `cargo doc --workspace --no-deps --open`

This repository contains:

- A no-std SDK that mirrors the AssemblyScript memory model and ABI
- A procedural macro that removes the need for `#[no_mangle]`/FFI boilerplate
- A shared `Args` encoder/decoder compatible with `massa-web3` and AS
- A lightweight Rust CLI for deploy/call/events (JSON-RPC)
- A runtime testkit that runs contracts against `massa-sc-runtime`


## Quick start

### 1) Build examples (MVP wasm)

```bash
rustup target add wasm32v1-none
cargo build -p hello-world --release --target wasm32v1-none
cargo build -p args-demo --release --target wasm32v1-none
```

WASM output is in `target/wasm32v1-none/release/`.
The AS runtime rejects reference-types; `wasm32v1-none` avoids them.

### 2) Build Args (optional helper)

```bash
cargo run -p massa-cli -- args \
  --arg string:Massa \
  --out ./constructor.args
```

### 3) Deploy on buildnet

```bash
cargo run -p massa-cli -- deploy \
  --rpc https://buildnet.massa.net/api/v2 \
  --private-key S1kgnH7urzKbS21t1QaJpA9jySEqGeVfXE5kym1syHUmYVcSUTd \
  --bytecode target/wasm32v1-none/release/hello_world.wasm \
  --args-file ./constructor.args \
  --coins 1 \
  --wait-final
```
```

Note: `massa-cli deploy` strips custom WASM sections by default (`--strip`).

### 4) Call a function

```bash
cargo run -p massa-cli -- args --arg string:"hello" --out ./call.args
cargo run -p massa-cli -- call \
  --rpc https://buildnet.massa.net/api/v2 \
  --private-key S1kgnH7urzKbS21t1QaJpA9jySEqGeVfXE5kym1syHUmYVcSUTd \
  --target <CONTRACT_ADDRESS> \
  --function set_message \
  --args-file ./call.args \
  --coins 0
```

### 5) Read events

```bash
cargo run -p massa-cli -- events \
  --rpc https://buildnet.massa.net/api/v2 \
  --operation-id <OPERATION_ID> \
  --final-only
```

## Writing a contract

Use `massa_export` and `massa-sc-sdk`:

```rust
#![no_std]
extern crate alloc;

use massa_export::massa_export;
use massa_sc_sdk::{abi, Args};

#[massa_export]
pub fn process(binary_args: &[u8]) -> alloc::vec::Vec<u8> {
    let mut args = Args::from_bytes(binary_args.to_vec());
    let a = args.next_u64().unwrap();
    let b = args.next_u64().unwrap();

    let sum = a + b;
    abi::generate_event(&format!("sum={}", sum));

    let mut out = Args::new();
    out.add_u64(sum);
    out.into_bytes()
}
```

### Init a new contract

```bash
cargo new --lib my-contract
```

`Cargo.toml`:

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
massa-sc-sdk = { path = "../crates/massa-sc-sdk", default-features = false, features = ["panic-abort"] }
massa-export = { path = "../crates/massa-export" }
```

Build:

```bash
cargo build -p my-contract --release --target wasm32v1-none
```

### Notes on encoding

- ABI strings are UTF-16 (AssemblyScript). The SDK handles conversions for host calls.
- `Args` strings are UTF-8, matching AS/JS serialization.

## Testing with `massa-sc-runtime`

`massa-testkit` executes WASM directly via the runtime:

```rust
use massa_testkit::TestRuntime;
use massa_args::Args;

let wasm = std::fs::read("target/wasm32v1-none/release/args_demo.wasm")?;
let mut args = Args::new();
args.add_u64(1).add_u64(2).add_string("demo").add_bytes(b"abc");

let runtime = TestRuntime::new();
let response = runtime.execute(&wasm, "process", &args.into_bytes())?;
```

## Project layout

Crates and examples:

- `crates/massa-sc-sdk`: AS-compatible SDK + allocator
- `crates/massa-export`: `#[massa_export]` macro
- `crates/massa-args`: shared serialization
- `crates/massa-cli`: deploy/call/events in Rust (JSON-RPC)
- `crates/massa-testkit`: runtime test framework
- `examples/hello-world`: minimal storage + event flow
- `examples/args-demo`: multi-args + ABI hashing + event example

Rustdoc entry points:

- `massa_sc_sdk` module docs: ABI, storage, context, memory
- `massa_args` for serialization details
- `massa_export` for macro usage
- `massa_cli` for deploy/call/events usage
- `massa_testkit` for runtime testing


## Compatibility

- Works with the current AS runtime in `massa-sc-runtime`
- No extra 0x00 prefix added to WASM (WASM magic already starts with 0x00)


## Generate docs

```bash
cargo doc --workspace --no-deps --open
```
