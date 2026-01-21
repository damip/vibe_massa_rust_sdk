#![no_std]

extern crate alloc;

use alloc::format;
use massa_export::massa_export;
use massa_sc_sdk::{Args, abi};

#[massa_export]
pub fn process(binary_args: &[u8]) -> alloc::vec::Vec<u8> {
    let mut args = Args::from_bytes(binary_args.to_vec());

    let a = args.must_next("a", |a| a.next_u64());
    let b = args.must_next("b", |a| a.next_u64());
    let label = args.must_next("label", |a| a.next_string());
    let payload = args.must_next("payload", |a| a.next_bytes());

    let sum = a.saturating_add(b);
    let hash = abi::hash_sha256(&payload);

    abi::generate_event(&format!(
        "process: label={} sum={} payload_len={}",
        label,
        sum,
        payload.len()
    ));

    let mut out = Args::new();
    out.add_u64(sum)
        .add_bytes(&hash)
        .add_string(&format!("{}:{}", label, sum));

    out.into_bytes()
}
