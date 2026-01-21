//! Massa ABI bindings.
//!
//! These functions are thin, zero-overhead wrappers over the host imports
//! exposed by the Massa node for AssemblyScript smart contracts.
//!
//! # Usage
//! - Functions that accept `&str` or `&[u8]` will allocate AS-compatible
//!   buffers internally.
//! - Return values are plain Rust `String`/`Vec<u8>` decoded from AS memory.
//!
//! # Example
//! ```rust,no_run
//! use massa_sc_sdk::{abi, Args};
//!
//! let mut args = Args::new();
//! args.add_u64(1).add_u64(2);
//! let result = abi::call("AS1...", "process", &args.into_bytes(), 0);
//! # let _ = result;
//! ```

use alloc::string::String;
use alloc::vec::Vec;

use crate::memory::{alloc_buffer, alloc_string, read_buffer, read_string};

#[link(wasm_import_module = "massa")]
unsafe extern "C" {
    fn assembly_script_call(address: i32, function: i32, param: i32, call_coins: i64) -> i32;
    fn assembly_script_local_call(address: i32, function: i32, param: i32) -> i32;
    fn assembly_script_local_execution(bytecode: i32, function: i32, param: i32) -> i32;

    fn assembly_script_generate_event(event: i32);
    fn assembly_script_print(msg: i32);

    fn assembly_script_get_remaining_gas() -> i64;
    fn assembly_script_get_call_coins() -> i64;
    fn assembly_script_get_time() -> i64;

    fn assembly_script_get_balance() -> i64;
    fn assembly_script_get_balance_for(address: i32) -> i64;

    fn assembly_script_transfer_coins(to_address: i32, raw_amount: i64);
    fn assembly_script_transfer_coins_for(from_address: i32, to_address: i32, raw_amount: i64);

    fn assembly_script_set_data(key: i32, value: i32);
    fn assembly_script_get_data(key: i32) -> i32;
    fn assembly_script_has_data(key: i32) -> i32;
    fn assembly_script_delete_data(key: i32);
    fn assembly_script_append_data(key: i32, value: i32);

    fn assembly_script_set_data_for(address: i32, key: i32, value: i32);
    fn assembly_script_get_data_for(address: i32, key: i32) -> i32;
    fn assembly_script_has_data_for(address: i32, key: i32) -> i32;
    fn assembly_script_delete_data_for(address: i32, key: i32);
    fn assembly_script_append_data_for(address: i32, key: i32, value: i32);

    fn assembly_script_get_call_stack() -> i32;
    fn assembly_script_get_owned_addresses() -> i32;

    fn assembly_script_get_op_keys() -> i32;
    fn assembly_script_get_op_keys_prefix(prefix: i32) -> i32;
    fn assembly_script_has_op_key(key: i32) -> i32;
    fn assembly_script_get_op_data(key: i32) -> i32;

    fn assembly_script_hash(value: i32) -> i32;
    fn assembly_script_hash_sha256(value: i32) -> i32;
    fn assembly_script_keccak256_hash(value: i32) -> i32;

    fn assembly_script_signature_verify(data: i32, signature: i32, public_key: i32) -> i32;
    fn assembly_script_evm_signature_verify(data: i32, signature: i32, public_key: i32) -> i32;
    fn assembly_script_evm_get_address_from_pubkey(public_key: i32) -> i32;
    fn assembly_script_evm_get_pubkey_from_signature(data: i32, signature: i32) -> i32;

    fn assembly_script_is_address_eoa(address: i32) -> i32;
    fn assembly_script_address_from_public_key(public_key: i32) -> i32;
    fn assembly_script_validate_address(address: i32) -> i32;

    fn assembly_script_unsafe_random() -> i64;

    fn assembly_script_get_origin_operation_id() -> i32;
    fn assembly_script_get_current_period() -> i64;
    fn assembly_script_get_current_thread() -> i32;

    fn assembly_script_set_bytecode(bytecode: i32);
    fn assembly_script_set_bytecode_for(address: i32, bytecode: i32);
    fn assembly_script_get_bytecode() -> i32;
    fn assembly_script_get_bytecode_for(address: i32) -> i32;

    fn assembly_script_caller_has_write_access() -> i32;
    fn assembly_script_function_exists(address: i32, function: i32) -> i32;
    fn assembly_script_chain_id() -> u64;

    fn assembly_script_get_deferred_call_quote(
        deferred_call_period: i64,
        deferred_call_thread: i32,
        max_gas: i64,
        params_size: i64,
    ) -> u64;
    fn assembly_script_deferred_call_register(
        target_address: i32,
        target_function: i32,
        target_period: i64,
        target_thread: i32,
        max_gas: i64,
        params: i32,
        raw_coins: i64,
    ) -> i32;
    fn assembly_script_deferred_call_exists(deferred_id: i32) -> i32;
    fn assembly_script_deferred_call_cancel(deferred_id: i32);
}

