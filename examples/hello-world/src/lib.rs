#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use massa_export::massa_export;
use massa_sc_sdk::{Args, abi, context, storage};

const MESSAGE_KEY: &[u8] = b"messageKey";

#[massa_export]
pub fn constructor(binary_args: &[u8]) -> alloc::vec::Vec<u8> {
    if !context::is_deploying_contract() {
        return alloc::vec::Vec::new();
    }

    let mut args = Args::from_bytes(binary_args.to_vec());
    let message = args.next_string().unwrap_or_else(|_| String::from("Massa"));

    storage::set(MESSAGE_KEY, message.as_bytes());
    abi::generate_event(&format!("Constructor called with message {}", message));

    Args::new().into_bytes()
}

#[massa_export]
pub fn set_message(binary_args: &[u8]) -> alloc::vec::Vec<u8> {
    let mut args = Args::from_bytes(binary_args.to_vec());
    let message = args.next_string().unwrap_or_else(|_| String::new());

    storage::set(MESSAGE_KEY, message.as_bytes());
    abi::generate_event(&format!("Message updated to {}", message));

    Args::new().into_bytes()
}

#[massa_export]
pub fn get_message(_binary_args: &[u8]) -> alloc::vec::Vec<u8> {
    let value = storage::get(MESSAGE_KEY);
    let message = core::str::from_utf8(&value).unwrap_or("");

    let mut out = Args::new();
    out.add_string(message);
    out.into_bytes()
}
