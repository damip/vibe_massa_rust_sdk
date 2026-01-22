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

mod u256;

pub use u256::U256;

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::convert::TryFrom;

#[derive(Debug, Clone, PartialEq, Eq)]
/// Errors that can occur while decoding arguments.
pub enum ArgsError {
    /// Tried to read past the end of the buffer.
    OutOfRange(&'static str),
    /// String was not valid UTF-8.
    InvalidUtf8,
    /// Array length didn't match expected element size.
    InvalidLength,
}

impl core::fmt::Display for ArgsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::OutOfRange(label) => write!(f, "out of range while reading {}", label),
            Self::InvalidUtf8 => write!(f, "invalid utf8 string"),
            Self::InvalidLength => write!(f, "invalid length"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ArgsError {}

/// Builder/reader for serialized call arguments.
///
/// This struct provides a compact, deterministic format for smart-contract call
/// parameters, compatible with the AssemblyScript `Args` encoding used by the Massa
/// runtime and `massa-web3`. It allows for easy serialization of various data types
/// into a byte vector and deserialization from it.
///
/// # Examples
///
/// ## Serialization
/// ```rust
/// use massa_types::Args;
///
/// let mut args = Args::new();
/// args.add_u64(10)
///     .add_string("hello")
///     .add_bool(true)
///     .add_bytes(&[1, 2, 3]);
/// let bytes = args.into_bytes();
/// ```
///
/// ## Deserialization
/// ```rust
/// use massa_types::Args;
///
/// let serialized_data = vec![
///     10, 0, 0, 0, 0, 0, 0, 0, // u64: 10
///     5, 0, 0, 0,              // string length: 5
///     104, 101, 108, 108, 111, // string: "hello"
///     1,                       // bool: true
///     3, 0, 0, 0,              // bytes length: 3
///     1, 2, 3,                 // bytes: [1, 2, 3]
/// ];
/// let mut args = Args::from_bytes(serialized_data);
///
/// let val_u64 = args.next_u64().unwrap();
/// let val_string = args.next_string().unwrap();
/// let val_bool = args.next_bool().unwrap();
/// let val_bytes = args.next_bytes().unwrap();
///
/// assert_eq!(val_u64, 10);
/// assert_eq!(val_string, "hello");
/// assert_eq!(val_bool, true);
/// assert_eq!(val_bytes, vec![1, 2, 3]);
/// ```
#[derive(Clone, Debug, Default)]
pub struct Args {
    serialized: Vec<u8>,
    offset: usize,
}

impl Args {
    /// Create an empty argument buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create an Args reader from serialized bytes.
    pub fn from_bytes(serialized: Vec<u8>) -> Self {
        Self {
            serialized,
            offset: 0,
        }
    }

    /// Create an Args reader starting at a given offset.
    pub fn with_offset(serialized: Vec<u8>, offset: usize) -> Self {
        Self { serialized, offset }
    }

    /// Return the current read offset.
    pub fn offset(&self) -> usize {
        self.offset
    }

    /// Return a copy of the serialized bytes.
    pub fn serialize(&self) -> Vec<u8> {
        self.serialized.clone()
    }

    /// Consume and return the serialized bytes.
    pub fn into_bytes(self) -> Vec<u8> {
        self.serialized
    }

    /// Append a `u8` value.
    pub fn add_u8(&mut self, value: u8) -> &mut Self {
        self.serialized.push(value);
        self
    }

    /// Append a `bool` value as 0/1.
    pub fn add_bool(&mut self, value: bool) -> &mut Self {
        self.serialized.push(value as u8);
        self
    }

    /// Append a `u16` value (little-endian).
    pub fn add_u16(&mut self, value: u16) -> &mut Self {
        self.serialized.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// Append an `i16` value (little-endian).
    pub fn add_i16(&mut self, value: i16) -> &mut Self {
        self.serialized.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// Append a `u32` value (little-endian).
    pub fn add_u32(&mut self, value: u32) -> &mut Self {
        self.serialized.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// Append an `i32` value (little-endian).
    pub fn add_i32(&mut self, value: i32) -> &mut Self {
        self.serialized.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// Append a `u64` value (little-endian).
    pub fn add_u64(&mut self, value: u64) -> &mut Self {
        self.serialized.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// Append an `i64` value (little-endian).
    pub fn add_i64(&mut self, value: i64) -> &mut Self {
        self.serialized.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// Append a `u128` value (little-endian).
    pub fn add_u128(&mut self, value: u128) -> &mut Self {
        self.serialized.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// Append an `i128` value (little-endian).
    pub fn add_i128(&mut self, value: i128) -> &mut Self {
        self.serialized.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// Append a `U256` value (32 bytes, little-endian).
    ///
    /// Compatible with Massa's `u256.toStaticBytes()`.
    pub fn add_u256(&mut self, value: U256) -> &mut Self {
        self.serialized.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// Append an `f32` value (IEEE-754, little-endian).
    pub fn add_f32(&mut self, value: f32) -> &mut Self {
        self.serialized
            .extend_from_slice(&value.to_bits().to_le_bytes());
        self
    }

    /// Append an `f64` value (IEEE-754, little-endian).
    pub fn add_f64(&mut self, value: f64) -> &mut Self {
        self.serialized
            .extend_from_slice(&value.to_bits().to_le_bytes());
        self
    }

    /// Append a length-prefixed byte slice.
    pub fn add_bytes(&mut self, value: &[u8]) -> &mut Self {
        let len = u32::try_from(value.len()).unwrap_or(u32::MAX);
        self.add_u32(len);
        self.serialized.extend_from_slice(value);
        self
    }

    /// Append a UTF-8 string (length-prefixed).
    pub fn add_string(&mut self, value: &str) -> &mut Self {
        let bytes = value.as_bytes();
        let len = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
        self.add_u32(len);
        self.serialized.extend_from_slice(bytes);
        self
    }

    /// Append an array of UTF-8 strings.
    ///
    /// ```rust
    /// use massa_types::Args;
    ///
    /// let mut args = Args::new();
    /// args.add_string_array(&["a".to_string(), "b".to_string()]);
    /// ```
    pub fn add_string_array(&mut self, value: &[String]) -> &mut Self {
        let mut content: Vec<u8> = Vec::new();
        for s in value {
            let bytes = s.as_bytes();
            let len = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
            content.extend_from_slice(&len.to_le_bytes());
            content.extend_from_slice(bytes);
        }
        let total_len = u32::try_from(content.len()).unwrap_or(u32::MAX);
        self.add_u32(total_len);
        self.serialized.extend_from_slice(&content);
        self
    }

    /// Append a length-prefixed `u8` array.
    pub fn add_u8_array(&mut self, value: &[u8]) -> &mut Self {
        self.add_bytes(value)
    }

    /// Append a length-prefixed `u32` array.
    pub fn add_u32_array(&mut self, value: &[u32]) -> &mut Self {
        let mut content = Vec::with_capacity(value.len() * 4);
        for v in value {
            content.extend_from_slice(&v.to_le_bytes());
        }
        self.add_bytes(&content)
    }

    /// Append a length-prefixed `u64` array.
    pub fn add_u64_array(&mut self, value: &[u64]) -> &mut Self {
        let mut content = Vec::with_capacity(value.len() * 8);
        for v in value {
            content.extend_from_slice(&v.to_le_bytes());
        }
        self.add_bytes(&content)
    }

    /// Append a length-prefixed `i32` array.
    pub fn add_i32_array(&mut self, value: &[i32]) -> &mut Self {
        let mut content = Vec::with_capacity(value.len() * 4);
        for v in value {
            content.extend_from_slice(&v.to_le_bytes());
        }
        self.add_bytes(&content)
    }

    /// Append a length-prefixed `i64` array.
    pub fn add_i64_array(&mut self, value: &[i64]) -> &mut Self {
        let mut content = Vec::with_capacity(value.len() * 8);
        for v in value {
            content.extend_from_slice(&v.to_le_bytes());
        }
        self.add_bytes(&content)
    }

    /// Append a length-prefixed `U256` array.
    pub fn add_u256_array(&mut self, value: &[U256]) -> &mut Self {
        let mut content = Vec::with_capacity(value.len() * 32);
        for v in value {
            content.extend_from_slice(&v.to_le_bytes());
        }
        self.add_bytes(&content)
    }

    /// Read the next `u8` value.
    pub fn next_u8(&mut self) -> Result<u8, ArgsError> {
        if self.offset + 1 > self.serialized.len() {
            return Err(ArgsError::OutOfRange("u8"));
        }
        let value = self.serialized[self.offset];
        self.offset += 1;
        Ok(value)
    }

    /// Read the next `bool` value.
    pub fn next_bool(&mut self) -> Result<bool, ArgsError> {
        Ok(self.next_u8()? != 0)
    }

    /// Read the next `u16` value.
    pub fn next_u16(&mut self) -> Result<u16, ArgsError> {
        self.read_fixed(2, "u16", u16::from_le_bytes)
    }

    /// Read the next `i16` value.
    pub fn next_i16(&mut self) -> Result<i16, ArgsError> {
        self.read_fixed(2, "i16", i16::from_le_bytes)
    }

    /// Read the next `u32` value.
    pub fn next_u32(&mut self) -> Result<u32, ArgsError> {
        self.read_fixed(4, "u32", u32::from_le_bytes)
    }

    /// Read the next `i32` value.
    pub fn next_i32(&mut self) -> Result<i32, ArgsError> {
        self.read_fixed(4, "i32", i32::from_le_bytes)
    }

    /// Read the next `u64` value.
    pub fn next_u64(&mut self) -> Result<u64, ArgsError> {
        self.read_fixed(8, "u64", u64::from_le_bytes)
    }

    /// Read the next `i64` value.
    pub fn next_i64(&mut self) -> Result<i64, ArgsError> {
        self.read_fixed(8, "i64", i64::from_le_bytes)
    }

    /// Read the next `u128` value.
    pub fn next_u128(&mut self) -> Result<u128, ArgsError> {
        self.read_fixed(16, "u128", u128::from_le_bytes)
    }

    /// Read the next `i128` value.
    pub fn next_i128(&mut self) -> Result<i128, ArgsError> {
        self.read_fixed(16, "i128", i128::from_le_bytes)
    }

    /// Read the next `U256` value (32 bytes, little-endian).
    ///
    /// Compatible with Massa's `u256.fromUint8ArrayLE()`.
    pub fn next_u256(&mut self) -> Result<U256, ArgsError> {
        self.read_fixed(32, "u256", U256::from_le_bytes)
    }

    /// Read the next `f32` value.
    pub fn next_f32(&mut self) -> Result<f32, ArgsError> {
        self.read_fixed(4, "f32", |bytes| f32::from_bits(u32::from_le_bytes(bytes)))
    }

    /// Read the next `f64` value.
    pub fn next_f64(&mut self) -> Result<f64, ArgsError> {
        self.read_fixed(8, "f64", |bytes| f64::from_bits(u64::from_le_bytes(bytes)))
    }

    /// Read the next length-prefixed byte array.
    pub fn next_bytes(&mut self) -> Result<Vec<u8>, ArgsError> {
        let length = self.next_u32()? as usize;
        if self.offset + length > self.serialized.len() {
            return Err(ArgsError::OutOfRange("bytes"));
        }
        let data = self.serialized[self.offset..self.offset + length].to_vec();
        self.offset += length;
        Ok(data)
    }

    /// Read the next UTF-8 string.
    pub fn next_string(&mut self) -> Result<String, ArgsError> {
        let bytes = self.next_bytes()?;
        String::from_utf8(bytes).map_err(|_| ArgsError::InvalidUtf8)
    }

    /// Read a length-prefixed `u32` array.
    pub fn next_u32_array(&mut self) -> Result<Vec<u32>, ArgsError> {
        let bytes = self.next_bytes()?;
        if bytes.len() % 4 != 0 {
            return Err(ArgsError::InvalidLength);
        }
        let mut out = Vec::with_capacity(bytes.len() / 4);
        for chunk in bytes.chunks_exact(4) {
            out.push(u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
        }
        Ok(out)
    }

    /// Read a length-prefixed `u64` array.
    pub fn next_u64_array(&mut self) -> Result<Vec<u64>, ArgsError> {
        let bytes = self.next_bytes()?;
        if bytes.len() % 8 != 0 {
            return Err(ArgsError::InvalidLength);
        }
        let mut out = Vec::with_capacity(bytes.len() / 8);
        for chunk in bytes.chunks_exact(8) {
            out.push(u64::from_le_bytes([
                chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7],
            ]));
        }
        Ok(out)
    }

    /// Read a length-prefixed `i32` array.
    pub fn next_i32_array(&mut self) -> Result<Vec<i32>, ArgsError> {
        let bytes = self.next_bytes()?;
        if bytes.len() % 4 != 0 {
            return Err(ArgsError::InvalidLength);
        }
        let mut out = Vec::with_capacity(bytes.len() / 4);
        for chunk in bytes.chunks_exact(4) {
            out.push(i32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
        }
        Ok(out)
    }

    /// Read a length-prefixed `i64` array.
    pub fn next_i64_array(&mut self) -> Result<Vec<i64>, ArgsError> {
        let bytes = self.next_bytes()?;
        if bytes.len() % 8 != 0 {
            return Err(ArgsError::InvalidLength);
        }
        let mut out = Vec::with_capacity(bytes.len() / 8);
        for chunk in bytes.chunks_exact(8) {
            out.push(i64::from_le_bytes([
                chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7],
            ]));
        }
        Ok(out)
    }

    /// Read a length-prefixed `U256` array.
    pub fn next_u256_array(&mut self) -> Result<Vec<U256>, ArgsError> {
        let bytes = self.next_bytes()?;
        if bytes.len() % 32 != 0 {
            return Err(ArgsError::InvalidLength);
        }
        let mut out = Vec::with_capacity(bytes.len() / 32);
        for chunk in bytes.chunks_exact(32) {
            let mut arr = [0u8; 32];
            arr.copy_from_slice(chunk);
            out.push(U256::from_le_bytes(arr));
        }
        Ok(out)
    }

    /// Read a length-prefixed string array.
    ///
    /// ```rust
    /// use massa_types::Args;
    ///
    /// let mut args = Args::new();
    /// args.add_string_array(&["a".to_string(), "b".to_string()]);
    /// let bytes = args.into_bytes();
    ///
    /// let mut decoded = Args::from_bytes(bytes);
    /// let values = decoded.next_string_array().unwrap();
    /// assert_eq!(values, vec!["a".to_string(), "b".to_string()]);
    /// ```
    pub fn next_string_array(&mut self) -> Result<Vec<String>, ArgsError> {
        let total = self.next_u32()? as usize;
        if self.offset + total > self.serialized.len() {
            return Err(ArgsError::OutOfRange("string array"));
        }
        let end = self.offset + total;
        let mut values = Vec::new();
        while self.offset < end {
            let len = self.next_u32()? as usize;
            if self.offset + len > self.serialized.len() {
                return Err(ArgsError::OutOfRange("string array element"));
            }
            let slice = &self.serialized[self.offset..self.offset + len];
            let value = core::str::from_utf8(slice)
                .map_err(|_| ArgsError::InvalidUtf8)?
                .to_string();
            self.offset += len;
            values.push(value);
        }
        Ok(values)
    }

    /// Read a value and panic with a field name on error.
    pub fn must_next<T>(
        &mut self,
        field: &'static str,
        f: impl FnOnce(&mut Self) -> Result<T, ArgsError>,
    ) -> T {
        match f(self) {
            Ok(value) => value,
            Err(_) => panic!("Can't deserialize {field}"),
        }
    }

    fn read_fixed<const N: usize, T>(
        &mut self,
        size: usize,
        label: &'static str,
        decode: impl FnOnce([u8; N]) -> T,
    ) -> Result<T, ArgsError> {
        if self.offset + size > self.serialized.len() {
            return Err(ArgsError::OutOfRange(label));
        }
        let mut bytes = [0u8; N];
        bytes.copy_from_slice(&self.serialized[self.offset..self.offset + size]);
        self.offset += size;
        Ok(decode(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_u256_roundtrip() {
        let mut args = Args::new();
        let original = U256::from(0x123456789ABCDEF0u64);
        args.add_u256(original);
        let bytes = args.into_bytes();
        assert_eq!(bytes.len(), 32);

        let mut decoded = Args::from_bytes(bytes);
        let recovered = decoded.next_u256().unwrap();
        assert_eq!(original, recovered);
    }

    #[test]
    fn test_u256_array_roundtrip() {
        let mut args = Args::new();
        let values = vec![U256::from(100u64), U256::from(200u64), U256::from(300u64)];
        args.add_u256_array(&values);
        let bytes = args.into_bytes();

        let mut decoded = Args::from_bytes(bytes);
        let recovered = decoded.next_u256_array().unwrap();
        assert_eq!(values, recovered);
    }

    #[test]
    fn test_basic_roundtrip() {
        let mut args = Args::new();
        args.add_u64(10).add_string("hello").add_bool(true);
        let bytes = args.into_bytes();

        let mut decoded = Args::from_bytes(bytes);
        assert_eq!(decoded.next_u64().unwrap(), 10);
        assert_eq!(decoded.next_string().unwrap(), "hello");
        assert!(decoded.next_bool().unwrap());
    }
}
