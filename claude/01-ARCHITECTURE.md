# MEV Sandwich Bot - Detailed Architecture

## System Architecture Diagram

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                            MAIN PROCESS (main.rs)                            │
│                                                                               │
│  ┌──────────────┐  ┌──────────────────┐  ┌────────────────────┐            │
│  │   Env Setup  │→ │  Provider Setup  │→ │  Channel Creation  │            │
│  └──────────────┘  └──────────────────┘  └────────────────────┘            │
│                                                                               │
│  ┌───────────────────────────────────────────────────────────────────────┐  │
│  │                         TOKIO JOINSET                                  │  │
│  │                                                                         │  │
│  │  ┌─────────────────┐  ┌──────────────────┐  ┌───────────────────┐   │  │
│  │  │  Block Stream   │  │  Pending Tx      │  │  Sandwich         │   │  │
│  │  │  Task           │  │  Stream Task     │  │  Strategy Task    │   │  │
│  │  └─────────────────┘  └──────────────────┘  └───────────────────┘   │  │
│  └───────────────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────────────┘

                    ↓ Events Flow ↓

┌─────────────────────────────────────────────────────────────────────────────┐
│                       BROADCAST CHANNEL (Event Bus)                          │
│                                                                               │
│  Event::Block(NewBlock)          Event::PendingTx(NewPendingTx)             │
└─────────────────────────────────────────────────────────────────────────────┘

                    ↓ Consumed By ↓

┌─────────────────────────────────────────────────────────────────────────────┐
│                      SANDWICH STRATEGY ENGINE                                │
│                                                                               │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │ 1. IDENTIFICATION PHASE                                               │  │
│  │    ┌─────────────┐  ┌──────────────┐  ┌────────────────┐           │  │
│  │    │ Trace Call  │→ │ Extract Logs │→ │ Filter Swaps   │           │  │
│  │    └─────────────┘  └──────────────┘  └────────────────┘           │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
│                                                                               │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │ 2. SIMULATION PHASE                                                   │  │
│  │    ┌──────────────┐  ┌──────────────┐  ┌──────────────┐            │  │
│  │    │ Appetizer    │→ │ Optimization │→ │ Main Dish    │            │  │
│  │    │ (0.1 WETH)   │  │ (Search)     │  │ (Final Sim)  │            │  │
│  │    └──────────────┘  └──────────────┘  └──────────────┘            │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
│                                                                               │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │ 3. EXECUTION PHASE                                                    │  │
│  │    ┌──────────────┐  ┌──────────────┐  ┌──────────────┐            │  │
│  │    │ Build Bundle │→ │ Sign Txs     │→ │ Send to      │            │  │
│  │    │              │  │              │  │ Builders     │            │  │
│  │    └──────────────┘  └──────────────┘  └──────────────┘            │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Module Breakdown

### 1. Core Modules (`src/common/`)

#### `constants.rs`
**Purpose**: Central configuration and environment management

```rust
Key Components:
- Env struct: Loads all environment variables
- Network constants: WETH address, builder addresses
- Token configurations: Balance slots, decimals
```

**Responsibilities**:
- Load `.env` file on startup
- Validate required environment variables
- Provide global constants

#### `streams.rs`
**Purpose**: WebSocket stream management for real-time data

```rust
Key Components:
- stream_new_blocks(): Monitors new blocks
- stream_pending_transactions(): Monitors mempool
- Event enum: Block | PendingTx
```

**Data Flow**:
```
Ethereum Node (WSS)
    ↓
Provider::subscribe_blocks()
Provider::subscribe_pending_txs()
    ↓
Filter & Transform
    ↓
Broadcast Channel
```

#### `utils.rs`
**Purpose**: Shared utility functions

```rust
Key Functions:
- setup_logger(): Colored console logging
- calculate_next_block_base_fee(): EIP-1559 fee calculation
- access_list_to_ethers(): Convert REVM to ethers format
- get_token_balance(): Query ERC20 balances
```

#### `pools.rs`
**Purpose**: Uniswap V2 pool management

```rust
Key Components:
- Pool struct: Stores pair data (address, token0, token1)
- load_all_pools(): Fetches historical pools from logs
- update_pools_cache(): Saves/loads from CSV
```

**Process**:
1. Query PairCreated events from Uniswap V2 Factory
2. Parse pool addresses and token pairs
3. Cache to CSV for fast restarts
4. Filter out duplicate/invalid pools

#### `tokens.rs`
**Purpose**: ERC20 token metadata management

```rust
Key Components:
- Token struct: name, symbol, decimals, totalSupply
- load_all_tokens(): Batch fetch token data
- is_valid_token(): Filter honeypots/scams
```

**Process**:
1. Extract unique tokens from pools
2. Batch query token metadata
3. Filter out invalid tokens
4. Cache for fast lookups

#### `bytecode.rs`
**Purpose**: Precompile contract bytecode for REVM

