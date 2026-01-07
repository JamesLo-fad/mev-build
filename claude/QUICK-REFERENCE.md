# Quick Reference - Key Code Patterns

## Common Patterns You'll Need

### 1. Environment Loading
```rust
// src/common/constants.rs
use std::env;

pub fn get_env(key: &str) -> String {
    env::var(key).unwrap_or_else(|_| String::from(""))
}

pub struct Env {
    pub https_url: String,
    pub wss_url: String,
    pub bot_address: String,
    pub private_key: String,
    pub debug: bool,
}

impl Env {
    pub fn new() -> Self {
        Self {
            https_url: get_env("HTTPS_URL"),
            wss_url: get_env("WSS_URL"),
            bot_address: get_env("BOT_ADDRESS"),
            private_key: get_env("PRIVATE_KEY"),
            debug: get_env("DEBUG").parse().unwrap_or(true),
        }
    }
}
```

### 2. Mempool Streaming
```rust
// src/common/streams.rs
use ethers::providers::{Provider, Ws, Middleware};
use tokio_stream::StreamExt;

pub async fn stream_pending_transactions(
    provider: Arc<Provider<Ws>>,
    event_sender: Sender<Event>
) {
    let stream = provider.subscribe_pending_txs().await.unwrap();
    let mut stream = stream.transactions_unordered(256).fuse();

    while let Some(result) = stream.next().await {
        if let Ok(tx) = result {
            let _ = event_sender.send(Event::PendingTx(NewPendingTx {
                added_block: None,
                tx,
            }));
        }
    }
}
```

### 3. Transaction Tracing
```rust
// src/sandwich/simulation.rs
pub async fn debug_trace_call(
    provider: &Arc<Provider<Ws>>,
    new_block: &NewBlock,
    pending_tx: &NewPendingTx,
) -> Result<Option<CallFrame>> {
    let mut opts = GethDebugTracingCallOptions::default();
    let mut call_config = CallConfig::default();
    call_config.with_log = Some(true);

    opts.tracing_options.tracer = Some(GethDebugTracerType::BuiltInTracer(
        GethDebugBuiltInTracerType::CallTracer,
    ));
    opts.tracing_options.tracer_config = Some(GethDebugTracerConfig::BuiltInTracer(
        GethDebugBuiltInTracerConfig::CallTracer(call_config),
    ));

    let trace = provider
        .debug_trace_call(&pending_tx.tx, Some(new_block.block_number.into()), opts)
        .await?;

    // Extract CallFrame from trace
    match trace {
        GethTrace::Known(GethTraceFrame::CallTracer(frame)) => Ok(Some(frame)),
        _ => Ok(None),
    }
}
```

### 4. Log Extraction (Recursive)
```rust
pub fn extract_logs(call_frame: &CallFrame, logs: &mut Vec<CallLogFrame>) {
    // Add logs from this frame
    if let Some(ref logs_vec) = call_frame.logs {
        logs.extend(logs_vec.iter().cloned());
    }

    // Recursively process nested calls
    if let Some(ref calls_vec) = call_frame.calls {
        for call in calls_vec {
            extract_logs(call, logs);
        }
    }
}
```

### 5. Swap Event Parsing
```rust
// Uniswap V2 Swap event signature
pub static V2_SWAP_EVENT_ID: &str = "0xd78ad95f";

// Check if log is a Swap event
let selector = &format!("{:?}", topics[0])[0..10];
if selector == V2_SWAP_EVENT_ID {
    // Decode swap amounts
    let (in0, in1, out0, out1) = decode_swap_log(&log.data)?;

    // Determine direction
    let zero_for_one = (in0 > U256::zero()) && (out1 > U256::zero());
}
```

### 6. REVM Simulation Setup
```rust
// src/sandwich/appetizer.rs
use revm::{Database, EVM};
use foundry_evm_mini::evm::fork::SharedBackend;

pub async fn appetizer_simulation(
    provider: &Arc<Provider<Ws>>,
    new_block: &NewBlock,
    swap_info: &SwapInfo,
    bot_address: H160,
) -> Result<SimulationResult> {
    // Create fork database
    let fork_url = provider.url();
    let fork_block_number = new_block.block_number.as_u64();

    let fork_db = SharedBackend::spawn_backend(fork_url, Some(fork_block_number)).await;

    // Create EVM instance
    let mut evm = EVM::new();
    evm.database(fork_db);

    // Set bot's WETH balance
    let weth_balance_slot = 3; // WETH balance storage slot
    evm.db().insert_account_storage(
        weth_address,
        U256::from(weth_balance_slot),
        u256_to_ru256(U256::from(100_000_000_000_000_000u128)) // 0.1 WETH
    );

    // Simulate frontrun
    let frontrun_result = evm.transact(frontrun_tx)?;

    // Simulate victim
    let victim_result = evm.transact(victim_tx)?;

    // Simulate backrun
    let backrun_result = evm.transact(backrun_tx)?;

    // Calculate profit
    let profit = calculate_profit(&frontrun_result, &backrun_result);

    Ok(SimulationResult { profit, ... })
}
```

