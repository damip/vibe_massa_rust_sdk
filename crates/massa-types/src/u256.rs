//! 256-bit unsigned integer type compatible with Massa's AssemblyScript `u256`.
//!
//! This module provides a [`U256`] type that stores a 256-bit unsigned integer
//! as 32 bytes in little-endian order, matching the serialization format used
//! by Massa's AssemblyScript SDK (`as-bignum`).
//!
//! # Features
//!
//! - Full arithmetic: `+`, `-`, `*`, `/`, `%`
//! - Checked arithmetic: `checked_add`, `checked_sub`, `checked_mul`, `checked_div`
//! - Saturating arithmetic: `saturating_add`, `saturating_sub`, `saturating_mul`
//! - Wrapping arithmetic: `wrapping_add`, `wrapping_sub`, `wrapping_mul`
//! - Bitwise operations: `&`, `|`, `^`, `!`, `<<`, `>>`
//! - Comparisons: `==`, `!=`, `<`, `<=`, `>`, `>=`
//! - Conversions from/to primitive types and byte arrays
//!
//! # Example
//!
//! ```rust
//! use massa_types::U256;
//!
//! let a = U256::from(1000u64);
//! let b = U256::from(2000u64);
//! let sum = a + b;
//! assert_eq!(sum, U256::from(3000u64));
//!
//! // Checked arithmetic
//! let max = U256::MAX;
//! assert!(max.checked_add(U256::ONE).is_none());
//!
//! // Byte serialization (little-endian)
//! let bytes = sum.to_le_bytes();
//! let recovered = U256::from_le_bytes(bytes);
//! assert_eq!(sum, recovered);
//! ```

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::fmt;
use core::ops::{
    Add, AddAssign, BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Div, DivAssign,
    Mul, MulAssign, Not, Rem, RemAssign, Shl, ShlAssign, Shr, ShrAssign, Sub, SubAssign,
};

/// A 256-bit unsigned integer.
///
/// Internally represented as four 64-bit limbs in little-endian order:
/// `limbs[0]` is the least significant, `limbs[3]` is the most significant.
///
/// The byte serialization is little-endian, compatible with Massa's
/// `u256.fromUint8ArrayLE()` and `u256.toStaticBytes()`.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct U256 {
    /// Four 64-bit limbs in little-endian order.
    limbs: [u64; 4],
}

impl U256 {
    /// The zero value.
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    /// assert!(U256::ZERO.is_zero());
    /// assert_eq!(U256::ZERO.to_le_bytes(), [0u8; 32]);
    /// ```
    pub const ZERO: Self = Self {
        limbs: [0, 0, 0, 0],
    };

    /// The value `1`.
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    /// assert_eq!(U256::ONE, U256::from(1u64));
    /// ```
    pub const ONE: Self = Self {
        limbs: [1, 0, 0, 0],
    };

    /// The maximum value (2^256 - 1).
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    /// // MAX has all bits set
    /// assert_eq!(U256::MAX.count_ones(), 256);
    /// // MAX + 1 overflows
    /// assert!(U256::MAX.checked_add(U256::ONE).is_none());
    /// ```
    pub const MAX: Self = Self {
        limbs: [u64::MAX, u64::MAX, u64::MAX, u64::MAX],
    };

    /// The number of bits in this integer type.
    pub const BITS: u32 = 256;

    /// The number of bytes in this integer type.
    pub const BYTES: usize = 32;

    /// Create a U256 from four 64-bit limbs (little-endian order).
    ///
    /// `limbs[0]` is the least significant, `limbs[3]` is the most significant.
    ///
    /// This is compatible with AssemblyScript's `new u256(lo1, lo2, hi1, hi2)`.
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    ///
    /// // Create value 2^64 (second limb is 1)
    /// let v = U256::from_limbs([0, 1, 0, 0]);
    /// assert_eq!(v, U256::ONE << 64);
    ///
    /// // Compatible with AS: new u256(444, 666, 555, 2222)
    /// let as_compat = U256::from_limbs([444, 666, 555, 2222]);
    /// assert_eq!(as_compat.to_limbs(), [444, 666, 555, 2222]);
    /// ```
    #[inline]
    pub const fn from_limbs(limbs: [u64; 4]) -> Self {
        Self { limbs }
    }

    /// Return the four 64-bit limbs (little-endian order).
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    /// let v = U256::from(0x123456789ABCDEFu64);
    /// let limbs = v.to_limbs();
    /// assert_eq!(limbs[0], 0x123456789ABCDEF);
    /// assert_eq!(limbs[1], 0);
    /// ```
    #[inline]
    pub const fn to_limbs(self) -> [u64; 4] {
        self.limbs
    }

