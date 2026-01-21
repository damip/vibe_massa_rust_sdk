//! Execution context helpers.
//!
//! These utilities decode JSON returned by the runtime and provide the
//! caller/callee addresses as strings.
//!
//! # Example
//! ```rust,no_run
//! use massa_sc_sdk::context;
//!
//! let caller = context::caller();
//! let callee = context::callee();
//! let stack = context::call_stack();
//! # let _ = (caller, callee, stack);
//! ```
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::abi;

/// Return the call stack as a list of addresses.
pub fn call_stack() -> Vec<String> {
    parse_json_string_array(&abi::get_call_stack_json())
}

/// Return addresses owned by current execution.
pub fn owned_addresses() -> Vec<String> {
    parse_json_string_array(&abi::get_owned_addresses_json())
}

/// Return caller address (previous in stack).
pub fn caller() -> String {
    let stack = call_stack();
    if stack.len() < 2 {
        return callee_from_stack(&stack);
    }
    stack[stack.len() - 2].to_string()
}

/// Return callee address (current).
pub fn callee() -> String {
    let stack = call_stack();
    callee_from_stack(&stack)
}

/// Return true if current call is a deployment context.
pub fn is_deploying_contract() -> bool {
    abi::caller_has_write_access() && caller() != callee()
}

fn callee_from_stack(stack: &[String]) -> String {
    stack.last().cloned().unwrap_or_default()
}

fn parse_json_string_array(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_string = false;
    let mut escaped = false;

    for ch in input.chars() {
        if !in_string {
            if ch == '"' {
                in_string = true;
                current.clear();
            }
            continue;
        }

        if escaped {
            current.push(ch);
            escaped = false;
            continue;
        }

        match ch {
            '\\' => escaped = true,
            '"' => {
                out.push(current.clone());
                in_string = false;
            }
            _ => current.push(ch),
        }
    }

    out
}
