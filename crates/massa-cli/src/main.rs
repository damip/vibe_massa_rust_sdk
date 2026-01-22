//! Massa CLI for deploying and calling smart contracts via JSON-RPC.
//!
//! # Quick usage
//! ```bash
//! massa-cli args --arg string:hello --out ./call.args
//! massa-cli deploy --rpc https://buildnet.massa.net/api/v2 \
//!   --private-key <SECRET> \
//!   --bytecode ./contract.wasm \
//!   --args-file ./constructor.args \
//!   --coins 1
//! massa-cli call --rpc https://buildnet.massa.net/api/v2 \
//!   --private-key <SECRET> \
//!   --target <ADDRESS> \
//!   --function set_message \
//!   --args-file ./call.args \
//!   --coins 0
//! massa-cli events --rpc https://buildnet.massa.net/api/v2 \
//!   --operation-id <OP_ID> --final-only
//! ```
//!
//! # Notes
//! - `args` builds serialized `Args` bytes for constructor or call inputs.
//! - `deploy` can strip custom WASM sections for compatibility.
//! - `events` reads and decodes event data for an operation id.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;
use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use clap::{Parser, Subcommand};
use massa_models::address::Address;
use massa_models::amount::Amount;
use massa_models::datastore::Datastore;
use massa_models::execution::EventFilter;
use massa_models::operation::{
    Operation, OperationId, OperationSerializer, OperationType, SecureShareOperation,
};
use massa_models::secure_share::SecureShareContent;
use massa_models::slot::Slot;
use massa_signature::{KeyPair, PublicKey, Signature};
use massa_types::Args;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;
use wasm_encoder::RawSection;
use wasmparser::{Parser as WasmParser, Payload};

mod deployer_bytecode;