/// Call a function on another smart contract and return its result bytes.
///
/// `params` should be an `Args`-encoded buffer. The return value is raw bytes
/// that you can parse with `Args::from_bytes` when the callee returns `Args`.
///
/// ```rust,no_run
/// use massa_sc_sdk::{abi, Args};
///
/// let mut args = Args::new();
/// args.add_u64(10).add_u64(20);
/// let response = abi::call("AS1...", "add", &args.into_bytes(), 0);
/// let mut decoded = Args::from_bytes(response);
/// let sum = decoded.next_u64().unwrap();
/// # let _ = sum;
/// ```
pub fn call(address: &str, function: &str, params: &[u8], coins: u64) -> Vec<u8> {
    let address_ptr = alloc_string(address);
    let function_ptr = alloc_string(function);
    let params_ptr = alloc_buffer(params);
    let ret_ptr =
        unsafe { assembly_script_call(address_ptr, function_ptr, params_ptr, coins as i64) };
    read_buffer(ret_ptr)
}

/// Call a function on another contract locally (no state change).
///
/// This does not modify on-chain state and is useful for read-only calls.
/// The return bytes follow the same conventions as `call`.
pub fn local_call(address: &str, function: &str, params: &[u8]) -> Vec<u8> {
    let address_ptr = alloc_string(address);
    let function_ptr = alloc_string(function);
    let params_ptr = alloc_buffer(params);
    let ret_ptr = unsafe { assembly_script_local_call(address_ptr, function_ptr, params_ptr) };
    read_buffer(ret_ptr)
}

/// Execute raw bytecode locally and return its result bytes.
///
/// This runs the given bytecode without deploying it, useful for testing or
/// simulating execution with custom entry points.
pub fn local_execution(bytecode: &[u8], function: &str, params: &[u8]) -> Vec<u8> {
    let bytecode_ptr = alloc_buffer(bytecode);
    let function_ptr = alloc_string(function);
    let params_ptr = alloc_buffer(params);
    let ret_ptr =
        unsafe { assembly_script_local_execution(bytecode_ptr, function_ptr, params_ptr) };
    read_buffer(ret_ptr)
}

/// Emit an event string to the Massa event system.
///
/// Events are UTF-16 in the host ABI; this wrapper handles encoding.
///
/// ```rust,no_run
/// use massa_sc_sdk::abi;
///
/// abi::generate_event("hello from rust");
/// ```
pub fn generate_event(event: &str) {
    let ptr = alloc_string(event);
    unsafe { assembly_script_generate_event(ptr) };
}

/// Print a message via the node (debug output/event).
pub fn print(msg: &str) {
    let ptr = alloc_string(msg);
    unsafe { assembly_script_print(ptr) };
}

/// Return remaining gas for the current execution.
pub fn get_remaining_gas() -> i64 {
    unsafe { assembly_script_get_remaining_gas() }
}

/// Return coins attached to the current call.
pub fn get_call_coins() -> i64 {
    unsafe { assembly_script_get_call_coins() }
}

/// Return current time in milliseconds.
pub fn get_time() -> i64 {
    unsafe { assembly_script_get_time() }
}

