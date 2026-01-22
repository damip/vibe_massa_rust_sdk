//! Massa blockchain types and Args serialization for smart contracts.
//!
//! This crate provides types and serialization utilities for Massa smart contracts:
//!
//! - [`Args`]: A compact, deterministic format for smart-contract call parameters,
//!   compatible with the AssemblyScript `Args` encoding used by the Massa runtime
//!   and `massa-web3`.
//! - [`U256`]: A 256-bit unsigned integer type compatible with Massa's AS `u256`.
//!
//! # Format overview
//! - Numbers are little-endian.
//! - Strings are UTF-8 with a u32 length prefix.
//! - Byte arrays are length-prefixed.
//! - Arrays encode length followed by elements.
//!
//! # Example
//!
//! ```rust
//! use massa_types::{Args, U256};
//!
//! // Using Args for serialization
//! let mut args = Args::new();
//! args.add_u64(10).add_string("hello").add_bool(true);
//! let bytes = args.into_bytes();
//!
//! let mut decoded = Args::from_bytes(bytes);
//! let value = decoded.next_u64().unwrap();
//! let label = decoded.next_string().unwrap();
//! let flag = decoded.next_bool().unwrap();
//!
//! assert_eq!(value, 10);
//! assert_eq!(label, "hello");
//! assert!(flag);
//!
//! // Using U256 for large integers
//! let a = U256::from(1000u64);
//! let b = U256::from(2000u64);
//! let sum = a + b;
//! assert_eq!(sum, U256::from(3000u64));
//! ```
//!
//! # U256 with Args
//!
//! ```rust
//! use massa_types::{Args, U256};
//!
//! let mut args = Args::new();
//! args.add_u256(U256::from(1_000_000_000_000u64));
//! let bytes = args.into_bytes();
//!
//! let mut decoded = Args::from_bytes(bytes);
//! let value = decoded.next_u256().unwrap();
//! assert_eq!(value, U256::from(1_000_000_000_000u64));
//! ```
//!
//! # Error handling
//! Most `next_*` methods return `Result<T, ArgsError>`. Use `must_next`
//! if you want a panic with a field label for faster debugging.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

mod args;
mod u256;

pub use args::{Args, ArgsError};
pub use u256::U256;