    /// Create a U256 from 32 bytes in little-endian order.
    ///
    /// This is compatible with Massa's `u256.fromUint8ArrayLE()`.
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    ///
    /// // Value 256 = 0x100 in little-endian bytes
    /// let mut bytes = [0u8; 32];
    /// bytes[0] = 0x00;
    /// bytes[1] = 0x01; // 256 = 0x0100 in LE
    /// let v = U256::from_le_bytes(bytes);
    /// assert_eq!(v, U256::from(256u64));
    /// ```
    #[inline]
    pub const fn from_le_bytes(bytes: [u8; 32]) -> Self {
        Self {
            limbs: [
                u64::from_le_bytes([
                    bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
                ]),
                u64::from_le_bytes([
                    bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14],
                    bytes[15],
                ]),
                u64::from_le_bytes([
                    bytes[16], bytes[17], bytes[18], bytes[19], bytes[20], bytes[21], bytes[22],
                    bytes[23],
                ]),
                u64::from_le_bytes([
                    bytes[24], bytes[25], bytes[26], bytes[27], bytes[28], bytes[29], bytes[30],
                    bytes[31],
                ]),
            ],
        }
    }

    /// Return 32 bytes in little-endian order.
    ///
    /// This is compatible with Massa's `u256.toStaticBytes()`.
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    ///
    /// let v = U256::from(0x04030201u64);
    /// let bytes = v.to_le_bytes();
    /// // Little-endian: least significant byte first
    /// assert_eq!(bytes[0], 0x01);
    /// assert_eq!(bytes[1], 0x02);
    /// assert_eq!(bytes[2], 0x03);
    /// assert_eq!(bytes[3], 0x04);
    /// assert_eq!(bytes[4..], [0u8; 28]);
    /// ```
    #[inline]
    pub const fn to_le_bytes(self) -> [u8; 32] {
        let l0 = self.limbs[0].to_le_bytes();
        let l1 = self.limbs[1].to_le_bytes();
        let l2 = self.limbs[2].to_le_bytes();
        let l3 = self.limbs[3].to_le_bytes();
        [
            l0[0], l0[1], l0[2], l0[3], l0[4], l0[5], l0[6], l0[7], l1[0], l1[1], l1[2], l1[3],
            l1[4], l1[5], l1[6], l1[7], l2[0], l2[1], l2[2], l2[3], l2[4], l2[5], l2[6], l2[7],
            l3[0], l3[1], l3[2], l3[3], l3[4], l3[5], l3[6], l3[7],
        ]
    }

    /// Create a U256 from 32 bytes in big-endian order.
    #[inline]
    pub const fn from_be_bytes(bytes: [u8; 32]) -> Self {
        Self {
            limbs: [
                u64::from_be_bytes([
                    bytes[24], bytes[25], bytes[26], bytes[27], bytes[28], bytes[29], bytes[30],
                    bytes[31],
                ]),
                u64::from_be_bytes([
                    bytes[16], bytes[17], bytes[18], bytes[19], bytes[20], bytes[21], bytes[22],
                    bytes[23],
                ]),
                u64::from_be_bytes([
                    bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14],
                    bytes[15],
                ]),
                u64::from_be_bytes([
                    bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
                ]),
            ],
        }
    }

    /// Return 32 bytes in big-endian order.
    #[inline]
    pub const fn to_be_bytes(self) -> [u8; 32] {
        let l0 = self.limbs[0].to_be_bytes();
        let l1 = self.limbs[1].to_be_bytes();
        let l2 = self.limbs[2].to_be_bytes();
        let l3 = self.limbs[3].to_be_bytes();
        [
            l3[0], l3[1], l3[2], l3[3], l3[4], l3[5], l3[6], l3[7], l2[0], l2[1], l2[2], l2[3],
            l2[4], l2[5], l2[6], l2[7], l1[0], l1[1], l1[2], l1[3], l1[4], l1[5], l1[6], l1[7],
            l0[0], l0[1], l0[2], l0[3], l0[4], l0[5], l0[6], l0[7],
        ]
    }

    /// Returns `true` if `self` is zero.
    #[inline]
    pub const fn is_zero(&self) -> bool {
        self.limbs[0] == 0 && self.limbs[1] == 0 && self.limbs[2] == 0 && self.limbs[3] == 0
    }

    /// Returns the number of leading zeros in the binary representation.
    #[inline]
    pub const fn leading_zeros(&self) -> u32 {
        if self.limbs[3] != 0 {
            self.limbs[3].leading_zeros()
        } else if self.limbs[2] != 0 {
            64 + self.limbs[2].leading_zeros()
        } else if self.limbs[1] != 0 {
            128 + self.limbs[1].leading_zeros()
        } else {
            192 + self.limbs[0].leading_zeros()
        }
    }

    /// Returns the number of trailing zeros in the binary representation.
    #[inline]
    pub const fn trailing_zeros(&self) -> u32 {
        if self.limbs[0] != 0 {
            self.limbs[0].trailing_zeros()
        } else if self.limbs[1] != 0 {
            64 + self.limbs[1].trailing_zeros()
        } else if self.limbs[2] != 0 {
            128 + self.limbs[2].trailing_zeros()
        } else {
            192 + self.limbs[3].trailing_zeros()
        }
    }

    /// Returns the number of ones in the binary representation.
    #[inline]
    pub const fn count_ones(&self) -> u32 {
        self.limbs[0].count_ones()
            + self.limbs[1].count_ones()
            + self.limbs[2].count_ones()
            + self.limbs[3].count_ones()
    }

    /// Returns the number of zeros in the binary representation.
    #[inline]
    pub const fn count_zeros(&self) -> u32 {
        256 - self.count_ones()
    }

    /// Checked addition. Returns `None` on overflow.
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    ///
    /// let a = U256::from(100u64);
    /// let b = U256::from(200u64);
    /// assert_eq!(a.checked_add(b), Some(U256::from(300u64)));
    ///
    /// // Overflow returns None
    /// assert_eq!(U256::MAX.checked_add(U256::ONE), None);
    /// ```
    #[inline]
    pub const fn checked_add(self, rhs: Self) -> Option<Self> {
        let (result, overflow) = self.overflowing_add(rhs);
        if overflow { None } else { Some(result) }
    }

    /// Checked subtraction. Returns `None` on underflow.
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    ///
    /// let a = U256::from(300u64);
    /// let b = U256::from(100u64);
    /// assert_eq!(a.checked_sub(b), Some(U256::from(200u64)));
    ///
    /// // Underflow returns None
    /// assert_eq!(U256::ZERO.checked_sub(U256::ONE), None);
    /// ```
    #[inline]
    pub const fn checked_sub(self, rhs: Self) -> Option<Self> {
        let (result, overflow) = self.overflowing_sub(rhs);
        if overflow { None } else { Some(result) }
    }

    /// Checked multiplication. Returns `None` on overflow.
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    ///
    /// let a = U256::from(100u64);
    /// let b = U256::from(200u64);
    /// assert_eq!(a.checked_mul(b), Some(U256::from(20000u64)));
    ///
    /// // Large values overflow
    /// assert_eq!(U256::MAX.checked_mul(U256::from(2u64)), None);
    /// ```
    #[inline]
    pub fn checked_mul(self, rhs: Self) -> Option<Self> {
        let (result, overflow) = self.overflowing_mul(rhs);
        if overflow { None } else { Some(result) }
    }

    /// Checked division. Returns `None` if `rhs` is zero.
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    ///
    /// let a = U256::from(100u64);
    /// let b = U256::from(3u64);
    /// assert_eq!(a.checked_div(b), Some(U256::from(33u64)));
    ///
    /// // Division by zero returns None
    /// assert_eq!(a.checked_div(U256::ZERO), None);
    /// ```
    #[inline]
    pub fn checked_div(self, rhs: Self) -> Option<Self> {
        if rhs.is_zero() {
            None
        } else {
            Some(self.div_impl(rhs).0)
        }
    }

    /// Checked remainder. Returns `None` if `rhs` is zero.
    #[inline]
    pub fn checked_rem(self, rhs: Self) -> Option<Self> {
        if rhs.is_zero() {
            None
        } else {
            Some(self.div_impl(rhs).1)
        }
    }

    /// Saturating addition. Clamps at `MAX` on overflow.
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    ///
    /// assert_eq!(U256::MAX.saturating_add(U256::ONE), U256::MAX);
    /// assert_eq!(U256::from(100u64).saturating_add(U256::from(50u64)), U256::from(150u64));
    /// ```
    #[inline]
    pub const fn saturating_add(self, rhs: Self) -> Self {
        let (result, overflow) = self.overflowing_add(rhs);
        if overflow { Self::MAX } else { result }
    }

    /// Saturating subtraction. Clamps at `ZERO` on underflow.
    #[inline]
    pub const fn saturating_sub(self, rhs: Self) -> Self {
        let (result, overflow) = self.overflowing_sub(rhs);
        if overflow { Self::ZERO } else { result }
    }

    /// Saturating multiplication. Clamps at `MAX` on overflow.
    #[inline]
    pub fn saturating_mul(self, rhs: Self) -> Self {
        let (result, overflow) = self.overflowing_mul(rhs);
        if overflow { Self::MAX } else { result }
    }

    /// Wrapping addition. Wraps around at the boundary.
    #[inline]
    pub const fn wrapping_add(self, rhs: Self) -> Self {
        self.overflowing_add(rhs).0
    }

    /// Wrapping subtraction. Wraps around at the boundary.
    #[inline]
    pub const fn wrapping_sub(self, rhs: Self) -> Self {
        self.overflowing_sub(rhs).0
    }

    /// Wrapping multiplication. Wraps around at the boundary.
    #[inline]
    pub fn wrapping_mul(self, rhs: Self) -> Self {
        self.overflowing_mul(rhs).0
    }

    /// Overflowing addition. Returns the result and whether overflow occurred.
    #[inline]
    pub const fn overflowing_add(self, rhs: Self) -> (Self, bool) {
        let (l0, c0) = self.limbs[0].overflowing_add(rhs.limbs[0]);
        let (l1, c1a) = self.limbs[1].overflowing_add(rhs.limbs[1]);
        let (l1, c1b) = l1.overflowing_add(c0 as u64);
        let c1 = c1a || c1b;
        let (l2, c2a) = self.limbs[2].overflowing_add(rhs.limbs[2]);
        let (l2, c2b) = l2.overflowing_add(c1 as u64);
        let c2 = c2a || c2b;
        let (l3, c3a) = self.limbs[3].overflowing_add(rhs.limbs[3]);
        let (l3, c3b) = l3.overflowing_add(c2 as u64);
        let overflow = c3a || c3b;
        (
            Self {
                limbs: [l0, l1, l2, l3],
            },
            overflow,
        )
    }

    /// Overflowing subtraction. Returns the result and whether underflow occurred.
    #[inline]
    pub const fn overflowing_sub(self, rhs: Self) -> (Self, bool) {
        let (l0, b0) = self.limbs[0].overflowing_sub(rhs.limbs[0]);
        let (l1, b1a) = self.limbs[1].overflowing_sub(rhs.limbs[1]);
        let (l1, b1b) = l1.overflowing_sub(b0 as u64);
        let b1 = b1a || b1b;
        let (l2, b2a) = self.limbs[2].overflowing_sub(rhs.limbs[2]);
        let (l2, b2b) = l2.overflowing_sub(b1 as u64);
        let b2 = b2a || b2b;
        let (l3, b3a) = self.limbs[3].overflowing_sub(rhs.limbs[3]);
        let (l3, b3b) = l3.overflowing_sub(b2 as u64);
        let underflow = b3a || b3b;
        (
            Self {
                limbs: [l0, l1, l2, l3],
            },
            underflow,
        )
    }

    /// Overflowing multiplication. Returns the result and whether overflow occurred.
    pub fn overflowing_mul(self, rhs: Self) -> (Self, bool) {
        // Schoolbook multiplication on 64-bit limbs
        let mut result = [0u64; 8];

        for i in 0..4 {
            let mut carry = 0u64;
            for j in 0..4 {
                let idx = i + j;
                let (lo, hi) = self.mul_u64(self.limbs[i], rhs.limbs[j]);
                let (s1, c1) = result[idx].overflowing_add(lo);
                let (s2, c2) = s1.overflowing_add(carry);
                result[idx] = s2;
                carry = hi + (c1 as u64) + (c2 as u64);
            }
            if i + 4 < 8 {
                result[i + 4] = result[i + 4].wrapping_add(carry);
            }
        }

        let overflow = result[4] != 0 || result[5] != 0 || result[6] != 0 || result[7] != 0;
        (
            Self {
                limbs: [result[0], result[1], result[2], result[3]],
            },
            overflow,
        )
    }

    /// Multiply two u64 values and return (low, high) parts.
    #[inline]
    const fn mul_u64(&self, a: u64, b: u64) -> (u64, u64) {
        let full = (a as u128) * (b as u128);
        (full as u64, (full >> 64) as u64)
    }

    /// Division implementation returning (quotient, remainder).
    fn div_impl(self, divisor: Self) -> (Self, Self) {
        if divisor.is_zero() {
            panic!("attempt to divide by zero");
        }

        if self < divisor {
            return (Self::ZERO, self);
        }

        if divisor == Self::ONE {
            return (self, Self::ZERO);
        }

        // Binary long division
        let mut quotient = Self::ZERO;
        let mut remainder = Self::ZERO;

        for i in (0..256).rev() {
            remainder <<= 1;
            let bit_idx = i / 64;
            let bit_pos = i % 64;
            if (self.limbs[bit_idx] >> bit_pos) & 1 == 1 {
                remainder.limbs[0] |= 1;
            }
            if remainder >= divisor {
                remainder -= divisor;
                quotient.limbs[bit_idx] |= 1u64 << bit_pos;
            }
        }

        (quotient, remainder)
    }

    /// Raise to a power using binary exponentiation.
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    ///
    /// assert_eq!(U256::from(2u64).pow(10), U256::from(1024u64));
    /// assert_eq!(U256::from(10u64).pow(0), U256::ONE);
    /// assert_eq!(U256::from(3u64).pow(3), U256::from(27u64));
    /// ```
    pub fn pow(self, exp: u32) -> Self {
        if exp == 0 {
            return Self::ONE;
        }
        let mut base = self;
        let mut result = Self::ONE;
        let mut e = exp;
        while e > 0 {
            if e & 1 == 1 {
                result *= base;
            }
            base = base * base;
            e >>= 1;
        }
        result
    }

    /// Checked power. Returns `None` on overflow.
    pub fn checked_pow(self, exp: u32) -> Option<Self> {
        if exp == 0 {
            return Some(Self::ONE);
        }
        let mut base = self;
        let mut result = Self::ONE;
        let mut e = exp;
        while e > 0 {
            if e & 1 == 1 {
                result = result.checked_mul(base)?;
            }
            if e > 1 {
                base = base.checked_mul(base)?;
            }
            e >>= 1;
        }
        Some(result)
    }

    /// Parse from a decimal string.
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    ///
    /// let v = U256::from_dec_str("123456789").unwrap();
    /// assert_eq!(v, U256::from(123456789u64));
    ///
    /// // Large values work too
    /// let large = U256::from_dec_str("115792089237316195423570985008687907853269984665640564039457584007913129639935").unwrap();
    /// assert_eq!(large, U256::MAX);
    ///
    /// // Invalid returns None
    /// assert!(U256::from_dec_str("not a number").is_none());
    /// ```
    pub fn from_dec_str(s: &str) -> Option<Self> {
        let s = s.trim();
        if s.is_empty() {
            return None;
        }
        let mut result = Self::ZERO;
        let ten = Self::from(10u64);
        for c in s.chars() {
            let digit = c.to_digit(10)?;
            result = result.checked_mul(ten)?;
            result = result.checked_add(Self::from(digit as u64))?;
        }
        Some(result)
    }

    /// Parse from a hexadecimal string (with or without 0x prefix).
    ///
    /// # Example
    /// ```
    /// use massa_types::U256;
    ///
    /// assert_eq!(U256::from_hex_str("ff").unwrap(), U256::from(255u64));
    /// assert_eq!(U256::from_hex_str("0xFF").unwrap(), U256::from(255u64));
    /// assert_eq!(U256::from_hex_str("0xDEADBEEF").unwrap(), U256::from(0xDEADBEEFu64));
    ///
    /// // Invalid returns None
    /// assert!(U256::from_hex_str("not hex").is_none());
    /// // Too long (> 64 hex chars) returns None
    /// assert!(U256::from_hex_str(&"f".repeat(65)).is_none());
    /// ```
    pub fn from_hex_str(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches("0x").trim_start_matches("0X");
        if s.is_empty() || s.len() > 64 {
            return None;
        }
        // Pad string to 64 hex chars (32 bytes)
        let padded = format!("{:0>64}", s);
        let mut bytes = [0u8; 32];
        for i in 0..32 {
            let hex_byte = &padded[i * 2..i * 2 + 2];
            bytes[i] = u8::from_str_radix(hex_byte, 16).ok()?;
        }
        Some(Self::from_be_bytes(bytes))
    }

    /// Convert to a decimal string.
    pub fn to_dec_string(&self) -> String {
        if self.is_zero() {
            return String::from("0");
        }
        let mut digits = Vec::new();
        let mut n = *self;
        let ten = Self::from(10u64);
        while !n.is_zero() {
            let (q, r) = n.div_impl(ten);
            digits.push((r.limbs[0] as u8) + b'0');
            n = q;
        }
        digits.reverse();
        String::from_utf8(digits).unwrap()
    }

    /// Convert to a hexadecimal string (without 0x prefix).
    pub fn to_hex_string(&self) -> String {
        let bytes = self.to_be_bytes();
        let mut s = String::with_capacity(64);
        let mut leading = true;
        for b in bytes {
            if leading && b == 0 {
                continue;
            }
            leading = false;
            s.push(char::from_digit((b >> 4) as u32, 16).unwrap());
            s.push(char::from_digit((b & 0xf) as u32, 16).unwrap());
        }
        if s.is_empty() {
            s.push('0');
        }
        s
    }

    /// Low 128 bits as u128 (lossy if value >= 2^128).
    #[inline]
    pub const fn low_u128(&self) -> u128 {
        ((self.limbs[1] as u128) << 64) | (self.limbs[0] as u128)
    }

    /// Low 64 bits as u64 (lossy if value >= 2^64).
    #[inline]
    pub const fn low_u64(&self) -> u64 {
        self.limbs[0]
    }

    /// Try to convert to u64. Returns `None` if value doesn't fit.
    #[inline]
    pub const fn to_u64(&self) -> Option<u64> {
        if self.limbs[1] == 0 && self.limbs[2] == 0 && self.limbs[3] == 0 {
            Some(self.limbs[0])
        } else {
            None
        }
    }

    /// Try to convert to u128. Returns `None` if value doesn't fit.
    #[inline]
    pub const fn to_u128(&self) -> Option<u128> {
        if self.limbs[2] == 0 && self.limbs[3] == 0 {
            Some(((self.limbs[1] as u128) << 64) | (self.limbs[0] as u128))
        } else {
            None
        }
    }
}