/// Return balance for the current address.
pub fn get_balance() -> i64 {
    unsafe { assembly_script_get_balance() }
}

/// Return balance for a specific address.
pub fn get_balance_for(address: &str) -> i64 {
    let ptr = alloc_string(address);
    unsafe { assembly_script_get_balance_for(ptr) }
}

/// Transfer coins from caller to target address.
pub fn transfer_coins(to_address: &str, amount: u64) {
    let ptr = alloc_string(to_address);
    unsafe { assembly_script_transfer_coins(ptr, amount as i64) };
}

/// Transfer coins from specified address to target address.
pub fn transfer_coins_for(from_address: &str, to_address: &str, amount: u64) {
    let from_ptr = alloc_string(from_address);
    let to_ptr = alloc_string(to_address);
    unsafe { assembly_script_transfer_coins_for(from_ptr, to_ptr, amount as i64) };
}

/// Set a datastore entry for current address.
pub fn storage_set(key: &[u8], value: &[u8]) {
    let key_ptr = alloc_buffer(key);
    let value_ptr = alloc_buffer(value);
    unsafe { assembly_script_set_data(key_ptr, value_ptr) };
}

/// Get a datastore entry for current address.
pub fn storage_get(key: &[u8]) -> Vec<u8> {
    let key_ptr = alloc_buffer(key);
    let ret_ptr = unsafe { assembly_script_get_data(key_ptr) };
    read_buffer(ret_ptr)
}

/// Check if a datastore entry exists for current address.
pub fn storage_has(key: &[u8]) -> bool {
    let key_ptr = alloc_buffer(key);
    unsafe { assembly_script_has_data(key_ptr) != 0 }
}

/// Delete a datastore entry for current address.
pub fn storage_delete(key: &[u8]) {
    let key_ptr = alloc_buffer(key);
    unsafe { assembly_script_delete_data(key_ptr) };
}

/// Append data to a datastore entry for current address.
pub fn storage_append(key: &[u8], value: &[u8]) {
    let key_ptr = alloc_buffer(key);
    let value_ptr = alloc_buffer(value);
    unsafe { assembly_script_append_data(key_ptr, value_ptr) };
}

/// Set a datastore entry for a specific address.
pub fn storage_set_for(address: &str, key: &[u8], value: &[u8]) {
    let addr_ptr = alloc_string(address);
    let key_ptr = alloc_buffer(key);
    let value_ptr = alloc_buffer(value);
    unsafe { assembly_script_set_data_for(addr_ptr, key_ptr, value_ptr) };
}

/// Get a datastore entry for a specific address.
pub fn storage_get_for(address: &str, key: &[u8]) -> Vec<u8> {
    let addr_ptr = alloc_string(address);
    let key_ptr = alloc_buffer(key);
    let ret_ptr = unsafe { assembly_script_get_data_for(addr_ptr, key_ptr) };
    read_buffer(ret_ptr)
}

/// Check if a datastore entry exists for a specific address.
pub fn storage_has_for(address: &str, key: &[u8]) -> bool {
    let addr_ptr = alloc_string(address);
    let key_ptr = alloc_buffer(key);
    unsafe { assembly_script_has_data_for(addr_ptr, key_ptr) != 0 }
}

/// Delete a datastore entry for a specific address.
pub fn storage_delete_for(address: &str, key: &[u8]) {
    let addr_ptr = alloc_string(address);
    let key_ptr = alloc_buffer(key);
    unsafe { assembly_script_delete_data_for(addr_ptr, key_ptr) };
}

/// Append data to a datastore entry for a specific address.
pub fn storage_append_for(address: &str, key: &[u8], value: &[u8]) {
    let addr_ptr = alloc_string(address);
    let key_ptr = alloc_buffer(key);
    let value_ptr = alloc_buffer(value);
    unsafe { assembly_script_append_data_for(addr_ptr, key_ptr, value_ptr) };
}

