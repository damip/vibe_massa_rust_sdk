//! Massa smart-contract SDK.
//!
//! This crate mirrors the AssemblyScript ABI and memory layout used by the
//! Massa runtime. It is `no_std`, uses a bump allocator, and exposes ABI
//! helpers for contract-to-host and contract-to-contract interactions.
//!
//! # Getting started
//!
//! Use the `massa_export` macro and `Args` to decode inputs and encode outputs.
//! A typical smart contract function looks like:
//!
//! ```rust,no_run
//! // In your lib.rs with #![no_std]
//! // use massa_export::massa_export;
//! // use massa_sc_sdk::{abi, Args};
//! //
//! // #[massa_export]
//! // pub fn add(binary_args: &[u8]) -> Vec<u8> {
//! //     let mut args = Args::from_bytes(binary_args.to_vec());
//! //     let a = args.next_u64().unwrap();
//! //     let b = args.next_u64().unwrap();
//! //     abi::generate_event(&format!("sum={}", a + b));
//! //     let mut out = Args::new();
//! //     out.add_u64(a + b);
//! //     out.into_bytes()
//! // }
//! ```
//!
//! # Using Args for serialization
//!
//! The `Args` type (re-exported from `massa_types`) handles argument encoding:
//!
//! ```rust
//! use massa_sc_sdk::Args;
//!
//! // Serialize arguments
//! let mut args = Args::new();
//! args.add_u64(42).add_string("hello");
//! let bytes = args.into_bytes();
//!
//! // Deserialize them back
//! let mut reader = Args::from_bytes(bytes);
//! assert_eq!(reader.next_u64().unwrap(), 42);
//! assert_eq!(reader.next_string().unwrap(), "hello");
//! ```
//!
//! # Using U256 for large integers
//!
//! The `U256` type provides 256-bit unsigned integers:
//!
//! ```rust
//! use massa_sc_sdk::U256;
//!
//! let a = U256::from(1_000_000_u64);
//! let b = U256::from(2_000_000_u64);
//! let sum = a + b;
//! assert_eq!(sum, U256::from(3_000_000_u64));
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
mod panic_impl {
    use alloc::format;
    use crate::memory::alloc_string;

    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        fn abort(message: i32, filename: i32, line: i32, col: i32);
    }

    #[panic_handler]
    fn panic_handler(info: &core::panic::PanicInfo) -> ! {
        // Format the panic message using Display trait
        let message = format!("{}", info.message());

        // Extract location if available
        let (filename, line, col) = if let Some(loc) = info.location() {
            (loc.file(), loc.line() as i32, loc.column() as i32)
        } else {
            ("unknown", 0, 0)
        };

        // Allocate AS strings and call abort
        let msg_ptr = alloc_string(&message);
        let file_ptr = alloc_string(filename);

        unsafe {
            abort(msg_ptr, file_ptr, line, col);
        }

        // Should not reach here, but satisfy the never-returning type
        core::arch::wasm32::unreachable()
    }
}