### 7. Optimal Amount Search (Quadratic)
```rust
// src/sandwich/optimization.rs
pub async fn optimize_amount_in(
    initial_amount: U256,
    min_amount: U256,
    max_amount: U256,
) -> Result<U256> {
    let mut low = min_amount;
    let mut high = max_amount;
    let mut best_amount = initial_amount;
    let mut best_revenue = I256::zero();

    while high - low > U256::from(1_000_000_000_000_000u128) { // 0.001 ETH tolerance
        let mid = (low + high) / 2;

        // Simulate with this amount
        let result = simulate_with_amount(mid).await?;

        if result.revenue > best_revenue {
            best_revenue = result.revenue;
            best_amount = mid;
        }

        // Adjust search bounds
        if result.victim_reverted {
            high = mid; // Too much, reduce
        } else {
            low = mid; // Can increase
        }
    }

    Ok(best_amount)
}
```

### 8. Bundle Building
```rust
// src/common/execution.rs
pub async fn build_bundle(
    bot_address: H160,
    private_key: &str,
    frontrun_calldata: Bytes,
    victim_tx: Transaction,
    backrun_calldata: Bytes,
    base_fee: U256,
    nonce: U64,
) -> Result<Vec<Bytes>> {
    let wallet = private_key.parse::<LocalWallet>()?;

    // Build frontrun transaction
    let frontrun_tx = Eip1559TransactionRequest::new()
        .from(wallet.address())
        .to(bot_address)
        .data(frontrun_calldata)
        .gas(250_000)
        .max_fee_per_gas(base_fee)
        .max_priority_fee_per_gas(0)
        .nonce(nonce)
        .chain_id(1);

    let frontrun_signed = wallet.sign_transaction(&frontrun_tx).await?;

    // Victim transaction (already signed)
    let victim_signed = victim_tx.rlp();

    // Build backrun transaction
    let backrun_tx = Eip1559TransactionRequest::new()
        .from(wallet.address())
        .to(bot_address)
        .data(backrun_calldata)
        .gas(250_000)
        .max_fee_per_gas(base_fee)
        .max_priority_fee_per_gas(calculate_bribe(revenue))
        .nonce(nonce + 1)
        .chain_id(1);

    let backrun_signed = wallet.sign_transaction(&backrun_tx).await?;

    Ok(vec![frontrun_signed, victim_signed, backrun_signed])
}
```

### 9. Builder Submission (Parallel)
```rust
pub async fn send_bundle_to_builders(
    bundle: Vec<Bytes>,
    target_block: U64,
) -> Result<HashMap<String, BundleResponse>> {
    let builders = vec![
        ("flashbots", "https://relay.flashbots.net"),
        ("gambit", "https://builder.gmbit.co/rpc"),
        ("rsync", "https://rsync-builder.xyz"),
        // ... more builders
    ];

    // Submit to all builders in parallel
    let handles: Vec<_> = builders.iter().map(|(name, url)| {
        let bundle_clone = bundle.clone();
        let target_block_clone = target_block;
        let name_str = name.to_string();
        let url_str = url.to_string();

        tokio::spawn(async move {
            let result = submit_bundle(&bundle_clone, target_block_clone, &url_str).await;
            (name_str, result)
        })
    }).collect();

    // Collect results
    let mut responses = HashMap::new();
    for handle in handles {
        let (name, result) = handle.await?;
        responses.insert(name, result?);
    }

    Ok(responses)
}
```