/// Return the call stack as JSON string.
pub fn get_call_stack_json() -> String {
    let ret_ptr = unsafe { assembly_script_get_call_stack() };
    read_string(ret_ptr)
}

/// Return owned addresses as JSON string.
pub fn get_owned_addresses_json() -> String {
    let ret_ptr = unsafe { assembly_script_get_owned_addresses() };
    read_string(ret_ptr)
}

/// Return operation datastore keys (serialized).
pub fn op_get_keys() -> Vec<u8> {
    let ret_ptr = unsafe { assembly_script_get_op_keys() };
    read_buffer(ret_ptr)
}

/// Return operation datastore keys with prefix.
pub fn op_get_keys_prefix(prefix: &[u8]) -> Vec<u8> {
    let prefix_ptr = alloc_buffer(prefix);
    let ret_ptr = unsafe { assembly_script_get_op_keys_prefix(prefix_ptr) };
    read_buffer(ret_ptr)
}

/// Check if operation datastore key exists.
pub fn op_has_key(key: &[u8]) -> bool {
    let key_ptr = alloc_buffer(key);
    unsafe { assembly_script_has_op_key(key_ptr) != 0 }
}

/// Return operation datastore value for key.
pub fn op_get_data(key: &[u8]) -> Vec<u8> {
    let key_ptr = alloc_buffer(key);
    let ret_ptr = unsafe { assembly_script_get_op_data(key_ptr) };
    read_buffer(ret_ptr)
}

/// Hash bytes (blake3 in runtime).
pub fn hash(value: &[u8]) -> Vec<u8> {
    let ptr = alloc_buffer(value);
    let ret_ptr = unsafe { assembly_script_hash(ptr) };
    read_buffer(ret_ptr)
}

/// SHA-256 hash of bytes.
pub fn hash_sha256(value: &[u8]) -> Vec<u8> {
    let ptr = alloc_buffer(value);
    let ret_ptr = unsafe { assembly_script_hash_sha256(ptr) };
    read_buffer(ret_ptr)
}

/// Keccak256 hash of bytes.
pub fn hash_keccak256(value: &[u8]) -> Vec<u8> {
    let ptr = alloc_buffer(value);
    let ret_ptr = unsafe { assembly_script_keccak256_hash(ptr) };
    read_buffer(ret_ptr)
}

/// Verify a textual signature over textual data.
pub fn signature_verify(data: &str, signature: &str, public_key: &str) -> bool {
    let data_ptr = alloc_string(data);
    let sig_ptr = alloc_string(signature);
    let pub_ptr = alloc_string(public_key);
    unsafe { assembly_script_signature_verify(data_ptr, sig_ptr, pub_ptr) != 0 }
}

/// Verify EVM signature for raw bytes.
pub fn evm_signature_verify(data: &[u8], signature: &[u8], public_key: &[u8]) -> bool {
    let data_ptr = alloc_buffer(data);
    let sig_ptr = alloc_buffer(signature);
    let pub_ptr = alloc_buffer(public_key);
    unsafe { assembly_script_evm_signature_verify(data_ptr, sig_ptr, pub_ptr) != 0 }
}

/// Get EVM address from public key bytes.
pub fn evm_get_address_from_pubkey(public_key: &[u8]) -> Vec<u8> {
    let pub_ptr = alloc_buffer(public_key);
    let ret_ptr = unsafe { assembly_script_evm_get_address_from_pubkey(pub_ptr) };
    read_buffer(ret_ptr)
}

/// Recover EVM public key from signature.
pub fn evm_get_pubkey_from_signature(data: &[u8], signature: &[u8]) -> Vec<u8> {
    let data_ptr = alloc_buffer(data);
    let sig_ptr = alloc_buffer(signature);
    let ret_ptr = unsafe { assembly_script_evm_get_pubkey_from_signature(data_ptr, sig_ptr) };
    read_buffer(ret_ptr)
}

/// Return true if address is an EOA.
pub fn is_address_eoa(address: &str) -> bool {
    let ptr = alloc_string(address);
    unsafe { assembly_script_is_address_eoa(ptr) != 0 }
}

