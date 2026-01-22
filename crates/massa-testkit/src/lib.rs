//! Test framework for executing smart contracts with `massa-sc-runtime`.
//!
//! Use `TestRuntime` to execute exported functions against a realistic
//! runtime interface. This is intended for integration-style tests that
//! validate ABI behavior and storage/event side effects.
//!
//! # Example
//! ```rust,no_run
//! use massa_testkit::TestRuntime;
//! use massa_types::Args;
//!
//! let wasm = std::fs::read("target/wasm32v1-none/release/hello_world.wasm")?;
//! let mut args = Args::new();
//! args.add_string("init");
//!
//! let runtime = TestRuntime::new();
//! let response = runtime.execute(&wasm, "constructor", &args.into_bytes())?;
//! # let _ = response;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use anyhow::Result as AnyResult;
use massa_proto_rs::massa::model::v1::{
    AddressCategory, ComparisonResult, NativeAmount, NativeTime, Slot,
};
use massa_sc_runtime::{Compiler, CondomLimits, GasCosts, RuntimeModule, run_function};
use massa_sc_runtime::{Interface, InterfaceClone, Response, Result};
use sha2::Digest;

#[derive(Clone, Default)]
/// In-memory runtime interface implementation for tests.
pub struct TestInterface {
    datastore: Arc<Mutex<BTreeMap<Vec<u8>, Vec<u8>>>>,
    op_datastore: Arc<Mutex<BTreeMap<Vec<u8>, Vec<u8>>>>,
    events: Arc<Mutex<Vec<String>>>,
    call_stack: Arc<Mutex<Vec<String>>>,
}

impl TestInterface {
    /// Create a new instance with default in-memory state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the call stack for subsequent executions.
    pub fn set_call_stack(&self, stack: Vec<String>) {
        let mut guard = self.call_stack.lock().unwrap();
        *guard = stack;
    }

    /// Return collected events emitted by the runtime.
    pub fn events(&self) -> Vec<String> {
        self.events.lock().unwrap().clone()
    }

    /// Seed the datastore with a key/value pair.
    pub fn set_datastore(&self, key: &[u8], value: &[u8]) {
        self.datastore
            .lock()
            .unwrap()
            .insert(key.to_vec(), value.to_vec());
    }
}

impl InterfaceClone for TestInterface {
    fn clone_box(&self) -> Box<dyn Interface> {
        Box::new(self.clone())
    }
}

impl Interface for TestInterface {
    fn increment_recursion_counter(&self) -> Result<()> {
        Ok(())
    }

    fn decrement_recursion_counter(&self) -> Result<()> {
        Ok(())
    }

    fn get_interface_version(&self) -> Result<u32> {
        Ok(0)
    }

    fn init_call(&self, _address: &str, _raw_coins: u64) -> Result<Vec<u8>> {
        Ok(vec![])
    }

    fn init_call_wasmv1(&self, _address: &str, _raw_coins: NativeAmount) -> Result<Vec<u8>> {
        Ok(vec![])
    }

    fn finish_call(&self) -> Result<()> {
        Ok(())
    }

    fn get_balance(&self) -> Result<u64> {
        Ok(0)
    }

    fn get_balance_for(&self, _address: &str) -> Result<u64> {
        Ok(0)
    }

    fn get_balance_wasmv1(&self, _address: Option<String>) -> Result<NativeAmount> {
        Ok(NativeAmount::default())
    }

    fn transfer_coins(&self, _to_address: &str, _raw_amount: u64) -> Result<()> {
        Ok(())
    }

    fn transfer_coins_for(
        &self,
        _from_address: &str,
        _to_address: &str,
        _raw_amount: u64,
    ) -> Result<()> {
        Ok(())
    }

    fn transfer_coins_wasmv1(
        &self,
        _to_address: String,
        _raw_amount: NativeAmount,
        _from_address: Option<String>,
    ) -> Result<()> {
        Ok(())
    }

    fn get_call_coins_wasmv1(&self) -> Result<NativeAmount> {
        Ok(NativeAmount::default())
    }