### 10. Calldata Encoding for Contract
```rust
// Build calldata for Sandooo contract
pub fn build_sandwich_calldata(
    block_number: U64,
    frontrun_swap: &SwapInstruction,
    backrun_swap: &SwapInstruction,
) -> Bytes {
    // Format: blockNumber (uint64) + swap instructions (105 bytes each)
    let calldata = eth_encode_packed::abi::encode_packed(&[
        // Block number
        Token::Uint(U256::from(block_number.as_u64())),

        // Frontrun swap
        Token::Uint(U256::from(frontrun_swap.zero_for_one as u8)),
        Token::Address(frontrun_swap.pair),
        Token::Address(frontrun_swap.token_in),
        Token::Uint(frontrun_swap.amount_in),
        Token::Uint(frontrun_swap.amount_out),

        // Backrun swap
        Token::Uint(U256::from(backrun_swap.zero_for_one as u8)),
        Token::Address(backrun_swap.pair),
        Token::Address(backrun_swap.token_in),
        Token::Uint(backrun_swap.amount_in),
        Token::Uint(backrun_swap.amount_out),
    ]);

    Bytes::from(calldata)
}
```

## Common Data Structures

```rust
// Pool information
#[derive(Debug, Clone)]
pub struct Pool {
    pub address: H160,
    pub token0: H160,
    pub token1: H160,
    pub reserve0: U256,
    pub reserve1: U256,
}

// Swap information extracted from logs
#[derive(Debug, Clone)]
pub struct SwapInfo {
    pub tx_hash: H256,
    pub target_pair: H160,
    pub main_currency: H160,    // WETH
    pub target_token: H160,     // The token being bought/sold
    pub version: u8,            // 2 for V2, 3 for V3
    pub token0_is_main: bool,
    pub direction: SwapDirection,
}

#[derive(Debug, Clone)]
pub enum SwapDirection {
    Buy,   // Buying target token with WETH
    Sell,  // Selling target token for WETH
}

// Simulation result
#[derive(Debug, Clone)]
pub struct SimulationResult {
    pub optimal_amount_in: U256,
    pub expected_profit: U256,
    pub frontrun_gas: U256,
    pub backrun_gas: U256,
    pub revenue: I256,  // Profit - gas costs
    pub bribe_amount: U256,
}
```

## Error Handling Pattern

```rust
use anyhow::{Result, Context};

pub async fn process_opportunity(tx: Transaction) -> Result<()> {
    // Use ? for early returns
    let trace = debug_trace_call(&provider, &block, &tx)
        .await
        .context("Failed to trace transaction")?;

    // Handle Option with ok_or
    let frame = trace.ok_or(anyhow!("No call frame returned"))?;

    // Pattern matching for complex errors
    match simulate_sandwich(&frame).await {
        Ok(result) if result.revenue > I256::zero() => {
            // Profitable, continue
            submit_bundle(result).await?;
        }
        Ok(_) => {
            // Not profitable, skip
        }
        Err(e) => {
            log::warn!("Simulation error: {}", e);
        }
    }

    Ok(())
}
```

## Logging Pattern

```rust
use log::{trace, debug, info, warn, error};

// Trace: Very detailed, every transaction
trace!("Processing tx: {:?}", tx.hash);

// Debug: Detailed info for debugging
debug!("Swap detected: pair={:?}, amount={}", pair, amount);

// Info: Important events
info!("✓ Opportunity found: revenue={:.4} ETH", revenue_eth);

// Warn: Recoverable errors
warn!("Simulation failed: {}", error);

// Error: Critical errors
error!("Failed to connect to node: {}", error);
```

## Quick Testing Commands

```bash
# Test individual module
cargo test common::pools --lib

# Test with output
cargo test -- --nocapture

# Test specific function
cargo test test_swap_extraction

# Run with logging
RUST_LOG=debug cargo test

# Build optimized
cargo build --release

# Check compilation without building
cargo check

# Format code
cargo fmt

# Lint code
cargo clippy
```

## Common Conversions

```rust
// Ethers to REVM
use foundry_evm_mini::evm::utils::{h160_to_b160, u256_to_ru256};

let revm_address = h160_to_b160(ethers_address);
let revm_uint = u256_to_ru256(ethers_uint);

// REVM to Ethers
use foundry_evm_mini::evm::utils::{b160_to_h160, ru256_to_u256};

let ethers_address = b160_to_h160(revm_address);
let ethers_uint = ru256_to_u256(revm_uint);

// String to Address
use std::str::FromStr;
let address = H160::from_str("0x...")?;

// Wei to ETH
use ethers::utils::format_units;
let eth_string = format_units(wei_amount, 18)?;
```

---

**This quick reference covers the most common patterns you'll use. Refer to the full implementation in solidquant/sandooo for complete code.**
