# MEV Sandwich Bot - Implementation Guide

## Prerequisites

### Required Software
```bash
# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup default stable

# Foundry (for smart contracts)
curl -L https://foundry.paradigm.xyz | bash
foundryup

# Full Ethereum Node (Recommended)
# Option 1: Geth
geth --syncmode snap --http --ws

# Option 2: Use service (Alchemy, Infura, etc.)
```

### Hardware Requirements
- **Minimum**: 4 cores, 16GB RAM, 1TB SSD
- **Recommended**: 8 cores, 32GB RAM, 2TB NVMe SSD
- **Network**: Low-latency connection (<10ms to builders)

## Project Setup

### Step 1: Initialize Project Structure

```bash
# Create project directory
cd /Users/jameslo-aa/mev-build

# Directory structure
mkdir -p src/common
mkdir -p src/sandwich
mkdir -p contracts/src
mkdir -p contracts/test
mkdir -p cache
mkdir -p claude
mkdir -p logs

# Create environment file
touch .env
```

### Step 2: Configure Environment

Create `.env` file:
```bash
# Node Configuration
HTTPS_URL=http://localhost:8545
WSS_URL=ws://localhost:8546

# Bot Configuration
BOT_ADDRESS=0x... # Your deployed contract address
PRIVATE_KEY=0x... # Your wallet private key
IDENTITY_KEY=0x... # Flashbots identity key

# Optional: Telegram Alerts
TELEGRAM_TOKEN=
TELEGRAM_CHAT_ID=
USE_ALERT=false

# Debug Mode (true = simulation only, false = real trading)
DEBUG=true

# Logging
RUST_BACKTRACE=1
RUST_LOG=info
```

### Step 3: Initialize Cargo Project

The `Cargo.toml` is already configured in your working directory.

## Implementation Steps

### Phase 1: Core Infrastructure (Day 1-2)

#### 1.1 Setup Constants and Environment
```bash
# File: src/common/constants.rs
# Already exists - review and understand
```

**Key Concepts**:
- Environment variable loading
- Network constants (WETH, builders)
- Configuration validation

#### 1.2 Setup Logging
```bash
# File: src/common/utils.rs
# Already exists - setup_logger() function
```

**Test**:
```bash
cargo run
# Should see colored logs without errors
```

#### 1.3 Setup Mempool Streaming
```bash
# File: src/common/streams.rs
# Already exists
```

**Key Functions**:
- `stream_new_blocks()`: Monitor new blocks
- `stream_pending_transactions()`: Monitor mempool

**Test**:
```rust
// In main.rs
#[tokio::main]
async fn main() {
    let ws = Ws::connect(env.wss_url).await.unwrap();
    let provider = Arc::new(Provider::new(ws));

    let (event_sender, mut event_receiver) = broadcast::channel(512);

    tokio::spawn(stream_new_blocks(provider.clone(), event_sender.clone()));

    while let Ok(event) = event_receiver.recv().await {
        println!("{:?}", event);
    }
}
```

### Phase 2: Pool & Token Management (Day 2-3)

#### 2.1 Load Uniswap V2 Pools
```bash
# File: src/common/pools.rs
# Implements load_all_pools()
```

**Process**:
1. Query PairCreated events from block 10000000
2. Parse pool addresses
3. Cache to `cache/pools.csv`

**Test**:
```rust
let (pools, _) = load_all_pools(env.wss_url.clone(), 10000000, 50000)
    .await
    .unwrap();
println!("Loaded {} pools", pools.len());
// Should see ~100k+ pools
```

#### 2.2 Load Token Metadata
```bash
# File: src/common/tokens.rs
# Implements load_all_tokens()
```

**Process**:
1. Extract unique tokens from pools
2. Batch query decimals, symbols
3. Filter invalid tokens

**Test**:
```rust
let tokens = load_all_tokens(&provider, block_number, &pools, 0)
    .await
    .unwrap();
println!("Loaded {} tokens", tokens.len());
```

