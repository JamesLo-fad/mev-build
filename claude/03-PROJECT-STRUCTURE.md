# MEV Sandwich Bot - Complete Project Structure

## Directory Tree

```
mev-build/
├── Cargo.toml                      # Rust project configuration
├── .env.example                    # Environment template
├── .env                            # Your configuration (create from .env.example)
├── README.md                       # Project overview
│
├── claude/                         # Documentation & Intelligence
│   ├── 00-OVERVIEW.md             # MEV & sandwich bot concepts
│   ├── 01-ARCHITECTURE.md         # System architecture
│   ├── 02-IMPLEMENTATION-GUIDE.md # Step-by-step guide
│   └── 03-PROJECT-STRUCTURE.md    # This file
│
├── src/                            # Rust source code
│   ├── main.rs                    # Entry point
│   ├── lib.rs                     # Module exports
│   │
│   ├── common/                    # Core utilities
│   │   ├── mod.rs                # Module declaration
│   │   ├── constants.rs          # Configuration & constants
│   │   ├── streams.rs            # Mempool monitoring
│   │   ├── utils.rs              # Helper functions
│   │   ├── pools.rs              # Pool management
│   │   ├── tokens.rs             # Token management
│   │   ├── bytecode.rs           # Contract bytecode
│   │   └── execution.rs          # Bundle submission
│   │
│   └── sandwich/                  # Strategy implementation
│       ├── mod.rs                # Module declaration
│       ├── strategy.rs           # Main event loop
│       ├── simulation.rs         # Transaction tracing
│       ├── appetizer.rs          # Quick profit check
│       ├── optimization.rs       # Amount optimization
│       └── main_dish.rs          # Final simulation
│
├── contracts/                      # Smart contracts
│   ├── foundry.toml              # Foundry configuration
│   ├── src/
│   │   └── Sandooo.sol          # Sandwich contract (Yul)
│   └── test/
│       └── Sandooo.t.sol        # Contract tests
│
├── cache/                          # Runtime cache
│   ├── pools.csv                 # Pool cache
│   └── tokens.csv                # Token cache
│
└── logs/                           # Runtime logs
    └── bot.log                    # Application logs
```

## Implementation Status

### ✅ Completed
- [x] Project structure setup
- [x] Cargo.toml configuration
- [x] Comprehensive documentation (3 guides)
- [x] Smart contract (Sandooo.sol)
- [x] Contract tests (Sandooo.t.sol)
- [x] Foundry configuration

### 🚧 To Implement (Full Code Files)
The following files need to be created with the full implementations shown in the reference materials:

#### Core Modules (src/common/)
- [ ] `constants.rs` - Environment & configuration
- [ ] `streams.rs` - Mempool streaming
- [ ] `utils.rs` - Helper functions
- [ ] `pools.rs` - Pool management (from solidquant reference)
- [ ] `tokens.rs` - Token management (from solidquant reference)
- [ ] `bytecode.rs` - Contract bytecode handling
- [ ] `execution.rs` - Bundle submission to builders

#### Strategy Modules (src/sandwich/)
- [ ] `strategy.rs` - Main event loop & coordination
- [ ] `simulation.rs` - Transaction tracing with debug_traceCall
- [ ] `appetizer.rs` - Quick 0.1 WETH profitability check
- [ ] `optimization.rs` - Quadratic search for optimal amount
- [ ] `main_dish.rs` - Final accurate simulation

#### Entry Points
- [ ] `main.rs` - Application entry point
- [ ] `lib.rs` - Module exports

## Key Implementation Files Reference

### From solidquant/sandooo:
These files are available in the GitHub repository and contain complete implementations:

1. **src/common/constants.rs**
   - URL: https://github.com/solidquant/sandooo/blob/main/src/common/constants.rs
   - Features: Environment loading, network constants

2. **src/common/streams.rs**
   - URL: https://github.com/solidquant/sandooo/blob/main/src/common/streams.rs
   - Features: Block & pending tx streaming

3. **src/common/utils.rs**
   - URL: https://github.com/solidquant/sandooo/blob/main/src/common/utils.rs
   - Features: Logging, fee calculation, access lists

4. **src/common/pools.rs**
   - URL: https://github.com/solidquant/sandooo/blob/main/src/common/pools.rs
   - Features: Load pools from blockchain, cache management

5. **src/common/tokens.rs**
   - URL: https://github.com/solidquant/sandooo/blob/main/src/common/tokens.rs
   - Features: Load token metadata, validation

6. **src/common/bytecode.rs**
   - URL: https://github.com/solidquant/sandooo/blob/main/src/common/bytecode.rs
   - Features: Contract bytecode for REVM

7. **src/common/execution.rs**
   - URL: https://github.com/solidquant/sandooo/blob/main/src/common/execution.rs
   - Features: Sign transactions, submit to builders