    fn raw_set_bytecode(&self, _bytecode: &[u8]) -> Result<()> {
        Ok(())
    }

    fn raw_set_bytecode_for(&self, _address: &str, _bytecode: &[u8]) -> Result<()> {
        Ok(())
    }

    fn set_bytecode_wasmv1(&self, _bytecode: &[u8], _address: Option<String>) -> Result<()> {
        Ok(())
    }

    fn create_module(&self, _module: &[u8]) -> Result<String> {
        Ok("AS_TEST_ADDR".to_string())
    }

    fn print(&self, _message: &str) -> Result<()> {
        Ok(())
    }

    fn get_keys(&self, prefix: Option<&[u8]>) -> Result<BTreeSet<Vec<u8>>> {
        let guard = self.datastore.lock().unwrap();
        let mut out = BTreeSet::new();
        for key in guard.keys() {
            if prefix.map(|p| key.starts_with(p)).unwrap_or(true) {
                out.insert(key.clone());
            }
        }
        Ok(out)
    }

    fn get_keys_for(&self, _address: &str, prefix: Option<&[u8]>) -> Result<BTreeSet<Vec<u8>>> {
        self.get_keys(prefix)
    }

    fn get_ds_keys_wasmv1(
        &self,
        prefix: &[u8],
        _address: Option<String>,
    ) -> Result<BTreeSet<Vec<u8>>> {
        self.get_keys(Some(prefix))
    }

    fn raw_get_data(&self, key: &[u8]) -> Result<Vec<u8>> {
        Ok(self
            .datastore
            .lock()
            .unwrap()
            .get(key)
            .cloned()
            .unwrap_or_default())
    }

    fn raw_get_data_for(&self, _address: &str, key: &[u8]) -> Result<Vec<u8>> {
        self.raw_get_data(key)
    }

    fn get_ds_value_wasmv1(&self, key: &[u8], _address: Option<String>) -> Result<Vec<u8>> {
        self.raw_get_data(key)
    }

    fn raw_set_data(&self, key: &[u8], value: &[u8]) -> Result<()> {
        self.datastore
            .lock()
            .unwrap()
            .insert(key.to_vec(), value.to_vec());
        Ok(())
    }

    fn raw_set_data_for(&self, _address: &str, key: &[u8], value: &[u8]) -> Result<()> {
        self.raw_set_data(key, value)
    }

    fn set_ds_value_wasmv1(
        &self,
        key: &[u8],
        value: &[u8],
        _address: Option<String>,
    ) -> Result<()> {
        self.raw_set_data(key, value)
    }

    fn raw_append_data(&self, key: &[u8], value: &[u8]) -> Result<()> {
        let mut guard = self.datastore.lock().unwrap();
        let entry = guard.entry(key.to_vec()).or_default();
        entry.extend_from_slice(value);
        Ok(())
    }

    fn raw_append_data_for(&self, _address: &str, key: &[u8], value: &[u8]) -> Result<()> {
        self.raw_append_data(key, value)
    }

    fn append_ds_value_wasmv1(
        &self,
        key: &[u8],
        value: &[u8],
        _address: Option<String>,
    ) -> Result<()> {
        self.raw_append_data(key, value)
    }

    fn raw_delete_data(&self, key: &[u8]) -> Result<()> {
        self.datastore.lock().unwrap().remove(key);
        Ok(())
    }

    fn raw_delete_data_for(&self, _address: &str, key: &[u8]) -> Result<()> {
        self.raw_delete_data(key)
    }

    fn delete_ds_entry_wasmv1(&self, key: &[u8], _address: Option<String>) -> Result<()> {
        self.raw_delete_data(key)
    }

    fn has_data(&self, key: &[u8]) -> Result<bool> {
        Ok(self.datastore.lock().unwrap().contains_key(key))
    }

    fn has_data_for(&self, _address: &str, key: &[u8]) -> Result<bool> {
        self.has_data(key)
    }

    fn ds_entry_exists_wasmv1(&self, key: &[u8], _address: Option<String>) -> Result<bool> {
        self.has_data(key)
    }

