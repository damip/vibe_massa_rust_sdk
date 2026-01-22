//! Massa smart-contract SDK.
//!
//! This crate mirrors the AssemblyScript ABI and memory layout used by the
//! Massa runtime. It is `no_std`, uses a bump allocator, and exposes ABI
//! helpers for contract-to-host and contract-to-contract interactions.
//!
//! # Getting started
//! Use the `massa_export` macro and `Args` to decode inputs and encode outputs.
//!
//! ```rust,ignore
//! #![no_std]
//! extern crate alloc;
//!
//! use massa_export::massa_export;
//! use massa_sc_sdk::{abi, Args};
//!
//! #[massa_export]
//! pub fn add(binary_args: &[u8]) -> alloc::vec::Vec<u8> {
//!     let mut args = Args::from_bytes(binary_args.to_vec());
//!     let a = args.next_u64().unwrap();
//!     let b = args.next_u64().unwrap();
//!
//!     abi::generate_event(&alloc::format!("sum={}", a + b));
//!
//!     let mut out = Args::new();
//!     out.add_u64(a + b);
//!     out.into_bytes()
//! }
//! ```
//!
//! # Modules
//! - `abi`: host calls and contract-to-contract calls
//! - `context`: call stack and execution context helpers
//! - `storage`: datastore helpers for current address
//! - `memory`: AS-compatible allocator and buffer/string helpers
//!
//! # Encoding notes
//! - ABI strings are UTF-16 (AssemblyScript). The SDK handles conversions.
//! - `Args` strings are UTF-8, matching AS/JS serialization.
#![no_std]

extern crate alloc;

pub mod abi;
pub mod context;
pub mod memory;
pub mod storage;

pub use massa_types::{Args, U256};

#[cfg(all(feature = "panic-abort", target_arch = "wasm32"))]
#[panic_handler]
fn panic_handler(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}