8. **src/sandwich/strategy.rs**
   - URL: https://github.com/solidquant/sandooo/blob/main/src/sandwich/strategy.rs
   - Features: Main event loop, opportunity detection

9. **src/sandwich/simulation.rs**
   - URL: https://github.com/solidquant/sandooo/blob/main/src/sandwich/simulation.rs
   - Features: debug_traceCall, log extraction

10. **src/sandwich/appetizer.rs**
    - URL: https://github.com/solidquant/sandooo/blob/main/src/sandwich/appetizer.rs
    - Features: Quick profitability check

11. **src/sandwich/optimization.rs**
    - URL: https://github.com/solidquant/sandooo/blob/main/src/sandwich/optimization.rs
    - Features: Optimize input amount

12. **src/sandwich/main_dish.rs**
    - URL: https://github.com/solidquant/sandooo/blob/main/src/sandwich/main_dish.rs
    - Features: Final simulation with gas

### From libevm/subway:
Reference implementation in JavaScript (for comparison):

1. **bot/index.js**
   - Features: Main bot logic, sandwich detection

2. **bot/src/numeric.js**
   - Features: Profit calculations, optimal amount

3. **bot/src/relayer.js**
   - Features: Flashbots bundle submission

4. **contracts/src/Sandwich.sol**
   - Features: Simple sandwich contract (Yul/Solidity)

## Quick Start Commands

### 1. Setup Environment
```bash
# Create .env from example
cp .env.example .env

# Edit .env with your configuration
nano .env
```

### 2. Build Rust Project
```bash
# Build in debug mode
cargo build

# Build optimized release
cargo build --release
```

### 3. Test Smart Contracts
```bash
cd contracts

# Install Foundry dependencies
forge install

# Run tests
forge test --fork-url $HTTPS_URL -vv

# Deploy contract (production)
forge create --rpc-url $HTTPS_URL --private-key $PRIVATE_KEY src/Sandooo.sol:Sandooo
```

### 4. Run Bot
```bash
# Debug mode (simulation only)
DEBUG=true cargo run

# Production mode (real trading)
DEBUG=false cargo run --release
```

## Configuration Guide

### .env Variables Explained

```bash
# === Node Configuration ===
HTTPS_URL=http://localhost:8545      # HTTP RPC endpoint
WSS_URL=ws://localhost:8546          # WebSocket endpoint

# === Bot Configuration ===
BOT_ADDRESS="0x..."                  # Deployed Sandooo contract address
PRIVATE_KEY="0x..."                  # Your wallet private key (keep secret!)
IDENTITY_KEY="0x..."                 # Flashbots identity key

# === Telegram Alerts (Optional) ===
TELEGRAM_TOKEN=""                    # Telegram bot token
TELEGRAM_CHAT_ID=""                  # Your Telegram chat ID
USE_ALERT=false                      # Enable/disable alerts

# === Mode ===
DEBUG=true                           # true = simulation, false = real trading

# === Rust ===
RUST_BACKTRACE=1                     # Show full stack traces
RUST_LOG=info                        # Log level: trace, debug, info, warn, error
```

### Recommended Node Setup

**Option 1: Local Full Node (Geth)**
```bash
# Start Geth with HTTP and WebSocket
geth --syncmode snap \
     --http --http.api eth,net,web3,debug \
     --ws --ws.api eth,net,web3,debug \
     --http.corsdomain "*" \
     --ws.origins "*"
```

**Option 2: RPC Provider**
```bash
# Alchemy
HTTPS_URL=https://eth-mainnet.g.alchemy.com/v2/YOUR_API_KEY
WSS_URL=wss://eth-mainnet.g.alchemy.com/v2/YOUR_API_KEY

# Infura
HTTPS_URL=https://mainnet.infura.io/v3/YOUR_API_KEY
WSS_URL=wss://mainnet.infura.io/ws/v3/YOUR_API_KEY
```

## Development Workflow

### Phase 1: Setup (Day 1)
1. ✅ Review documentation in `claude/`
2. ✅ Create `.env` from `.env.example`
3. ⏳ Implement core modules (`constants.rs`, `streams.rs`, `utils.rs`)
4. ⏳ Test mempool streaming

### Phase 2: Data Management (Day 2-3)
1. ⏳ Implement `pools.rs` - Load Uniswap V2 pools
2. ⏳ Implement `tokens.rs` - Load token metadata
3. ⏳ Test pool/token cache system
4. ⏳ Verify data persistence

### Phase 3: Identification (Day 3-4)
1. ⏳ Implement `simulation.rs` - Transaction tracing
2. ⏳ Test `debug_traceCall` functionality
3. ⏳ Implement swap event extraction
4. ⏳ Test on real pending transactions

### Phase 4: Simulation (Day 4-6)
1. ⏳ Implement `appetizer.rs` - Quick check
2. ⏳ Implement `optimization.rs` - Amount search
3. ⏳ Implement `main_dish.rs` - Final simulation
4. ⏳ Test full simulation pipeline