    fn raw_get_bytecode(&self) -> Result<Vec<u8>> {
        Ok(vec![])
    }

    fn raw_get_bytecode_for(&self, _address: &str) -> Result<Vec<u8>> {
        Ok(vec![])
    }

    fn get_bytecode_wasmv1(&self, _address: Option<String>) -> Result<Vec<u8>> {
        Ok(vec![])
    }

    fn get_op_keys(&self, prefix: Option<&[u8]>) -> Result<Vec<Vec<u8>>> {
        let guard = self.op_datastore.lock().unwrap();
        let mut out = Vec::new();
        for key in guard.keys() {
            if prefix.map(|p| key.starts_with(p)).unwrap_or(true) {
                out.push(key.clone());
            }
        }
        Ok(out)
    }

    fn get_op_keys_wasmv1(&self, prefix: &[u8]) -> Result<Vec<Vec<u8>>> {
        self.get_op_keys(Some(prefix))
    }

    fn op_entry_exists(&self, key: &[u8]) -> Result<bool> {
        Ok(self.op_datastore.lock().unwrap().contains_key(key))
    }

    fn get_op_data(&self, key: &[u8]) -> Result<Vec<u8>> {
        Ok(self
            .op_datastore
            .lock()
            .unwrap()
            .get(key)
            .cloned()
            .unwrap_or_default())
    }

    fn caller_has_write_access(&self) -> Result<bool> {
        Ok(true)
    }

    fn hash(&self, data: &[u8]) -> Result<[u8; 32]> {
        self.hash_sha256(data)
    }

    fn hash_blake3(&self, bytes: &[u8]) -> Result<[u8; 32]> {
        self.hash_sha256(bytes)
    }

    fn signature_verify(&self, _data: &[u8], _signature: &str, _public_key: &str) -> Result<bool> {
        Ok(true)
    }

    fn evm_signature_verify(
        &self,
        _message: &[u8],
        _signature: &[u8],
        _public_key: &[u8],
    ) -> Result<bool> {
        Ok(true)
    }

    fn evm_get_address_from_pubkey(&self, _public_key: &[u8]) -> Result<Vec<u8>> {
        Ok(vec![])
    }

    fn evm_get_pubkey_from_signature(&self, _hash: &[u8], _signature: &[u8]) -> Result<Vec<u8>> {
        Ok(vec![])
    }

    fn is_address_eoa(&self, _address: &str) -> Result<bool> {
        Ok(true)
    }

    fn address_from_public_key(&self, _public_key: &str) -> Result<String> {
        Ok("".to_string())
    }

    fn validate_address(&self, _address: &str) -> Result<bool> {
        Ok(true)
    }

    fn get_time(&self) -> Result<u64> {
        Ok(0)
    }

    fn unsafe_random(&self) -> Result<i64> {
        Ok(4)
    }

    fn unsafe_random_f64(&self) -> Result<f64> {
        Ok(0.5)
    }

    fn unsafe_random_wasmv1(&self, num_bytes: u64) -> Result<Vec<u8>> {
        Ok(vec![0u8; num_bytes as usize])
    }

    fn get_current_period(&self) -> Result<u64> {
        Ok(0)
    }

    fn get_current_thread(&self) -> Result<u8> {
        Ok(0)
    }

    fn get_current_slot(&self) -> Result<Slot> {
        Ok(Slot {
            period: 0,
            thread: 0,
        })
    }

    fn get_owned_addresses(&self) -> Result<Vec<String>> {
        Ok(vec![])
    }

    fn get_call_stack(&self) -> Result<Vec<String>> {
        Ok(self.call_stack.lock().unwrap().clone())
    }

    fn generate_event(&self, event: String) -> Result<()> {
        self.events.lock().unwrap().push(event);
        Ok(())
    }

    fn generate_event_wasmv1(&self, _event: Vec<u8>) -> Result<()> {
        Ok(())
    }

    fn get_module(&self, bytecode: &[u8], _gas_limit: u64) -> Result<RuntimeModule> {
        let gas_costs = gas_costs()?;
        RuntimeModule::new(bytecode, gas_costs, Compiler::CL, CondomLimits::default())
            .map_err(|e| format!("{e}").into())
    }