#[derive(Parser)]
#[command(author, version, about = "Massa Rust smart-contract CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Build Args bytes from a list of typed values
    Args {
        /// Values like string:hello, u64:42, bytes-hex:deadbeef
        #[arg(long = "arg")]
        args: Vec<String>,
        /// Output file (defaults to stdout in hex)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Deploy a WASM smart contract using the deployer bytecode
    Deploy {
        #[arg(long)]
        rpc: String,
        #[arg(long)]
        private_key: String,
        #[arg(long)]
        bytecode: PathBuf,
        #[arg(long, default_value = "0")]
        coins: String,
        #[arg(long, default_value = "3980167295")]
        max_gas: u64,
        #[arg(long)]
        fee: Option<String>,
        #[arg(long, default_value = "10")]
        periods: u64,
        #[arg(long)]
        args_hex: Option<String>,
        #[arg(long)]
        args_file: Option<PathBuf>,
        #[arg(long, default_value_t = false)]
        wait_final: bool,
        /// Strip custom sections before deployment to reduce size and avoid runtime limits
        #[arg(long, default_value_t = true)]
        strip: bool,
    },
    /// Call a function on an existing smart contract
    Call {
        #[arg(long)]
        rpc: String,
        #[arg(long)]
        private_key: String,
        #[arg(long)]
        target: String,
        #[arg(long)]
        function: String,
        #[arg(long, default_value = "0")]
        coins: String,
        #[arg(long, default_value = "4294167295")]
        max_gas: u64,
        #[arg(long)]
        fee: Option<String>,
        #[arg(long, default_value = "10")]
        periods: u64,
        #[arg(long)]
        args_hex: Option<String>,
        #[arg(long)]
        args_file: Option<PathBuf>,
        #[arg(long, default_value_t = false)]
        wait_final: bool,
    },
    /// Fetch events for a given operation id
    Events {
        #[arg(long)]
        rpc: String,
        #[arg(long)]
        operation_id: String,
        #[arg(long, default_value_t = false)]
        final_only: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Args { args, out } => {
            let bytes = build_args(&args)?;
            if let Some(path) = out {
                fs::write(path, &bytes)?;
            } else {
                println!("{}", hex::encode(bytes));
            }
        }
        Commands::Deploy {
            rpc,
            private_key,
            bytecode,
            coins,
            max_gas,
            fee,
            periods,
            args_hex,
            args_file,
            wait_final,
            strip,
        } => {
            let client = RpcClient::new(&rpc);
            let status: NodeStatus = client.call("get_status", json!([])).await?;
            let args_bytes = read_args(args_hex, args_file)?;
            let wasm_raw = fs::read(&bytecode).context("failed to read bytecode")?;
            let wasm = if strip {
                strip_custom_sections(&wasm_raw)?
            } else {
                wasm_raw
            };

            let coins_amount = Amount::from_str(&coins)?;
            let storage_cost = storage_cost_deploy(wasm.len())?;
            let max_coins = coins_amount.saturating_add(storage_cost);
            let fee_amount = fee
                .map(|f| Amount::from_str(&f))
                .transpose()?
                .unwrap_or(status.minimal_fees);

            let expire_period = status
                .last_slot
                .map(|slot| slot.period.saturating_add(periods))
                .unwrap_or(periods);

            let datastore = populate_datastore(&wasm, &args_bytes, &coins_amount);

            let operation = Operation {
                fee: fee_amount,
                expire_period,
                op: OperationType::ExecuteSC {
                    data: deployer_bytecode::DEPLOYER_BYTECODE.to_vec(),
                    max_gas,
                    max_coins,
                    datastore,
                },
            };

            let keypair = KeyPair::from_str(&private_key)?;
            let secured: SecureShareOperation = Operation::new_verifiable(
                operation,
                OperationSerializer::new(),
                &keypair,
                status.chain_id,
            )?;

            let input = OperationInput {
                creator_public_key: secured.content_creator_pub_key,
                signature: secured.signature,
                serialized_content: secured.serialized_data,
            };

            let ids: Vec<OperationId> =
                client.call("send_operations", json!([vec![input]])).await?;
            let op_id = ids
                .first()
                .cloned()
                .ok_or_else(|| anyhow!("no operation id"))?;

            println!("operation id: {}", op_id);

            if let Some(addr) = wait_for_deployed_address(&client, op_id, wait_final).await? {
                println!("deployed address: {}", addr);
            }
        }
        Commands::Call {
            rpc,
            private_key,
            target,
            function,
            coins,
            max_gas,
            fee,
            periods,
            args_hex,
            args_file,
            wait_final,
        } => {
            let client = RpcClient::new(&rpc);
            let status: NodeStatus = client.call("get_status", json!([])).await?;
            let args_bytes = read_args(args_hex, args_file)?;

            let coins_amount = Amount::from_str(&coins)?;
            let fee_amount = fee
                .map(|f| Amount::from_str(&f))
                .transpose()?
                .unwrap_or(status.minimal_fees);

            let expire_period = status
                .last_slot
                .map(|slot| slot.period.saturating_add(periods))
                .unwrap_or(periods);

            let target_addr = Address::from_str(&target)?;

            let operation = Operation {
                fee: fee_amount,
                expire_period,
                op: OperationType::CallSC {
                    target_addr,
                    target_func: function,
                    param: args_bytes,
                    max_gas,
                    coins: coins_amount,
                },
            };

            let keypair = KeyPair::from_str(&private_key)?;
            let secured: SecureShareOperation = Operation::new_verifiable(
                operation,
                OperationSerializer::new(),
                &keypair,
                status.chain_id,
            )?;

            let input = OperationInput {
                creator_public_key: secured.content_creator_pub_key,
                signature: secured.signature,
                serialized_content: secured.serialized_data,
            };

            let ids: Vec<OperationId> =
                client.call("send_operations", json!([vec![input]])).await?;
            let op_id = ids
                .first()
                .cloned()
                .ok_or_else(|| anyhow!("no operation id"))?;
            println!("operation id: {}", op_id);

            if wait_final {
                let _ = wait_for_events(&client, op_id, true).await?;
            }
        }
        Commands::Events {
            rpc,
            operation_id,
            final_only,
        } => {
            let client = RpcClient::new(&rpc);
            let op_id = OperationId::from_str(&operation_id)?;
            let events = wait_for_events(&client, op_id, final_only).await?;
            for event in events {
                println!("{}", event.data);
            }
        }
    }

    Ok(())
}

/// Build Args bytes from typed CLI inputs.
fn build_args(raw_args: &[String]) -> Result<Vec<u8>> {
    let mut args = Args::new();
    for raw in raw_args {
        let (kind, value) = raw
            .split_once(':')
            .ok_or_else(|| anyhow!("invalid arg format: {}", raw))?;
        match kind {
            "string" => {
                args.add_string(value);
            }
            "u64" => {
                let v: u64 = value.parse()?;
                args.add_u64(v);
            }
            "u32" => {
                let v: u32 = value.parse()?;
                args.add_u32(v);
            }
            "i64" => {
                let v: i64 = value.parse()?;
                args.add_i64(v);
            }
            "i32" => {
                let v: i32 = value.parse()?;
                args.add_i32(v);
            }
            "bool" => {
                let v: bool = value.parse()?;
                args.add_bool(v);
            }
            "bytes-hex" => {
                let bytes = hex::decode(value)?;
                args.add_bytes(&bytes);
            }
            _ => return Err(anyhow!("unsupported arg type: {}", kind)),
        }
    }
    Ok(args.into_bytes())
}