// ============================================================================
// Comparison traits
// ============================================================================

impl PartialOrd for U256 {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for U256 {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare from most significant to least significant
        for i in (0..4).rev() {
            match self.limbs[i].cmp(&other.limbs[i]) {
                Ordering::Equal => continue,
                ord => return ord,
            }
        }
        Ordering::Equal
    }
}

// ============================================================================
// Arithmetic operator traits
// ============================================================================

impl Add for U256 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        let (result, overflow) = self.overflowing_add(rhs);
        debug_assert!(!overflow, "U256 addition overflow");
        result
    }
}

impl AddAssign for U256 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for U256 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        let (result, underflow) = self.overflowing_sub(rhs);
        debug_assert!(!underflow, "U256 subtraction underflow");
        result
    }
}

impl SubAssign for U256 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul for U256 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        let (result, overflow) = self.overflowing_mul(rhs);
        debug_assert!(!overflow, "U256 multiplication overflow");
        result
    }
}

impl MulAssign for U256 {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Div for U256 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Self) -> Self {
        self.div_impl(rhs).0
    }
}

impl DivAssign for U256 {
    #[inline]
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

impl Rem for U256 {
    type Output = Self;
    #[inline]
    fn rem(self, rhs: Self) -> Self {
        self.div_impl(rhs).1
    }
}

impl RemAssign for U256 {
    #[inline]
    fn rem_assign(&mut self, rhs: Self) {
        *self = *self % rhs;
    }
}

// ============================================================================
// Bitwise operator traits
// ============================================================================

impl BitAnd for U256 {
    type Output = Self;
    #[inline]
    fn bitand(self, rhs: Self) -> Self {
        Self {
            limbs: [
                self.limbs[0] & rhs.limbs[0],
                self.limbs[1] & rhs.limbs[1],
                self.limbs[2] & rhs.limbs[2],
                self.limbs[3] & rhs.limbs[3],
            ],
        }
    }
}

impl BitAndAssign for U256 {
    #[inline]
    fn bitand_assign(&mut self, rhs: Self) {
        *self = *self & rhs;
    }
}

impl BitOr for U256 {
    type Output = Self;
    #[inline]
    fn bitor(self, rhs: Self) -> Self {
        Self {
            limbs: [
                self.limbs[0] | rhs.limbs[0],
                self.limbs[1] | rhs.limbs[1],
                self.limbs[2] | rhs.limbs[2],
                self.limbs[3] | rhs.limbs[3],
            ],
        }
    }
}

impl BitOrAssign for U256 {
    #[inline]
    fn bitor_assign(&mut self, rhs: Self) {
        *self = *self | rhs;
    }
}

impl BitXor for U256 {
    type Output = Self;
    #[inline]
    fn bitxor(self, rhs: Self) -> Self {
        Self {
            limbs: [
                self.limbs[0] ^ rhs.limbs[0],
                self.limbs[1] ^ rhs.limbs[1],
                self.limbs[2] ^ rhs.limbs[2],
                self.limbs[3] ^ rhs.limbs[3],
            ],
        }
    }
}

impl BitXorAssign for U256 {
    #[inline]
    fn bitxor_assign(&mut self, rhs: Self) {
        *self = *self ^ rhs;
    }
}

impl Not for U256 {
    type Output = Self;
    #[inline]
    fn not(self) -> Self {
        Self {
            limbs: [
                !self.limbs[0],
                !self.limbs[1],
                !self.limbs[2],
                !self.limbs[3],
            ],
        }
    }
}

impl Shl<u32> for U256 {
    type Output = Self;
    #[inline]
    #[allow(clippy::needless_range_loop)]
    fn shl(self, shift: u32) -> Self {
        if shift >= 256 {
            return Self::ZERO;
        }
        if shift == 0 {
            return self;
        }

        let limb_shift = (shift / 64) as usize;
        let bit_shift = shift % 64;

        let mut result = [0u64; 4];
        if bit_shift == 0 {
            result[limb_shift..4].copy_from_slice(&self.limbs[..(4 - limb_shift)]);
        } else {
            for i in limb_shift..4 {
                result[i] = self.limbs[i - limb_shift] << bit_shift;
                if i > limb_shift {
                    result[i] |= self.limbs[i - limb_shift - 1] >> (64 - bit_shift);
                }
            }
        }
        Self { limbs: result }
    }
}

impl ShlAssign<u32> for U256 {
    #[inline]
    fn shl_assign(&mut self, shift: u32) {
        *self = *self << shift;
    }
}

impl Shr<u32> for U256 {
    type Output = Self;
    #[inline]
    #[allow(clippy::needless_range_loop)]
    fn shr(self, shift: u32) -> Self {
        if shift >= 256 {
            return Self::ZERO;
        }
        if shift == 0 {
            return self;
        }

        let limb_shift = (shift / 64) as usize;
        let bit_shift = shift % 64;

        let mut result = [0u64; 4];
        if bit_shift == 0 {
            result[..(4 - limb_shift)].copy_from_slice(&self.limbs[limb_shift..4]);
        } else {
            for i in 0..(4 - limb_shift) {
                result[i] = self.limbs[i + limb_shift] >> bit_shift;
                if i + limb_shift + 1 < 4 {
                    result[i] |= self.limbs[i + limb_shift + 1] << (64 - bit_shift);
                }
            }
        }
        Self { limbs: result }
    }
}

impl ShrAssign<u32> for U256 {
    #[inline]
    fn shr_assign(&mut self, shift: u32) {
        *self = *self >> shift;
    }
}

// ============================================================================
// From traits
// ============================================================================

impl From<u8> for U256 {
    #[inline]
    fn from(v: u8) -> Self {
        Self {
            limbs: [v as u64, 0, 0, 0],
        }
    }
}

impl From<u16> for U256 {
    #[inline]
    fn from(v: u16) -> Self {
        Self {
            limbs: [v as u64, 0, 0, 0],
        }
    }
}

impl From<u32> for U256 {
    #[inline]
    fn from(v: u32) -> Self {
        Self {
            limbs: [v as u64, 0, 0, 0],
        }
    }
}

impl From<u64> for U256 {
    #[inline]
    fn from(v: u64) -> Self {
        Self {
            limbs: [v, 0, 0, 0],
        }
    }
}

impl From<u128> for U256 {
    #[inline]
    fn from(v: u128) -> Self {
        Self {
            limbs: [v as u64, (v >> 64) as u64, 0, 0],
        }
    }
}

impl From<[u8; 32]> for U256 {
    #[inline]
    fn from(bytes: [u8; 32]) -> Self {
        Self::from_le_bytes(bytes)
    }
}

impl From<U256> for [u8; 32] {
    #[inline]
    fn from(v: U256) -> [u8; 32] {
        v.to_le_bytes()
    }
}

// ============================================================================
// Display traits
// ============================================================================

impl fmt::Debug for U256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "U256(0x{})", self.to_hex_string())
    }
}