/// Convert public key string to address.
pub fn address_from_public_key(public_key: &str) -> String {
    let ptr = alloc_string(public_key);
    let ret_ptr = unsafe { assembly_script_address_from_public_key(ptr) };
    read_string(ret_ptr)
}

/// Validate an address string.
pub fn validate_address(address: &str) -> bool {
    let ptr = alloc_string(address);
    unsafe { assembly_script_validate_address(ptr) != 0 }
}

/// Get unsafe random number (predictable).
pub fn unsafe_random() -> i64 {
    unsafe { assembly_script_unsafe_random() }
}

/// Return origin operation id string, if any.
pub fn get_origin_operation_id() -> String {
    let ret_ptr = unsafe { assembly_script_get_origin_operation_id() };
    read_string(ret_ptr)
}

/// Return current execution period.
pub fn get_current_period() -> i64 {
    unsafe { assembly_script_get_current_period() }
}

/// Return current execution thread.
pub fn get_current_thread() -> i32 {
    unsafe { assembly_script_get_current_thread() }
}

/// Set bytecode for current address.
pub fn set_bytecode(bytecode: &[u8]) {
    let ptr = alloc_buffer(bytecode);
    unsafe { assembly_script_set_bytecode(ptr) };
}

/// Set bytecode for specified address.
pub fn set_bytecode_for(address: &str, bytecode: &[u8]) {
    let addr_ptr = alloc_string(address);
    let code_ptr = alloc_buffer(bytecode);
    unsafe { assembly_script_set_bytecode_for(addr_ptr, code_ptr) };
}

/// Get bytecode for current address.
pub fn get_bytecode() -> Vec<u8> {
    let ret_ptr = unsafe { assembly_script_get_bytecode() };
    read_buffer(ret_ptr)
}

/// Get bytecode for specified address.
pub fn get_bytecode_for(address: &str) -> Vec<u8> {
    let addr_ptr = alloc_string(address);
    let ret_ptr = unsafe { assembly_script_get_bytecode_for(addr_ptr) };
    read_buffer(ret_ptr)
}

/// Return true if caller has write access.
pub fn caller_has_write_access() -> bool {
    unsafe { assembly_script_caller_has_write_access() != 0 }
}

/// Return true if function exists at address.
pub fn function_exists(address: &str, function: &str) -> bool {
    let addr_ptr = alloc_string(address);
    let func_ptr = alloc_string(function);
    unsafe { assembly_script_function_exists(addr_ptr, func_ptr) != 0 }
}

/// Return chain id.
pub fn chain_id() -> u64 {
    unsafe { assembly_script_chain_id() }
}

/// Estimate deferred call price for a target slot.
pub fn deferred_call_quote(period: i64, thread: i32, max_gas: i64, params_size: i64) -> u64 {
    unsafe { assembly_script_get_deferred_call_quote(period, thread, max_gas, params_size) }
}

/// Register a deferred call and return its id.
pub fn deferred_call_register(
    address: &str,
    function: &str,
    period: i64,
    thread: i32,
    max_gas: i64,
    params: &[u8],
    coins: u64,
) -> String {
    let addr_ptr = alloc_string(address);
    let func_ptr = alloc_string(function);
    let params_ptr = alloc_buffer(params);
    let ret_ptr = unsafe {
        assembly_script_deferred_call_register(
            addr_ptr,
            func_ptr,
            period,
            thread,
            max_gas,
            params_ptr,
            coins as i64,
        )
    };
    read_string(ret_ptr)
}

/// Check if deferred call exists.
pub fn deferred_call_exists(deferred_id: &str) -> bool {
    let ptr = alloc_string(deferred_id);
    unsafe { assembly_script_deferred_call_exists(ptr) != 0 }
}

/// Cancel a deferred call.
pub fn deferred_call_cancel(deferred_id: &str) {
    let ptr = alloc_string(deferred_id);
    unsafe { assembly_script_deferred_call_cancel(ptr) };
}