    fn get_tmp_module(&self, bytecode: &[u8], _gas_limit: u64) -> Result<RuntimeModule> {
        let gas_costs = gas_costs()?;
        RuntimeModule::new(bytecode, gas_costs, Compiler::SP, CondomLimits::default())
            .map_err(|e| format!("{e}").into())
    }

    fn send_message(
        &self,
        _target_address: &str,
        _target_handler: &str,
        _validity_start: (u64, u8),
        _validity_end: (u64, u8),
        _max_gas: u64,
        _raw_fee: u64,
        _raw_coins: u64,
        _data: &[u8],
        _filter: Option<(&str, Option<&[u8]>)>,
    ) -> Result<()> {
        Ok(())
    }

    fn get_origin_operation_id(&self) -> Result<Option<String>> {
        Ok(None)
    }

    fn hash_sha256(&self, bytes: &[u8]) -> Result<[u8; 32]> {
        let mut hasher = sha2::Sha256::new();
        hasher.update(bytes);
        let digest = hasher.finalize();
        let mut out = [0u8; 32];
        out.copy_from_slice(&digest[..]);
        Ok(out)
    }

    fn hash_keccak256(&self, bytes: &[u8]) -> Result<[u8; 32]> {
        let mut hasher = sha3::Keccak256::new();
        hasher.update(bytes);
        let digest = hasher.finalize();
        let mut out = [0u8; 32];
        out.copy_from_slice(&digest[..]);
        Ok(out)
    }

    fn chain_id(&self) -> Result<u64> {
        Ok(0)
    }

    fn get_deferred_call_quote(
        &self,
        _target_slot: (u64, u8),
        _gas_limit: u64,
        _params_size: u64,
    ) -> Result<(bool, u64)> {
        Ok((true, 0))
    }

    fn deferred_call_register(
        &self,
        _target_addr: &str,
        _target_func: &str,
        _target_slot: (u64, u8),
        _max_gas: u64,
        _params: &[u8],
        _coins: u64,
    ) -> Result<String> {
        Ok("".to_string())
    }

    fn deferred_call_exists(&self, _id: &str) -> Result<bool> {
        Ok(false)
    }

    fn deferred_call_cancel(&self, _id: &str) -> Result<()> {
        Ok(())
    }

    fn native_amount_from_str_wasmv1(&self, _amount: &str) -> Result<NativeAmount> {
        Ok(NativeAmount::default())
    }

    fn native_amount_to_string_wasmv1(&self, _amount: &NativeAmount) -> Result<String> {
        Ok("0".to_string())
    }

    fn check_native_amount_wasmv1(&self, _amount: &NativeAmount) -> Result<bool> {
        Ok(true)
    }

    fn add_native_amount_wasmv1(
        &self,
        _amount1: &NativeAmount,
        _amount2: &NativeAmount,
    ) -> Result<NativeAmount> {
        Ok(NativeAmount::default())
    }

    fn sub_native_amount_wasmv1(
        &self,
        _amount1: &NativeAmount,
        _amount2: &NativeAmount,
    ) -> Result<NativeAmount> {
        Ok(NativeAmount::default())
    }

    fn scalar_mul_native_amount_wasmv1(
        &self,
        _amount: &NativeAmount,
        _factor: u64,
    ) -> Result<NativeAmount> {
        Ok(NativeAmount::default())
    }

    fn scalar_div_rem_native_amount_wasmv1(
        &self,
        _dividend: &NativeAmount,
        _divisor: u64,
    ) -> Result<(NativeAmount, NativeAmount)> {
        Ok((NativeAmount::default(), NativeAmount::default()))
    }

    fn div_rem_native_amount_wasmv1(
        &self,
        _dividend: &NativeAmount,
        _divisor: &NativeAmount,
    ) -> Result<(u64, NativeAmount)> {
        Ok((0, NativeAmount::default()))
    }

    fn check_address_wasmv1(&self, _to_check: &str) -> Result<bool> {
        Ok(true)
    }