### Phase 5: Execution (Day 6-7)
1. ⏳ Implement `execution.rs` - Bundle building
2. ⏳ Test transaction signing
3. ⏳ Test builder submission (debug mode)
4. ⏳ Verify bundle format

### Phase 6: Integration (Day 7-8)
1. ⏳ Implement `strategy.rs` - Main event loop
2. ⏳ Integrate all components
3. ⏳ End-to-end testing in debug mode
4. ⏳ Performance optimization

### Phase 7: Production (Day 9-10)
1. ⏳ Deploy smart contract
2. ⏳ Fund contract with WETH
3. ⏳ Test with small amounts
4. ⏳ Monitor and analyze competition

## Testing Strategy

### Unit Tests
```bash
# Test individual modules
cargo test --lib

# Test specific module
cargo test common::utils
```

### Integration Tests
```bash
# Test full pipeline
cargo test --test integration
```

### Contract Tests
```bash
cd contracts
forge test -vv
```

### Manual Testing Checklist
- [ ] Mempool streaming works
- [ ] Pools load correctly
- [ ] Tokens load correctly
- [ ] Trace calls return valid data
- [ ] Swaps are extracted correctly
- [ ] Simulations run without errors
- [ ] Bundles format correctly
- [ ] Debug mode doesn't submit real txs

## Performance Benchmarks

### Target Latencies
| Component | Target | Acceptable | Slow |
|-----------|--------|------------|------|
| Detection | <50ms | <100ms | >200ms |
| Appetizer | <30ms | <50ms | >100ms |
| Optimization | <100ms | <200ms | >500ms |
| Main Dish | <50ms | <100ms | >200ms |
| Submission | <100ms | <200ms | >500ms |
| **Total** | **<300ms** | **<500ms** | **>1000ms** |

### Resource Usage
- **CPU**: 50-80% on 4 cores
- **Memory**: 500MB-2GB
- **Network**: 10-50 Mbps
- **Disk**: <100MB cache files

## Troubleshooting

### Common Issues

**1. Pools not loading**
```bash
# Check cache directory exists
mkdir -p cache

# Check node is synced
curl -X POST -H "Content-Type: application/json" \
  --data '{"jsonrpc":"2.0","method":"eth_syncing","params":[],"id":1}' \
  $HTTPS_URL
```

**2. Trace calls failing**
```bash
# Ensure using Geth (not all clients support debug_traceCall)
# Check node has debug API enabled
curl -X POST -H "Content-Type: application/json" \
  --data '{"jsonrpc":"2.0","method":"debug_traceCall","params":[],"id":1}' \
  $HTTPS_URL
```

**3. Simulations reverting**
```bash
# Enable debug logging
RUST_LOG=debug cargo run

# Check logs for revert reasons
tail -f logs/bot.log
```

**4. Bundles not landing**
```bash
# This is normal - check competition
# Visit: https://www.gmbit.co/auction?tx=<victim_tx>
# Compare your bribe with others
```

## Next Steps

1. **Clone reference implementation**
```bash
git clone https://github.com/solidquant/sandooo
# Copy files from src/ to your project
```

2. **Study the code**
   - Read each file thoroughly
   - Understand data flows
   - Note optimization techniques

3. **Implement step by step**
   - Start with constants.rs
   - Then streams.rs
   - Then pools.rs and tokens.rs
   - Finally sandwich/ modules

4. **Test thoroughly**
   - Unit tests for each module
   - Integration tests for full flow
   - Manual testing with debug mode

5. **Optimize**
   - Profile with `cargo flamegraph`
   - Identify bottlenecks
   - Optimize hot paths

6. **Deploy**
   - Start with small capital
   - Monitor closely
   - Adjust parameters based on results

## Resources & References

### Official Documentation
- **This Project**: `claude/` directory
- **Solidquant Repo**: https://github.com/solidquant/sandooo
- **Subway Repo**: https://github.com/libevm/subway
- **Foundry Book**: https://book.getfoundry.sh/
- **REVM Docs**: https://github.com/bluealloy/revm

### MEV Learning
- **Flashbots Docs**: https://docs.flashbots.net/
- **MEV.wtf**: https://www.mev.wtf/
- **Eigenphi**: https://eigenphi.io/
- **Gambit Labs**: https://www.gmbit.co/

### Technical References
- **Yul Documentation**: https://docs.soliditylang.org/en/latest/yul.html
- **EIP-1559**: https://eips.ethereum.org/EIPS/eip-1559
- **Uniswap V2 Docs**: https://docs.uniswap.org/contracts/v2/overview
- **Ethers-rs Book**: https://gakonst.com/ethers-rs/

---

**You now have a complete framework and roadmap for building your MEV sandwich bot!**

The full implementations are available in the solidquant/sandooo repository. Copy those files into your project structure and follow the implementation guide in `claude/02-IMPLEMENTATION-GUIDE.md`.

Good luck! 🚀