```rust
Purpose:
- Load compiled contract bytecode
- Prepare for REVM simulation
- Handle different contract versions
```

#### `execution.rs`
**Purpose**: Bundle creation and submission

```rust
Key Functions:
- sign_eip1559_transaction(): Sign typed transactions
- send_bundle_to_builders(): Submit to multiple builders
- simulate_bundle(): Pre-flight check
```

**Builder Integration**:
```
Bundle Creation
    ↓
Sign Transactions
    ↓
Parallel Submission to:
- Flashbots
- Gambit Labs
- Rsync
- Beaverbuild
- Titan Builder
- Builder0x69
- Penguin Build
    ↓
Collect Bundle Hashes
```

### 2. Sandwich Modules (`src/sandwich/`)

#### `strategy.rs`
**Purpose**: Main event loop and coordination

```rust
Flow:
1. Load pools and tokens on startup
2. Subscribe to event channel
3. For each Event::PendingTx:
   - Extract swap info
   - Run appetizer simulation
   - Optimize amount in
   - Run main dish simulation
   - Calculate revenue
   - Submit bundle if profitable
```

**Decision Tree**:
```
Pending Tx Received
    ↓
Is Uniswap V2 Swap? ─NO→ Discard
    ↓ YES
Is WETH Pair? ─NO→ Discard
    ↓ YES
Appetizer Profitable? ─NO→ Discard
    ↓ YES
Optimize Amount In
    ↓
Revenue > Gas Cost? ─NO→ Discard
    ↓ YES
Submit Bundle
```

#### `simulation.rs`
**Purpose**: Transaction tracing and swap extraction

```rust
Key Functions:
- debug_trace_call(): Trace pending tx
- extract_logs(): Flatten call frame logs
- extract_swap_info(): Parse Swap events
```

**Log Extraction Logic**:
```
Call Frame
    ↓
Recursive Log Extraction
    ↓
Filter by Topic0 == 0xd78ad95f (Swap event)
    ↓
Decode amount0In, amount1In, amount0Out, amount1Out
    ↓
Determine Buy/Sell direction
    ↓
Return SwapInfo[]
```

#### `appetizer.rs`
**Purpose**: Quick profitability check

```rust
Process:
1. Create REVM instance with fork
2. Set bot's WETH balance to 0.1 WETH
3. Simulate: Frontrun (0.1 WETH) → Victim → Backrun
4. Check if revenue > 0
```

**Why?**
- Fast filter before expensive optimization
- Eliminates 90%+ of non-profitable opportunities
- Fixed amount = predictable gas cost

#### `optimization.rs`
**Purpose**: Find optimal WETH input amount

```rust
Algorithm: Quadratic Search
1. Start with bounds [0.01 WETH, 10 WETH]
2. Test midpoint amount
3. Simulate bundle with this amount
4. Move bounds based on profitability
5. Repeat until convergence
```

**Why Optimization Matters**:
```
Too Small Input → Low Profit
Optimal Input → Maximum Profit
Too Large Input → Victim Reverts (slippage)
```

#### `main_dish.rs`
**Purpose**: Final accurate simulation

```rust
Process:
1. Use optimized amount from previous step
2. Create full bundle with real transactions
3. Simulate with exact gas accounting
4. Calculate precise revenue
5. Return full simulation result
```

**Revenue Calculation**:
```rust
Contract WETH Balance After - Before = Profit
User ETH Balance After - Before = -Gas Cost
Revenue = Profit - Gas Cost

If Revenue > 0:
    Bribe = Revenue * 0.99  // Give 99% to builder
    Submit Bundle
```

### 3. Smart Contract (`contracts/src/Sandooo.sol`)

#### Architecture
```
┌────────────────────────────────────────┐
│           Sandooo Contract              │
│                                         │
│  ┌───────────────────────────────────┐ │
│  │  Owner Check                      │ │
│  │  (only deployer can call)         │ │
│  └───────────────────────────────────┘ │
│                                         │
│  ┌───────────────────────────────────┐ │
│  │  Block Number Check               │ │
│  │  (prevent uncle block attacks)    │ │
│  └───────────────────────────────────┘ │
│                                         │
│  ┌───────────────────────────────────┐ │
│  │  Swap Loop                        │ │
│  │  - Transfer tokens to pair        │ │
│  │  - Call pair.swap()               │ │
│  │  - Repeat for multiple swaps      │ │
│  └───────────────────────────────────┘ │
│                                         │
│  ┌───────────────────────────────────┐ │
│  │  recoverToken()                   │ │
│  │  (withdraw profits)               │ │
│  └───────────────────────────────────┘ │
└────────────────────────────────────────┘
```

#### Calldata Format
```
Bytes 0-7:   Block Number (uint64)
Bytes 8+:    Swap Instructions (105 bytes each)

Each Swap Instruction:
  Byte 0:       zeroForOne (uint8)
  Bytes 1-20:   pair address
  Bytes 21-40:  tokenIn address
  Bytes 41-72:  amountIn (uint256)
  Bytes 73-104: amountOut (uint256)
```

