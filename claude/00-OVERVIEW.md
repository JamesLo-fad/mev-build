# MEV Sandwich Bot Framework - Complete Overview

## What is a Sandwich Bot?

A **sandwich bot** is a type of MEV (Maximal Extractable Value) bot that profits by "sandwiching" victim transactions between two of its own transactions:

1. **Frontrun Transaction**: Buy tokens before the victim
2. **Victim Transaction**: The user's trade that moves the price
3. **Backrun Transaction**: Sell tokens after the victim at a higher price

## Project Intelligence & Understanding

### Core Concepts

#### 1. MEV (Maximal Extractable Value)
- Value that can be extracted from blockchain by reordering, including, or excluding transactions
- Sandwich attacks are one of the most common MEV strategies
- Requires understanding of DEX mechanics, gas optimization, and bundle submission

#### 2. How Sandwiches Work
```
Initial State: Pool has 100 WETH and 10,000 TOKEN
Victim wants to buy: 10 WETH → ~900 TOKEN

Sandwich Attack:
1. Bot Frontrun: Buy 5 WETH → 476 TOKEN (price moves)
2. Victim: Buy 10 WETH → 826 TOKEN (slippage increased)
3. Bot Backrun: Sell 476 TOKEN → 5.2 WETH (profit 0.2 WETH)

Profit = 0.2 WETH - Gas Costs
```

#### 3. Why This is Complex
- **Competition**: Hundreds of bots competing for same opportunities
- **Gas Optimization**: Every gas unit counts
- **Speed**: Microseconds matter in detecting and submitting
- **Simulation**: Must calculate profitability before execution
- **Bundle Building**: Must work with block builders (Flashbots, etc.)

### Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│                        MEV BOT SYSTEM                        │
└─────────────────────────────────────────────────────────────┘
                              │
        ┌─────────────────────┼─────────────────────┐
        │                     │                     │
        ▼                     ▼                     ▼
┌──────────────┐    ┌──────────────────┐   ┌──────────────┐
│   MEMPOOL    │    │   SIMULATION     │   │   EXECUTION  │
│   MONITOR    │───▶│     ENGINE       │──▶│    ENGINE    │
└──────────────┘    └──────────────────┘   └──────────────┘
        │                     │                     │
        │                     │                     │
    ┌───┴───┐           ┌────┴────┐          ┌────┴─────┐
    │ WSS   │           │  REVM   │          │ Builders │
    │ Node  │           │  Sim    │          │ Flashbots│
    └───────┘           └─────────┘          └──────────┘
