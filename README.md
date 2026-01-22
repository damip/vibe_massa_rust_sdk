# Massa Rust smart contracts (AS-compatible)

This workspace provides a Rust drop-in for the current AssemblyScript smart-contract runtime.
It is designed to be call-compatible with AssemblyScript contracts while giving Rust developers
high performance and a smooth DX.

Current crates:

- `massa-sc-sdk`: no-std SDK with AS-compatible ABI and memory layout
- `massa-export`: proc-macro to export Rust functions without `no_mangle` or pointer juggling
- `massa-types`: shared types (`Args`, `U256`) with serialization compatible with AS/JS
- `massa-cli`: deploy/call/events tooling in Rust (JSON-RPC)
- `massa-testkit`: test framework that runs contracts with `massa-sc-runtime`
- `examples/*`: ready-to-build contracts

Key constraints supported:
- AS ABI compatibility (imports, string encoding, buffer layout)
- no-std contracts
- stub, non-deallocating allocator
- exported functions take `&[u8]` and return `Vec<u8>`

## Welcome

If you are new here, start with:

- Build + deploy in `## Quick start`
- Contract authoring in `## Writing a contract`
- Runtime testing in `## Testing with massa-sc-runtime`
- Rustdoc entry point: `cargo doc --workspace --no-deps --open`

This repository contains:

- A no-std SDK that mirrors the AssemblyScript memory model and ABI
- A procedural macro that removes the need for `#[no_mangle]`/FFI boilerplate
- A shared `Args` encoder/decoder and `U256` type compatible with `massa-web3` and AS
- A lightweight Rust CLI for deploy/call/events (JSON-RPC)
- A runtime testkit that runs contracts against `massa-sc-runtime`

## Quick start

### 1) Build examples (MVP wasm)

```bash
rustup target add wasm32v1-none
cargo build -p hello-world --release --target wasm32v1-none
cargo build -p args-demo --release --target wasm32v1-none
```

WASM output is in `target/wasm32v1-none/release/`.
The AS runtime rejects reference-types; `wasm32v1-none` avoids them.

### 2) Build Args (optional helper)

```bash
cargo run -p massa-cli -- args \
  --arg string:Massa \
  --out ./constructor.args
```

### 3) Deploy on buildnet

```bash
cargo run -p massa-cli -- deploy \
  --rpc https://buildnet.massa.net/api/v2 \
  --private-key <YOUR_PRIVATE_KEY> \
  --bytecode target/wasm32v1-none/release/hello_world.wasm \
  --args-file ./constructor.args \
  --coins 1 \
  --wait-final
```

Note: `massa-cli deploy` strips custom WASM sections by default (`--strip`).

### 4) Call a function

```bash
cargo run -p massa-cli -- args --arg string:"hello" --out ./call.args
cargo run -p massa-cli -- call \
  --rpc https://buildnet.massa.net/api/v2 \
  --private-key <YOUR_PRIVATE_KEY> \
  --target <CONTRACT_ADDRESS> \
  --function set_message \
  --args-file ./call.args \
  --coins 0
```

### 5) Read events

```bash
cargo run -p massa-cli -- events \
  --rpc https://buildnet.massa.net/api/v2 \
  --operation-id <OPERATION_ID> \
  --final-only
```

## Deploying on Mainnet

Once you've tested your smart contract on buildnet, deploying to mainnet follows the same process with a different RPC endpoint.

### Mainnet RPC Endpoint

The Massa mainnet JSON-RPC endpoint is: `https://mainnet.massa.net/api/v2`

### 1) Build your contract

```bash
cargo build -p hello-world --release --target wasm32v1-none
```

### 2) Create constructor args (if needed)

```bash
cargo run -p massa-cli -- args \
  --arg string:"Hello from Rust SDK" \
  --out ./constructor.args
```

### 3) Deploy on mainnet

```bash
cargo run -p massa-cli -- deploy \
  --rpc https://mainnet.massa.net/api/v2 \
  --private-key <YOUR_MAINNET_PRIVATE_KEY> \
  --bytecode target/wasm32v1-none/release/hello_world.wasm \
  --args-file ./constructor.args \
  --coins 1 \
  --wait-final
```

**Important notes for mainnet deployment:**
- Ensure your mainnet wallet has sufficient MAS tokens for deployment costs (gas + storage)
- Storage cost is approximately 0.0001 MAS per byte
- The `--coins` parameter specifies MAS tokens to send to the contract constructor
- Use `--wait-final` to wait for the operation to be finalized

### 4) Call a function on mainnet

```bash
cargo run -p massa-cli -- args --arg string:"New message" --out ./call.args
cargo run -p massa-cli -- call \
  --rpc https://mainnet.massa.net/api/v2 \
  --private-key <YOUR_MAINNET_PRIVATE_KEY> \
  --target <CONTRACT_ADDRESS> \
  --function set_message \
  --args-file ./call.args \
  --coins 0 \
  --wait-final
```