### Phase 3: Transaction Identification (Day 3-4)

#### 3.1 Implement Trace Calling
```bash
# File: src/sandwich/simulation.rs
# Function: debug_trace_call()
```

**Key Concept**: Use Geth's debug_traceCall to understand what a pending transaction will do.

**Test**:
```rust
let frame = debug_trace_call(&provider, &new_block, &pending_tx).await?;
println!("Call frame: {:?}", frame);
```

#### 3.2 Extract Swap Information
```bash
# File: src/sandwich/simulation.rs
# Function: extract_swap_info()
```

**Process**:
1. Extract logs from call frame recursively
2. Filter logs with topic0 == 0xd78ad95f (Swap event)
3. Decode swap parameters
4. Determine buy/sell direction

**Test**:
```rust
let swap_info = extract_swap_info(&provider, &new_block, &pending_tx, &pools_map).await?;
println!("Found {} swaps", swap_info.len());
```

### Phase 4: Simulation Engine (Day 4-6)

#### 4.1 Setup REVM
```bash
# REVM is already included in Cargo.toml
# No additional setup needed
```

**Key Concept**: REVM allows us to simulate EVM execution locally without network calls.

#### 4.2 Implement Appetizer Simulation
```bash
# File: src/sandwich/appetizer.rs
# Function: appetizer_simulation()
```

**Process**:
1. Create REVM fork at current block
2. Set bot WETH balance to 0.1 WETH
3. Execute frontrun transaction
4. Execute victim transaction
5. Execute backrun transaction
6. Calculate profit

**Test**:
```rust
let result = appetizer_simulation(
    &provider,
    &new_block,
    &pending_tx,
    &swap_info,
    &bot_address,
).await?;

if result.revenue > I256::zero() {
    println!("Appetizer profitable: {:?}", result);
}
```

#### 4.3 Implement Optimization
```bash
# File: src/sandwich/optimization.rs
# Function: optimize_amount_in()
```

**Algorithm**: Quadratic search
```rust
let mut low = U256::from(10_000_000_000_000_000u128); // 0.01 ETH
let mut high = U256::from(10_000_000_000_000_000_000u128); // 10 ETH

while high - low > tolerance {
    let mid = (low + high) / 2;
    let result = simulate_with_amount(mid).await?;

    if result.revenue > best_revenue {
        best_amount = mid;
        best_revenue = result.revenue;
    }

    // Adjust bounds based on result
    if result.victim_reverted {
        high = mid;
    } else {
        low = mid;
    }
}
```

#### 4.4 Implement Main Dish Simulation
```bash
# File: src/sandwich/main_dish.rs
# Function: main_dish_simulation()
```

**Process**:
1. Use optimized amount from previous step
2. Accurate gas accounting
3. Calculate precise revenue
4. Determine bribe amount

### Phase 5: Smart Contract (Day 6-7)

#### 5.1 Review Contract
```bash
# File: contracts/src/Sandooo.sol
# Already implemented
```

**Key Features**:
- Owner-only execution
- Block number check
- Multiple swap support
- Yul-optimized gas usage

#### 5.2 Test Contract
```bash
cd contracts

# Run tests
forge test --fork-url http://localhost:8545 -vv

# Should see all tests passing
```

#### 5.3 Deploy Contract
```bash
# Update .env with your private key

forge create \
  --rpc-url http://localhost:8545 \
  --private-key $PRIVATE_KEY \
  src/Sandooo.sol:Sandooo

# Save deployed address to .env BOT_ADDRESS
```

### Phase 6: Bundle Execution (Day 7-8)

#### 6.1 Implement Transaction Signing
```bash
# File: src/common/execution.rs
# Function: sign_eip1559_transaction()
```