```

### Key Components

#### 1. **Mempool Monitoring** (`src/common/streams.rs`)
- Connects to Ethereum node via WebSocket
- Monitors pending transactions in real-time
- Filters for potential sandwich targets
- Tracks new blocks for base fee calculations

#### 2. **Transaction Identification** (`src/sandwich/simulation.rs`)
- Uses `debug_traceCall` to understand transaction behavior
- Extracts Uniswap V2 swap events from logs
- Identifies WETH pairs that can be sandwiched
- Determines buy/sell direction

#### 3. **Pool & Token Management** (`src/common/pools.rs`, `tokens.rs`)
- Maintains cache of all Uniswap V2 pools
- Stores token metadata (decimals, symbols)
- Updates pool reserves in real-time
- Filters out honeypots and scam tokens

#### 4. **Simulation Engine** (`src/sandwich/`)
- **Appetizer**: Quick profitability check with 0.1 WETH
- **Optimization**: Binary/quadratic search for optimal input amount
- **Main Dish**: Final simulation with accurate gas costs
- Uses REVM for fast, local EVM simulation

#### 5. **Smart Contract** (`contracts/src/Sandooo.sol`)
- Ultra gas-optimized Yul contract
- Minimizes gas costs for frontrun/backrun
- Handles token swaps directly with pairs
- Includes safety checks and recovery functions

#### 6. **Bundle Execution** (`src/common/execution.rs`)
- Submits bundles to multiple builders
- Calculates optimal bribe amounts
- Manages nonces and gas pricing
- Handles bundle simulation and validation

### Technology Stack

#### Rust Components
- **ethers-rs**: Ethereum interactions
- **revm**: EVM simulation engine
- **tokio**: Async runtime
- **foundry-evm-mini**: Integration with Foundry

#### Solidity/Yul
- **Foundry**: Smart contract development
- **Yul**: Low-level gas optimization
- **OpenZeppelin**: Standard interfaces

#### Infrastructure
- **Geth**: Full Ethereum node
- **Flashbots**: Bundle submission
- **Builder Network**: MEV-Boost compatible builders

### Competitive Landscape

#### What Makes a Winning Bot?

1. **Speed** (30% importance)
   - Fast mempool monitoring
   - Instant profitability calculations
   - Quick bundle submission

2. **Gas Optimization** (40% importance)
   - Optimized smart contract
   - Minimal frontrun/backrun gas
   - Efficient simulation

3. **Strategy** (30% importance)
   - Multi-pool arbitrage
   - JIT liquidity provision
   - Bundle grouping
   - Non-WETH pairs

#### Current Market State (2024-2026)

- **Top Searchers**: Jared, others with integrated arbitrage
- **Bundle Competition**: 10-50 bots per opportunity
- **Profit Margins**: 0.01-0.1 ETH per sandwich
- **Success Rate**: 1-5% of detected opportunities

### Development Roadmap

#### Phase 1: Basic Sandwich (Current)
- [x] Uniswap V2 sandwich detection
- [x] Single victim sandwiches
- [x] WETH pairs only
- [x] Basic simulation

#### Phase 2: Optimizations (Next)
- [ ] Uniswap V3 integration
- [ ] Multi-victim bundling
- [ ] Integrated arbitrage
- [ ] Stablecoin sandwiches

#### Phase 3: Advanced (Future)
- [ ] JIT liquidity provision
- [ ] Cross-DEX opportunities
- [ ] Non-WETH token sandwiches
- [ ] Multi-block strategies

### Risk Factors

#### Technical Risks
- **Uncle blocks**: No protection implemented yet
- **Reorgs**: Can cause losses
- **Failed simulations**: May not match reality
- **Gas estimation**: Can be inaccurate

#### Economic Risks
- **Fierce competition**: Hard to be profitable
- **Gas costs**: Can exceed profits
- **Slippage**: Victim may set tight tolerance
- **Honeypots**: Malicious tokens can trap funds

#### Operational Risks
- **Node reliability**: Downtime = missed opportunities
- **Builder reliability**: Not all bundles are included
- **Smart contract bugs**: Can lose all funds
- **Key management**: Private key security critical

### Best Practices

1. **Always simulate before executing**
2. **Use multiple builders for redundancy**
3. **Implement circuit breakers**
4. **Monitor for poison tokens**
5. **Test extensively on testnet**
6. **Start with small amounts**
7. **Keep detailed logs**
8. **Monitor gas prices continuously**

### Performance Metrics

#### What to Track
- **Detection rate**: Opportunities identified per block
- **Simulation success**: % of simulations that pass
- **Bundle success**: % of bundles included in blocks
- **Profit per opportunity**: Average profit when successful
- **Gas efficiency**: Average gas used
- **Latency**: Time from detection to submission

#### Current Baseline (This Bot)
- Detection: ~5-10 opportunities per 100 blocks
- Simulation success: ~60-70%
- Bundle success: ~1-5% (highly competitive)
- Gas per sandwich: ~220k gas total
- Latency: <500ms from detection to submission

### Learning Resources

1. **MEV Basics**
   - Flashbots documentation
   - MEV.wtf
   - Eigenphi analytics

2. **Technical Deep Dives**
   - Yul assembly language
   - REVM documentation
   - Ethers-rs book

3. **Competitive Analysis**
   - Gambit Labs auction stats
   - Eigenphi transaction analysis
   - Jared's MEV strategies

### Success Criteria

You'll know your bot is competitive when:
- [ ] Winning 5%+ of bundles submitted
- [ ] Net positive after gas costs
- [ ] Latency under 300ms
- [ ] Gas usage under 200k per sandwich
- [ ] Handling V3 pools
- [ ] Implementing arbitrage integration

---

**Remember**: This is an educational framework. Real profitability requires significant additional optimization and strategy development. The MEV space is highly competitive and constantly evolving.