### 5) Read events from mainnet

```bash
cargo run -p massa-cli -- events \
  --rpc https://mainnet.massa.net/api/v2 \
  --operation-id <OPERATION_ID> \
  --final-only
```

### Comparing Buildnet vs Mainnet

| Feature | Buildnet | Mainnet |
|---------|----------|---------|
| RPC Endpoint | `https://buildnet.massa.net/api/v2` | `https://mainnet.massa.net/api/v2` |
| Purpose | Testing & development | Production |
| Tokens | Free testnet MAS | Real MAS |
| State persistence | May be reset | Permanent |

### Getting MAS Tokens

- **Buildnet**: Use the [Massa faucet](https://discord.gg/massa) on Discord
- **Mainnet**: Purchase MAS on exchanges or receive from other users

## Writing a contract

Use `massa_export` and `massa-sc-sdk`:

```rust
#![no_std]
extern crate alloc;

use massa_export::massa_export;
use massa_sc_sdk::{abi, Args, U256};

#[massa_export]
pub fn process(binary_args: &[u8]) -> alloc::vec::Vec<u8> {
    let mut args = Args::from_bytes(binary_args.to_vec());
    let a = args.next_u64().unwrap();
    let b = args.next_u64().unwrap();

    let sum = a + b;
    abi::generate_event(&format!("sum={}", sum));

    let mut out = Args::new();
    out.add_u64(sum);
    out.into_bytes()
}

// U256 example
#[massa_export]
pub fn add_u256(binary_args: &[u8]) -> alloc::vec::Vec<u8> {
    let mut args = Args::from_bytes(binary_args.to_vec());
    let a = args.next_u256().unwrap();
    let b = args.next_u256().unwrap();

    let sum = a + b;
    
    let mut out = Args::new();
    out.add_u256(sum);
    out.into_bytes()
}
```

### Init a new contract

```bash
cargo new --lib my-contract
```

`Cargo.toml`:

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
massa-sc-sdk = { path = "../crates/massa-sc-sdk", default-features = false, features = ["panic-abort"] }
massa-export = { path = "../crates/massa-export" }
```

Build:

```bash
cargo build -p my-contract --release --target wasm32v1-none
```

### Notes on encoding

- ABI strings are UTF-16 (AssemblyScript). The SDK handles conversions for host calls.
- `Args` strings are UTF-8, matching AS/JS serialization.

### Error handling and panics

When your smart contract panics, the error message bubbles up to the Massa runtime just like AssemblyScript contracts. The panic message, file, line, and column are all captured and returned as an error event.

```rust
#[massa_export]
pub fn my_function(binary_args: &[u8]) -> alloc::vec::Vec<u8> {
    let mut args = Args::from_bytes(binary_args.to_vec());
    // This will produce a clear error message if deserialization fails
    let value = args.must_next("value", |a| a.next_u64());
    
    // Or use expect/unwrap for custom messages
    let name = args.next_string().expect("Missing name argument");
    
    // Panic with a custom message
    if value == 0 {
        panic!("Value cannot be zero");
    }
    
    Args::new().into_bytes()
}
```

When a panic occurs, the error message appears in the operation's events with `is_error: true`.

## U256 Type

The `U256` type provides a 256-bit unsigned integer compatible with Massa's AssemblyScript `u256`:

```rust
use massa_types::U256;

// Construction
let a = U256::from(1000u64);
let b = U256::from_dec_str("123456789012345678901234567890").unwrap();
let c = U256::from_hex_str("0xDEADBEEF").unwrap();
let d = U256::from_le_bytes([0u8; 32]);

// Arithmetic (like native integers)
let sum = a + b;
let diff = b - a;
let product = a * b;
let quotient = b / a;
let remainder = b % a;

// Checked arithmetic
let result = U256::MAX.checked_add(U256::ONE); // None
let safe_sum = a.checked_add(b).unwrap();

// Saturating arithmetic
let clamped = U256::MAX.saturating_add(U256::ONE); // U256::MAX

// Bitwise operations
let and = a & b;
let or = a | b;
let xor = a ^ b;
let shifted = a << 64;

// Serialization (little-endian, compatible with AS)
let bytes = a.to_le_bytes();
let recovered = U256::from_le_bytes(bytes);
```

## Testing with `massa-sc-runtime`

`massa-testkit` executes WASM directly via the runtime:

```rust
use massa_testkit::TestRuntime;
use massa_types::Args;

let wasm = std::fs::read("target/wasm32v1-none/release/args_demo.wasm")?;
let mut args = Args::new();
args.add_u64(1).add_u64(2).add_string("demo").add_bytes(b"abc");

let runtime = TestRuntime::new();
let response = runtime.execute(&wasm, "process", &args.into_bytes())?;
```

## Project layout

Crates and examples:

- `crates/massa-sc-sdk`: AS-compatible SDK + allocator
- `crates/massa-export`: `#[massa_export]` macro
- `crates/massa-types`: shared types and serialization (`Args`, `U256`)
- `crates/massa-cli`: deploy/call/events in Rust (JSON-RPC)
- `crates/massa-testkit`: runtime test framework
- `examples/hello-world`: minimal storage + event flow
- `examples/args-demo`: multi-args + ABI hashing + event example

Rustdoc entry points:

- `massa_sc_sdk` module docs: ABI, storage, context, memory
- `massa_types` for serialization details and U256
- `massa_export` for macro usage
- `massa_cli` for deploy/call/events usage
- `massa_testkit` for runtime testing

## Compatibility

- Works with the current AS runtime in `massa-sc-runtime`
- No extra 0x00 prefix added to WASM (WASM magic already starts with 0x00)

## Generate docs

```bash
cargo doc --workspace --no-deps --open
```


## Original prompt

This whole thing was coded fully by GPT-5.2 Codex on a single prompt:

```
Right now Massa smart contracts are written in AssemblyScript. We would like to provide a drop-in replacement allowing people to write them in Rust withoutu changing anything in the node.
Massa documentation: https://docs.massa.net/ 

Clone the following repos:
https://github.com/massalabs/massa-as-sdk           this is the AssemblyScript SDK used to build massa WASM smart contracts and that we will mimic in rust
https://github.com/massalabs/massa-sc-runtime       this is the massa node machinery that executes the compiled WASM smart contracts 
https://github.com/massalabs/as-ffi-bindings.git    this is the memory model used by the massa node when interacting with the WASM smart contracts (assemblyscript memory mdoel)
https://github.com/massalabs/massa-sc-examples      those are example smart contracts in Massa, we want to replicate the developer experience
https://github.com/massalabs/as                     those are assemblyscript helpers and libs that we want to replicate
https://github.com/massalabs/massa-web3             contains common tools and libs (also for front-end), as well as the smart contract deployment system
https://github.com/massalabs/massa                  the massa node repo


Prefer rust 2024.

Check how everything is implemented and works together.
Don't bother with the WASMV1 stuff (including ABIs), only focus on AS stuff.
Don't prefix with 0x00, the 0x00 is already the one the wasm magic starts with (I know it's not super clean but that's how it was set historically).

Once you are familiar, create a no-std, stub (non-deallocating) allocator rust version of the SDK, tools, libs so that people can easily write smart contracts in rust instead of AS but that it works out of the box on the current sc runtime (AS version).

I want to be able to write smart contracts in rust for massa, with the smoothest possible developer experience and max performance, then call a command to easily deploy the smart contract (like it is done with npm run deploy).


For the developer experience, all user exported functions need to take an array of bytes and return an array of bytes (see sc runtime).
I don't want the SC developer to need to write any weird no_mangle, extern c, or manipulate pointers. Wrap it all nicely in a `massa_export` proc_macro that allows the user to just export functions that take an array of &[u8] and return a Vec<u8>. 

he user will have the choice to use an equivelent of Args to deserialize and serialize arrays of bytes.

SCs written in rust must be call-compatible with SCs written in AS. 

Warning: be careful with utf8 / utf16.

Basically I want a dev experience similar to the current massa AS one but in rust.

Make sure I can also easily deploy to blockchain with this rust system like I did with npm run deploy usign massa-web3, but this time the deployment system is fully in rust and very convenient and documented for devs.

Test the example smart contracts execution directly by running the massa-sc-runtime on it and check the results to make sure everything works (ABI calls, user exported function calls with arguments and return values, Args...).

Performance, developer experience simplicity, wasm size minimization, and code complexity minimization are paramount.

Write a couple of examples and a documentaiton on how to init them, dev them, test them, deploy them on buildnet.
the examples must involve getting multiple arguments through Args, processing them, calling an ABI and returning a set of values with Args as well 

Create a separate test framework that allows executing and testing the smart contracts using massa-sc-runtime under realistic conditions, and try to deploy and call some functions of the examples.
Don't depend on cloned repos through relative paths, depend on the git repos directly.


Here is a buildnet address with funds (only for temporary testing):
private key: S1kgnH7urzKbS21t1QaJpA9jySEqGeVfXE5kym1syHUmYVcSUTd
address: AU1VCcJHYjR2cnQ3yembLo7dESX9x14esJxL1qzPJg2Shm7FV3MG

To make sure everything works end to end, try to deploy one of the example SCs on buildnet, call one of its functions with arguments, and get the computed result from the event system (make sure the SC emits an event depending on the inputs).

Make sure you don't duplicate stuff uselessly, all the serialization /  deserialization, args, tools, wrappers etc... that are used by both the deployer, the test framework, and the smart contracts themselves or any other pieces should be made as shared crates

When you are done:  
* review and cleanup / factor / compartmentalzie / improve the code
* ensure clippy passes, no warnings
* delete the unused cloned repos
* create the gitignore
* cleanup the code

When you plan, keep this full prompt as-is as an intro to the plan. That way we never lose information on context summarization.


```
