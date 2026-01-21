//! Datastore helpers for current address.
//!
//! These functions wrap the host datastore ABI for the current contract
//! address. Keys and values are opaque bytes; use `Args` if you need a
//! structured format.
//!
//! # Example
//! ```rust,no_run
//! use massa_sc_sdk::storage;
//!
//! storage::set(b"greeting", b"hello");
//! assert!(storage::has(b"greeting"));
//! let value = storage::get(b"greeting");
//! # let _ = value;
//! ```
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::abi;

/// Set a raw datastore value.
pub fn set(key: &[u8], value: &[u8]) {
    abi::storage_set(key, value);
}

/// Get a raw datastore value.
pub fn get(key: &[u8]) -> Vec<u8> {
    abi::storage_get(key)
}

/// Check if a datastore key exists.
pub fn has(key: &[u8]) -> bool {
    abi::storage_has(key)
}

/// Delete a datastore key.
pub fn delete(key: &[u8]) {
    abi::storage_delete(key);
}

/// Append bytes to a datastore key.
pub fn append(key: &[u8], value: &[u8]) {
    abi::storage_append(key, value);
}

/// Set a UTF-8 string value for a key.
pub fn set_str(key: &str, value: &str) {
    set(key.as_bytes(), value.as_bytes());
}

/// Get a UTF-8 string value for a key.
pub fn get_str(key: &str) -> Result<String, core::str::Utf8Error> {
    let bytes = get(key.as_bytes());
    core::str::from_utf8(&bytes).map(|s| s.to_string())
}