#### Gas Optimizations
1. **Yul Assembly**: Direct memory/storage manipulation
2. **No ABI Encoding**: Custom calldata packing
3. **Inline Transfers**: No external call overhead
4. **Minimal Storage**: Only owner is stored
5. **No Checks**: Trust caller (bot) to provide valid data

## Data Structures

### Core Types

```rust
// Environment Configuration
pub struct Env {
    pub https_url: String,
    pub wss_url: String,
    pub bot_address: String,
    pub private_key: String,
    pub identity_key: String,
    pub telegram_token: String,
    pub telegram_chat_id: String,
    pub use_alert: bool,
    pub debug: bool,
}

// Block Information
pub struct NewBlock {
    pub block_number: U64,
    pub base_fee: U256,
    pub next_base_fee: U256,
}

// Pending Transaction
pub struct NewPendingTx {
    pub added_block: Option<U64>,
    pub tx: Transaction,
}

// Pool Data
pub struct Pool {
    pub address: H160,
    pub token0: H160,
    pub token1: H160,
    pub reserve0: U256,
    pub reserve1: U256,
}

// Token Metadata
pub struct Token {
    pub address: H160,
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub total_supply: U256,
}

// Swap Information
pub struct SwapInfo {
    pub tx_hash: H256,
    pub target_pair: H160,
    pub main_currency: H160,
    pub target_token: H160,
    pub version: u8,
    pub token0_is_main: bool,
    pub direction: SwapDirection,
}

// Simulation Result
pub struct SimulationResult {
    pub optimal_amount_in: U256,
    pub expected_profit: U256,
    pub frontrun_gas: U256,
    pub backrun_gas: U256,
    pub revenue: I256,
    pub bribe_amount: U256,
}
```

### State Management

```
Global State (Arc<Mutex<>>):
├── pools_map: HashMap<H160, Pool>
├── tokens_map: HashMap<H160, Token>
├── current_block: NewBlock
└── nonce_manager: NonceManager

Per-Opportunity State:
├── pending_tx: NewPendingTx
├── swap_info: Vec<SwapInfo>
├── simulation_result: SimulationResult
└── bundle: SignedBundle
```

## Concurrency Model

### Task Distribution
```
Main Thread
  ├─ Tokio Runtime
  │   ├─ Task 1: Block Stream (independent)
  │   ├─ Task 2: Pending Tx Stream (independent)
  │   └─ Task 3: Strategy Engine (consumes 1 & 2)
  │
  └─ Broadcast Channel (MPMC)
      ├─ Capacity: 512 events
      └─ Non-blocking sends
```

### Synchronization Points
1. **Broadcast Channel**: Lock-free event distribution
2. **Provider Calls**: Serialized by ethers-rs
3. **REVM Simulation**: No locking (immutable fork)
4. **Bundle Submission**: Parallel HTTP requests

### Performance Characteristics
- **Latency**: ~100-500ms from tx detection to bundle submission
- **Throughput**: ~1000 pending txs/second processing
- **CPU Usage**: ~50-80% on 4 cores during high activity
- **Memory**: ~500MB-2GB (depends on pool cache size)

## Error Handling Strategy

### Levels of Errors
1. **Fatal**: Restart process
   - WebSocket connection lost
   - Provider unreachable
   - Contract deployment failed

2. **Recoverable**: Log and continue
   - Simulation reverts
   - Bundle rejected
   - Trace call fails

3. **Expected**: Silent ignore
   - Non-Uniswap transactions
   - Non-WETH pairs
   - Unprofitable opportunities

### Recovery Mechanisms
```rust
// Automatic retry with backoff
retry_with_backoff(|| {
    provider.get_transaction(hash)
}, max_retries: 3, backoff: 100ms)

// Circuit breaker
if consecutive_failures > 10 {
    pause_for(Duration::from_secs(60));
}
```

## Security Considerations

### Smart Contract Security
1. **Owner Check**: Only bot can call fallback
2. **Block Number Check**: Prevent stale transactions
3. **No Approvals**: Contract never approves tokens
4. **Emergency Withdraw**: recoverToken() for stuck funds

### Operational Security
1. **Private Key**: Stored in `.env`, never committed
2. **Bundle Privacy**: Transactions only visible to builders
3. **Gas Limits**: Hardcoded to prevent overspending
4. **Slippage**: Calculated conservatively

### Attack Vectors
1. **Uncle Blocks**: Not protected (future work)
2. **Frontrunning Builders**: Possible but rare
3. **Poisoned Tokens**: Need poison checker
4. **Reentrancy**: Not applicable (no external calls from contract)

---

This architecture is designed for:
- **Speed**: Minimal latency from detection to execution
- **Reliability**: Graceful error handling
- **Scalability**: Easy to add more DEXs/strategies
- **Maintainability**: Clear module boundaries

Next: Implementation Guide →