impl fmt::Display for U256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_dec_string())
    }
}

impl fmt::LowerHex for U256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.to_hex_string();
        if f.alternate() {
            write!(f, "0x{}", s)
        } else {
            write!(f, "{}", s)
        }
    }
}

impl fmt::UpperHex for U256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.to_hex_string().to_uppercase();
        if f.alternate() {
            write!(f, "0x{}", s)
        } else {
            write!(f, "{}", s)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_one_max() {
        assert!(U256::ZERO.is_zero());
        assert!(!U256::ONE.is_zero());
        assert!(!U256::MAX.is_zero());
        assert_eq!(U256::ONE.limbs[0], 1);
        assert_eq!(U256::MAX.limbs, [u64::MAX, u64::MAX, u64::MAX, u64::MAX]);
    }

    #[test]
    fn test_from_u64() {
        let v = U256::from(12345u64);
        assert_eq!(v.limbs[0], 12345);
        assert_eq!(v.limbs[1], 0);
        assert_eq!(v.limbs[2], 0);
        assert_eq!(v.limbs[3], 0);
    }

    #[test]
    fn test_from_u128() {
        let v = U256::from(u128::MAX);
        assert_eq!(v.limbs[0], u64::MAX);
        assert_eq!(v.limbs[1], u64::MAX);
        assert_eq!(v.limbs[2], 0);
        assert_eq!(v.limbs[3], 0);
    }

    #[test]
    fn test_add() {
        let a = U256::from(1000u64);
        let b = U256::from(2000u64);
        let c = a + b;
        assert_eq!(c, U256::from(3000u64));
    }

    #[test]
    fn test_add_with_carry() {
        let a = U256::from(u64::MAX);
        let b = U256::ONE;
        let c = a + b;
        assert_eq!(c.limbs[0], 0);
        assert_eq!(c.limbs[1], 1);
    }

    #[test]
    fn test_sub() {
        let a = U256::from(3000u64);
        let b = U256::from(1000u64);
        let c = a - b;
        assert_eq!(c, U256::from(2000u64));
    }

    #[test]
    fn test_mul() {
        let a = U256::from(1000u64);
        let b = U256::from(2000u64);
        let c = a * b;
        assert_eq!(c, U256::from(2_000_000u64));
    }

    #[test]
    fn test_div() {
        let a = U256::from(1000u64);
        let b = U256::from(3u64);
        let c = a / b;
        assert_eq!(c, U256::from(333u64));
    }

    #[test]
    fn test_rem() {
        let a = U256::from(1000u64);
        let b = U256::from(3u64);
        let c = a % b;
        assert_eq!(c, U256::from(1u64));
    }

    #[test]
    fn test_shift_left() {
        let a = U256::ONE;
        let b = a << 64;
        assert_eq!(b.limbs[0], 0);
        assert_eq!(b.limbs[1], 1);
    }

    #[test]
    fn test_shift_right() {
        let mut a = U256::ZERO;
        a.limbs[1] = 1;
        let b = a >> 64;
        assert_eq!(b, U256::ONE);
    }

    #[test]
    fn test_le_bytes_roundtrip() {
        let original = U256::from_limbs([
            0x1234567890ABCDEF,
            0xFEDCBA0987654321,
            0x1111222233334444,
            0x5555666677778888,
        ]);
        let bytes = original.to_le_bytes();
        let recovered = U256::from_le_bytes(bytes);
        assert_eq!(original, recovered);
    }

    #[test]
    fn test_be_bytes_roundtrip() {
        let original = U256::from_limbs([
            0x1234567890ABCDEF,
            0xFEDCBA0987654321,
            0x1111222233334444,
            0x5555666677778888,
        ]);
        let bytes = original.to_be_bytes();
        let recovered = U256::from_be_bytes(bytes);
        assert_eq!(original, recovered);
    }

    #[test]
    fn test_checked_add() {
        assert!(U256::MAX.checked_add(U256::ONE).is_none());
        assert_eq!(
            U256::from(100u64).checked_add(U256::from(200u64)),
            Some(U256::from(300u64))
        );
    }

    #[test]
    fn test_checked_sub() {
        assert!(U256::ZERO.checked_sub(U256::ONE).is_none());
        assert_eq!(
            U256::from(300u64).checked_sub(U256::from(100u64)),
            Some(U256::from(200u64))
        );
    }

    #[test]
    fn test_saturating() {
        assert_eq!(U256::MAX.saturating_add(U256::ONE), U256::MAX);
        assert_eq!(U256::ZERO.saturating_sub(U256::ONE), U256::ZERO);
    }

    #[test]
    fn test_comparison() {
        assert!(U256::from(100u64) < U256::from(200u64));
        assert!(U256::from(200u64) > U256::from(100u64));
        assert!(U256::from(100u64) <= U256::from(100u64));
        assert!(U256::from(100u64) >= U256::from(100u64));
    }

    #[test]
    fn test_decimal_string() {
        let v = U256::from(123456789u64);
        assert_eq!(v.to_dec_string(), "123456789");
        assert_eq!(U256::from_dec_str("123456789"), Some(v));
    }

    #[test]
    fn test_hex_string() {
        let v = U256::from(0xABCDu64);
        assert_eq!(v.to_hex_string(), "abcd");
        assert_eq!(U256::from_hex_str("abcd"), Some(v));
        assert_eq!(U256::from_hex_str("0xABCD"), Some(v));
    }

    #[test]
    fn test_pow() {
        assert_eq!(U256::from(2u64).pow(10), U256::from(1024u64));
        assert_eq!(U256::from(3u64).pow(0), U256::ONE);
    }

    // ========================================================================
    // Massa AS SDK Compatibility Tests
    // ========================================================================
    // These tests verify that our serialization matches the AssemblyScript SDK.
    // The AS SDK uses `as-bignum` which stores U256 as 4 x u64 limbs in LE order.
    // Serialization uses `u256.toStaticBytes()` (LE bytes) and deserialization
    // uses `u256.fromUint8ArrayLE()`.

    #[test]
    fn test_massa_compat_zero() {
        // u256.Zero in AS is all zeros
        let zero = U256::ZERO;
        let bytes = zero.to_le_bytes();
        assert_eq!(bytes, [0u8; 32]);
    }

    #[test]
    fn test_massa_compat_max() {
        // u256.Max in AS is all 0xFF bytes
        let max = U256::MAX;
        let bytes = max.to_le_bytes();
        assert_eq!(bytes, [0xFFu8; 32]);
    }

    #[test]
    fn test_massa_compat_from_limbs() {
        // AS: new u256(444, 666, 555, 2222) creates a u256 with:
        //   lo1=444, lo2=666, hi1=555, hi2=2222
        // This matches our from_limbs([lo1, lo2, hi1, hi2])
        let v = U256::from_limbs([444, 666, 555, 2222]);

        // Verify limbs are stored correctly
        assert_eq!(v.to_limbs(), [444, 666, 555, 2222]);

        // Verify byte serialization
        let bytes = v.to_le_bytes();

        // First 8 bytes = 444 in LE = [0xBC, 0x01, 0, 0, 0, 0, 0, 0]
        assert_eq!(u64::from_le_bytes(bytes[0..8].try_into().unwrap()), 444);
        // Next 8 bytes = 666 in LE
        assert_eq!(u64::from_le_bytes(bytes[8..16].try_into().unwrap()), 666);
        // Next 8 bytes = 555 in LE
        assert_eq!(u64::from_le_bytes(bytes[16..24].try_into().unwrap()), 555);
        // Last 8 bytes = 2222 in LE
        assert_eq!(u64::from_le_bytes(bytes[24..32].try_into().unwrap()), 2222);
    }

    #[test]
    fn test_massa_compat_u128_max_plus_one() {
        // AS test: u256.add(u256.fromU128(u128.Max), u256.fromU64(1))
        // This is u128::MAX + 1 = 2^128
        let u128_max = U256::from(u128::MAX);
        let result = u128_max + U256::ONE;

        // 2^128 should have limbs [0, 0, 1, 0]
        assert_eq!(result.to_limbs(), [0, 0, 1, 0]);

        // Verify byte representation
        let bytes = result.to_le_bytes();
        let mut expected = [0u8; 32];
        expected[16] = 1; // 2^128 has bit 128 set, which is byte 16
        assert_eq!(bytes, expected);
    }

    #[test]
    fn test_massa_compat_serialization_roundtrip() {
        // Test various values roundtrip through bytes (as Args would use)
        let test_values = [
            U256::ZERO,
            U256::ONE,
            U256::MAX,
            U256::from(u64::MAX),
            U256::from(u128::MAX),
            U256::from_limbs([444, 666, 555, 2222]),
            U256::from_limbs([
                0x123456789ABCDEF0,
                0xFEDCBA9876543210,
                0x1111111111111111,
                0x2222222222222222,
            ]),
        ];

        for original in test_values {
            let bytes = original.to_le_bytes();
            let recovered = U256::from_le_bytes(bytes);
            assert_eq!(original, recovered, "Roundtrip failed for {:?}", original);
        }
    }

    #[test]
    fn test_massa_compat_args_format() {
        // Verify the exact byte format matches what AS Args produces
        // In Args, U256 is serialized as 32 raw bytes (no length prefix)

        let v = U256::from(0x0102030405060708u64);
        let bytes = v.to_le_bytes();

        // Little-endian: least significant byte first
        assert_eq!(bytes[0], 0x08);
        assert_eq!(bytes[1], 0x07);
        assert_eq!(bytes[2], 0x06);
        assert_eq!(bytes[3], 0x05);
        assert_eq!(bytes[4], 0x04);
        assert_eq!(bytes[5], 0x03);
        assert_eq!(bytes[6], 0x02);
        assert_eq!(bytes[7], 0x01);
        // Rest should be zero
        assert_eq!(&bytes[8..], &[0u8; 24]);
    }

    #[test]
    fn test_display_traits() {
        let v = U256::from(255u64);
        assert_eq!(format!("{}", v), "255");
        assert_eq!(format!("{:x}", v), "ff");
        assert_eq!(format!("{:X}", v), "FF");
        assert_eq!(format!("{:#x}", v), "0xff");
        assert_eq!(format!("{:#X}", v), "0xFF");
    }

    #[test]
    fn test_max_decimal_string() {
        // Verify MAX converts to the correct decimal string
        let max_str = U256::MAX.to_dec_string();
        let expected =
            "115792089237316195423570985008687907853269984665640564039457584007913129639935";
        assert_eq!(max_str, expected);

        // And can be parsed back
        let parsed = U256::from_dec_str(&max_str).unwrap();
        assert_eq!(parsed, U256::MAX);
    }
}