**EIP-1559 Transaction**:
```rust
let tx = Eip1559TransactionRequest::new()
    .to(contract_address)
    .data(calldata)
    .gas(gas_limit)
    .max_fee_per_gas(max_fee)
    .max_priority_fee_per_gas(priority_fee)
    .nonce(nonce)
    .chain_id(1);

let signature = wallet.sign_transaction(&tx).await?;
let signed_tx = tx.rlp_signed(&signature);
```

#### 6.2 Implement Builder Submission
```bash
# File: src/common/execution.rs
# Function: send_bundle_to_builders()
```

**Builders List**:
- Flashbots
- Gambit Labs
- Rsync
- Beaverbuild
- Titan Builder
- Builder0x69
- Penguin Build

**Parallel Submission**:
```rust
let handles: Vec<_> = builders.iter().map(|builder| {
    tokio::spawn(async move {
        builder.send_bundle(bundle.clone()).await
    })
}).collect();

let results = futures::future::join_all(handles).await;
```

### Phase 7: Strategy Engine (Day 8-9)

#### 7.1 Implement Main Loop
```bash
# File: src/sandwich/strategy.rs
# Function: run_sandwich_strategy()
```

**Event Loop**:
```rust
loop {
    match event_receiver.recv().await {
        Ok(Event::Block(block)) => {
            current_block = block;
            log::info!("New block: {}", block.block_number);
        }
        Ok(Event::PendingTx(pending_tx)) => {
            // 1. Extract swap info
            let swaps = extract_swap_info(...).await?;
            if swaps.is_empty() { continue; }

            // 2. Appetizer check
            let appetizer = appetizer_simulation(...).await?;
            if appetizer.revenue <= I256::zero() { continue; }

            // 3. Optimize
            let optimal_amount = optimize_amount_in(...).await?;

            // 4. Main dish
            let final_result = main_dish_simulation(...).await?;
            if final_result.revenue <= I256::zero() { continue; }

            // 5. Submit bundle
            if !env.debug {
                send_bundle_to_builders(...).await?;
            }
        }
        Err(_) => break,
    }
}
```

#### 7.2 Add Profitability Checks
```rust
// Revenue must cover gas costs
let gas_cost = (frontrun_gas + backrun_gas) * next_base_fee;
let revenue = profit - gas_cost;

if revenue <= I256::zero() {
    log::debug!("Not profitable after gas");
    continue;
}

// Calculate bribe (99% of revenue)
let bribe = revenue * 99 / 100;
```

### Phase 8: Testing & Debugging (Day 9-10)

#### 8.1 Test in Debug Mode
```bash
# Set DEBUG=true in .env
DEBUG=true

# Run bot
cargo run

# Should see:
# - Pending transactions being processed
# - Swap info extraction
# - Simulation results
# - "Would submit bundle" messages
```

#### 8.2 Analyze Competition
```bash
# Use Gambit Labs to see competition
https://www.gmbit.co/auction?tx=<victim_tx_hash>

# Use Eigenphi to see winning strategy
https://eigenphi.io/mev/ethereum/tx/<victim_tx_hash>
```

#### 8.3 Common Issues & Solutions

**Issue 1**: No pools loaded
```bash
# Solution: Check cache/pools.csv exists
# If not, increase block range in load_all_pools()
```

**Issue 2**: Trace calls failing
```bash
# Solution: Ensure using Geth (not all clients support debug_traceCall)
# Check node sync status
```

**Issue 3**: Simulations reverting
```bash
# Solution: Log the revert reason
# Common causes:
#   - Insufficient balance
#   - Wrong pool address
#   - Token has transfer restrictions
```

**Issue 4**: Bundles not landing
```bash
# Solution: This is normal - competition is fierce
# Check:
#   - Are you competitive on gas? (compare with Gambit Labs)
#   - Is your bribe sufficient?
#   - Are you submitting fast enough?
```

## Production Checklist

Before running with real funds:

- [ ] Contract thoroughly tested on testnet
- [ ] Emergency stop mechanism implemented
- [ ] Circuit breakers for max loss per block
- [ ] Poison token checker added
- [ ] Comprehensive logging setup
- [ ] Monitoring & alerts configured
- [ ] Backup node provider configured
- [ ] Private key securely stored
- [ ] Small initial capital (<0.5 ETH)
- [ ] Debug mode disabled (DEBUG=false)

## Optimization Roadmap

### Short-term (Week 1-2)
- [ ] Add Uniswap V3 support
- [ ] Implement multi-victim bundling
- [ ] Add stablecoin sandwich detection
- [ ] Optimize gas usage in contract

### Medium-term (Week 3-4)
- [ ] Integrate arbitrage opportunities
- [ ] Add JIT liquidity provision
- [ ] Support non-WETH pairs
- [ ] Implement poison token filter

### Long-term (Month 2+)
- [ ] Multi-DEX routing
- [ ] Cross-chain opportunities
- [ ] ML-based opportunity scoring
- [ ] Advanced bundle building strategies

## Performance Targets

### Current Baseline
- Detection to submission: 500ms
- Appetizer simulation: 50ms
- Optimization: 200ms
- Main dish simulation: 100ms
- Bundle submission: 150ms

### Target Performance
- Detection to submission: <300ms
- Appetizer simulation: <30ms
- Optimization: <100ms
- Main dish simulation: <50ms
- Bundle submission: <100ms

## Monitoring & Metrics

### Key Metrics to Track
```rust
struct Metrics {
    // Detection
    pending_txs_seen: u64,
    swaps_extracted: u64,

    // Simulation
    appetizer_passed: u64,
    appetizer_failed: u64,
    optimization_runs: u64,

    // Execution
    bundles_submitted: u64,
    bundles_landed: u64,
    total_profit: U256,
    total_gas_cost: U256,

    // Timing
    avg_latency_ms: f64,
    max_latency_ms: f64,
}
```

### Logging Strategy
```rust
// Levels:
// ERROR: Fatal issues that require restart
// WARN: Recoverable issues
// INFO: Important events (new block, bundle submitted)
// DEBUG: Detailed execution info
// TRACE: Every pending tx

// Example:
log::info!(
    target: "sandwich",
    "Bundle submitted: tx={}, profit={:.4} ETH, gas={:.4} ETH, revenue={:.4} ETH",
    victim_tx,
    profit_eth,
    gas_cost_eth,
    revenue_eth
);
```

## Troubleshooting Guide

### Problem: High CPU usage
**Cause**: Too many simulations
**Solution**: Tighten filters before simulation (min value, slippage)

### Problem: High memory usage
**Cause**: Pool cache too large
**Solution**: Filter pools by minimum liquidity

### Problem: Bundles never land
**Cause**: Not competitive
**Solution**:
1. Optimize contract gas usage
2. Reduce profit margin (higher bribe)
3. Add arbitrage integration

### Problem: Frequent simulation reverts
**Cause**: Invalid pool states or token issues
**Solution**: Add pool validation and token checks

## Resources

### Code References
- Main repository: `solidquant/sandooo`
- Subway reference: `libevm/subway`
- Foundry docs: https://book.getfoundry.sh/
- REVM docs: https://github.com/bluealloy/revm

### MEV Resources
- Flashbots docs: https://docs.flashbots.net/
- MEV.wtf: https://www.mev.wtf/
- Eigenphi: https://eigenphi.io/
- Gambit Labs: https://www.gmbit.co/

### Learning
- Yul tutorial: https://docs.soliditylang.org/en/latest/yul.html
- EIP-1559: https://eips.ethereum.org/EIPS/eip-1559
- Uniswap V2: https://docs.uniswap.org/contracts/v2/overview

---

**Ready to start?** Begin with Phase 1 and work through each step systematically. Test thoroughly at each stage before moving forward.

Good luck! 🚀