    fn check_pubkey_wasmv1(&self, _to_check: &str) -> Result<bool> {
        Ok(true)
    }

    fn check_signature_wasmv1(&self, _to_check: &str) -> Result<bool> {
        Ok(true)
    }

    fn get_address_category_wasmv1(&self, _to_check: &str) -> Result<AddressCategory> {
        Ok(AddressCategory::Unspecified)
    }

    fn get_address_version_wasmv1(&self, _address: &str) -> Result<u64> {
        Ok(0)
    }

    fn get_pubkey_version_wasmv1(&self, _pubkey: &str) -> Result<u64> {
        Ok(0)
    }

    fn get_signature_version_wasmv1(&self, _signature: &str) -> Result<u64> {
        Ok(0)
    }

    fn checked_add_native_time_wasmv1(
        &self,
        _time1: &NativeTime,
        _time2: &NativeTime,
    ) -> Result<NativeTime> {
        Ok(NativeTime::default())
    }

    fn checked_sub_native_time_wasmv1(
        &self,
        _time1: &NativeTime,
        _time2: &NativeTime,
    ) -> Result<NativeTime> {
        Ok(NativeTime::default())
    }

    fn checked_mul_native_time_wasmv1(
        &self,
        _time: &NativeTime,
        _factor: u64,
    ) -> Result<NativeTime> {
        Ok(NativeTime::default())
    }

    fn checked_scalar_div_native_time_wasmv1(
        &self,
        _dividend: &NativeTime,
        _divisor: u64,
    ) -> Result<(NativeTime, NativeTime)> {
        Ok((NativeTime::default(), NativeTime::default()))
    }

    fn checked_div_native_time_wasmv1(
        &self,
        _dividend: &NativeTime,
        _divisor: &NativeTime,
    ) -> Result<(u64, NativeTime)> {
        Ok((0, NativeTime::default()))
    }

    fn base58_check_to_bytes_wasmv1(&self, _s: &str) -> Result<Vec<u8>> {
        Ok(vec![])
    }

    fn bytes_to_base58_check_wasmv1(&self, _bytes: &[u8]) -> String {
        "".to_string()
    }

    fn compare_address_wasmv1(&self, _left: &str, _right: &str) -> Result<ComparisonResult> {
        Ok(ComparisonResult::Equal)
    }

    fn compare_native_amount_wasmv1(
        &self,
        _left: &NativeAmount,
        _right: &NativeAmount,
    ) -> Result<ComparisonResult> {
        Ok(ComparisonResult::Equal)
    }

    fn compare_native_time_wasmv1(
        &self,
        _left: &NativeTime,
        _right: &NativeTime,
    ) -> Result<ComparisonResult> {
        Ok(ComparisonResult::Equal)
    }

    fn compare_pub_key_wasmv1(&self, _left: &str, _right: &str) -> Result<ComparisonResult> {
        Ok(ComparisonResult::Equal)
    }

    fn save_gas_remaining_before_subexecution(&self, _gas_used_until: u64) {}
}

#[derive(Clone, Default)]
/// Convenience wrapper to execute WASM with massa-sc-runtime.
pub struct TestRuntime {
    pub interface: TestInterface,
}

impl TestRuntime {
    /// Create a new instance with default in-memory state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Execute a function in the provided WASM module.
    pub fn execute(&self, wasm: &[u8], function: &str, args: &[u8]) -> AnyResult<Response> {
        let gas_costs = gas_costs()?;
        let rt_module = RuntimeModule::new(
            wasm,
            gas_costs.clone(),
            Compiler::SP,
            CondomLimits::default(),
        )?;
        let response = run_function(
            &self.interface,
            rt_module,
            function,
            args,
            100_000_000,
            gas_costs,
            CondomLimits::default(),
        )?;
        Ok(response)
    }
}

fn gas_costs() -> Result<GasCosts> {
    let path =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/abi_gas_costs.json");
    GasCosts::new(path)
}

// Work around missing __rust_probestack symbol when linking wasmer in tests.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[unsafe(no_mangle)]
pub extern "C" fn __rust_probestack() {}