/// Read serialized args from hex or file.
fn read_args(args_hex: Option<String>, args_file: Option<PathBuf>) -> Result<Vec<u8>> {
    match (args_hex, args_file) {
        (Some(hex_value), None) => Ok(hex::decode(hex_value)?),
        (None, Some(path)) => Ok(fs::read(path)?),
        (None, None) => Ok(Vec::new()),
        _ => Err(anyhow!("use only one of --args-hex or --args-file")),
    }
}

/// Compute deploy storage cost based on byte size.
fn storage_cost_deploy(byte_len: usize) -> Result<Amount> {
    let storage_byte_cost = Amount::from_str("0.0001")?;
    let byte_cost = storage_byte_cost.saturating_mul_u64(byte_len as u64);
    let account_cost = storage_byte_cost.saturating_mul_u64(10);
    Ok(byte_cost.saturating_add(account_cost))
}

/// Strip custom sections to reduce wasm size.
fn strip_custom_sections(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut module = wasm_encoder::Module::new();
    for payload in WasmParser::new(0).parse_all(bytes) {
        let payload = payload?;
        if let Payload::CustomSection(_) = payload {
            continue;
        }
        if let Some((id, range)) = payload.as_section() {
            let data = &bytes[range];
            let section = RawSection { id, data };
            module.section(&section);
        }
    }
    Ok(module.finish())
}

/// Populate deployer datastore keys for bytecode, args, and coins.
fn populate_datastore(wasm: &[u8], args: &[u8], coins: &Amount) -> Datastore {
    let mut datastore: Datastore = BTreeMap::new();

    datastore.insert(vec![0u8], (1u64).to_le_bytes().to_vec());
    datastore.insert(contract_key(0), wasm.to_vec());
    datastore.insert(args_key(0, false), args.to_vec());
    datastore.insert(
        args_key(0, true),
        coins.to_mantissa_scale().0.to_le_bytes().to_vec(),
    );

    datastore
}

/// Datastore key for contract bytecode entry.
fn contract_key(offset: u64) -> Vec<u8> {
    (offset + 1).to_le_bytes().to_vec()
}

/// Datastore key for constructor args or coins entry.
fn args_key(offset: u64, is_coins: bool) -> Vec<u8> {
    let mut args = Args::new();
    args.add_u64(offset + 1);
    args.add_bytes(&[if is_coins { 1u8 } else { 0u8 }]);
    args.into_bytes()
}

async fn wait_for_deployed_address(
    client: &RpcClient,
    operation_id: OperationId,
    final_only: bool,
) -> Result<Option<String>> {
    let events = wait_for_events(client, operation_id, final_only).await?;
    let last = events.last().ok_or_else(|| anyhow!("no events found"))?;
    if last.context.is_error {
        return Err(anyhow!("execution error: {}", last.data));
    }

    let raw = STANDARD.decode(&last.data)?;
    let mut args = Args::from_bytes(raw);
    let addresses = args.next_string_array()?;
    Ok(addresses.first().cloned())
}

async fn wait_for_events(
    client: &RpcClient,
    operation_id: OperationId,
    final_only: bool,
) -> Result<Vec<ScOutputEvent>> {
    let filter = EventFilter {
        original_operation_id: Some(operation_id),
        is_final: if final_only { Some(true) } else { None },
        ..Default::default()
    };

    for _ in 0..60u8 {
        let events: Vec<ScOutputEvent> = client
            .call("get_filtered_sc_output_event", json!([filter.clone()]))
            .await?;
        if !events.is_empty() {
            return Ok(events);
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }

    Ok(Vec::new())
}

#[derive(Clone)]
struct RpcClient {
    url: String,
    client: Client,
}

impl RpcClient {
    fn new(url: &str) -> Self {
        Self {
            url: url.to_string(),
            client: Client::new(),
        }
    }

    async fn call<T: for<'de> Deserialize<'de>>(
        &self,
        method: &str,
        params: serde_json::Value,
    ) -> Result<T> {
        let req = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": method,
            "params": params,
        });

        let res: RpcResponse<T> = self
            .client
            .post(&self.url)
            .json(&req)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        if let Some(err) = res.error {
            return Err(anyhow!("rpc error: {}", err.message));
        }

        res.result.ok_or_else(|| anyhow!("missing rpc result"))
    }
}

#[derive(Deserialize)]
struct RpcResponse<T> {
    result: Option<T>,
    error: Option<RpcError>,
}

#[derive(Deserialize)]
struct RpcError {
    message: String,
}

#[derive(Deserialize)]
struct NodeStatus {
    chain_id: u64,
    minimal_fees: Amount,
    last_slot: Option<Slot>,
}

#[derive(Serialize)]
struct OperationInput {
    creator_public_key: PublicKey,
    signature: Signature,
    serialized_content: Vec<u8>,
}

#[derive(Deserialize)]
struct ScOutputEvent {
    data: String,
    context: ScEventContext,
}

#[derive(Deserialize)]
struct ScEventContext {
    is_error: bool,
}
