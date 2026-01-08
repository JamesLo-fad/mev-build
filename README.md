# Multi-Chain MEV Bot - Ethereum & Solana

🔷 **Ethereum** • 🟣 **Solana** • 🚀 **Multi-Chain**

**Production-grade multi-chain MEV extraction framework** built in Rust, designed for profitable trading across Ethereum and Solana blockchains with concurrent execution.

## ⚠️ **FRAMEWORK STATUS**

**Version:** 0.1.0
**Target Use:** Production MEV trading for profit maximization
**Status:** ✅ Architecture Complete | ⏳ Strategy Implementation Required

**Production-Ready Components:**
- ✅ Multi-chain architecture and orchestrator
- ✅ Configuration system for all 3 modes (Ethereum/Solana/Multi)
- ✅ Smart contracts (Sandooo.sol) - Gas-optimized and production-ready
- ✅ Module structure and interfaces
- ✅ Comprehensive documentation (20+ guides)

**Requires Implementation for Profitability:**
- ⏳ Ethereum sandwich strategy logic (framework stub provided)
- ⏳ Ethereum arbitrage strategy logic (framework stub provided)
- ⏳ Solana arbitrage strategy logic (framework stub provided)
- ⏳ Solana liquidation strategy logic (framework stub provided)
- ⏳ Integration with existing implementations (e.g., solidquant/sandooo)

**Path to Profitability:**
1. Implement strategy logic (copy from solidquant/sandooo or build custom)
2. Test thoroughly on testnet
3. Deploy to production with small capital
4. Monitor, optimize, and scale for maximum profit

See `claude/MULTI-CHAIN-IMPLEMENTATION.md` for complete implementation guidance.

## 🌟 **Multi-Chain Support**

This framework supports running MEV strategies on **both Ethereum and Solana** simultaneously! Choose your operating mode:

- 🔷 **Ethereum-only** (backward compatible - mempool-based sandwiches)
- 🟣 **Solana-only** (state-based arbitrage & liquidations)
- 🔷🟣 **Multi-chain** (concurrent execution across both chains)

## ⚠️ Disclaimer

This software is provided for **MEV extraction and trading purposes**. Running MEV bots involves significant financial risk. The authors are not responsible for any financial losses incurred. **Use at your own risk.**

**Risk Factors:**
- High competition from sophisticated traders
- Gas costs can exceed profits
- Smart contract vulnerabilities
- Market volatility and slippage
- Regulatory considerations

**Start small, test thoroughly, and scale carefully.**

## 🎯 What is This?

**A production-grade multi-chain MEV extraction framework** designed for profitable trading:

### 🔷 Ethereum Strategies (Mempool-Based)
- Monitors Ethereum mempool for profitable sandwich opportunities
- Identifies Uniswap V2/V3 swaps using transaction tracing
- Simulates sandwich attacks using REVM (Ethereum Virtual Machine)
- Optimizes input amounts for maximum profit
- Submits atomic bundles to Flashbots and other builders

### 🟣 Solana Strategies (State-Based)
- Cross-DEX arbitrage across Raydium, Orca, and Serum
- Liquidation sniping on Solend, Mango Markets, and Drift
- Back-running state changes for quick profits
- Fast execution optimized for 400ms block time

### 🚀 Multi-Chain Mode
- Concurrent execution across both chains
- Dynamic capital allocation based on market conditions
- Automated strategy selection and rebalancing
- Performance monitoring and risk management

**Choose your mode:**
```bash
# .env file
BOT_MODE=ethereum  # Ethereum-only (backward compatible)
BOT_MODE=solana    # Solana-only
BOT_MODE=multi     # Both chains concurrently
```

**Architecture Highlights:**
- **Ethereum:** Exploits public mempool for sandwich attacks (impossible on Solana)
- **Solana:** Monitors on-chain state for arbitrage and liquidations (no mempool)
- **Multi-Chain:** Runs all strategies concurrently with dynamic capital allocation

See `claude/CHAIN-COMPARISON.md` for detailed analysis of why different strategies work on each chain.

## 📚 Documentation

All documentation is in the `claude/` directory:

- **[INDEX.md](claude/INDEX.md)**: Master navigation for all documentation
- **[MULTI-CHAIN-IMPLEMENTATION.md](claude/MULTI-CHAIN-IMPLEMENTATION.md)**: 🌟 **NEW!** Complete multi-chain setup guide
- **[SECURITY-AUDIT.md](claude/SECURITY-AUDIT.md)**: ⚠️ Read this FIRST - Security review
- **[CHAIN-COMPARISON.md](claude/CHAIN-COMPARISON.md)**: 🔷🟣 Ethereum vs Solana - Technical differences
- **[QUICKNODE-INTEGRATION.md](claude/QUICKNODE-INTEGRATION.md)**: QuickNode RPC setup (RECOMMENDED)
- **[STRATEGY-REVIEW.md](claude/STRATEGY-REVIEW.md)**: Strategy analysis and optimization roadmap
- **[GETTING-STARTED.md](claude/GETTING-STARTED.md)**: Fastest path to get started
- **[STEP-BY-STEP-GUIDE.md](claude/STEP-BY-STEP-GUIDE.md)**: Comprehensive implementation guide
- **[00-OVERVIEW.md](claude/00-OVERVIEW.md)**: High-level understanding of MEV and sandwich bots
- **[01-ARCHITECTURE.md](claude/01-ARCHITECTURE.md)**: Detailed system architecture
- **[02-IMPLEMENTATION-GUIDE.md](claude/02-IMPLEMENTATION-GUIDE.md)**: Development roadmap

## 🚀 Quick Start

### ⚡ Fastest Way to Start (Multi-Chain)

```bash
# 1. Choose operating mode
cp .env.example .env
nano .env  # Set BOT_MODE=ethereum, solana, or multi

# 2. For Ethereum: Setup QuickNode (RECOMMENDED)
# See: claude/QUICKNODE-INTEGRATION.md
# Get API key from https://www.quicknode.com/

# 3. For Solana: Setup Solana RPC
# QuickNode Solana or use public endpoints

# 4. For Multi-Chain: Complete setup guide
# See: claude/MULTI-CHAIN-IMPLEMENTATION.md

# 5. Run
cargo run
```

### 📚 Or Follow Detailed Guides

**For Multi-Chain Setup:**
- Read `claude/MULTI-CHAIN-IMPLEMENTATION.md` for complete guide

**For Ethereum-Only (Original):**
- Read `claude/STEP-BY-STEP-GUIDE.md` for comprehensive instructions

**Prerequisites:**

1. **Rust** (latest stable)
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

2. **Foundry** (for smart contracts)
```bash
curl -L https://foundry.paradigm.xyz | bash
foundryup
```

3. **Ethereum Node Access**

**Option A: QuickNode (RECOMMENDED for MEV)**
```bash
# Sign up at https://www.quicknode.com/
# Choose Ethereum Mainnet
# Enable add-ons: Trace API, Debug & Archive Mode
# Get your HTTP and WSS endpoints

# Benefits:
# - Low latency (critical for MEV)
# - 99.9% uptime
# - Trace API for faster detection
# - No infrastructure maintenance

# See full setup guide:
open claude/QUICKNODE-INTEGRATION.md
```

**Option B: Local Geth Node**
```bash
# Requires ~2TB storage + sync time
geth --syncmode snap --http --ws --http.api eth,net,web3,debug,trace
```

**Option C: Other RPC Providers (Alchemy, Infura)**
```bash
# Ensure debug API is available
# Get API key from provider
# May have higher latency than QuickNode
```

**Installation:**

1. **Setup and verify**
```bash
cd mev-build
./setup.sh  # Verifies your environment
```

2. **Configure**
```bash
cp .env.example .env
nano .env  # Add your RPC & private key
chmod 600 .env
```

3. **Deploy smart contract** (testnet first!)
```bash
cd contracts
forge test --fork-url <your-rpc-url> -vv  # Test first
forge create --rpc-url <testnet-rpc> --private-key $PRIVATE_KEY src/Sandooo.sol:Sandooo
```

4. **Run in debug mode** (safe - no real transactions)
```bash
DEBUG=true cargo run
```

### 📖 Full Documentation

See `claude/GETTING-STARTED.md` for detailed guide, or `claude/STEP-BY-STEP-GUIDE.md` for comprehensive implementation instructions.

## 📁 Project Structure

```
mev-build/
├── src/
│   ├── main.rs                 # Entry point
│   ├── lib.rs                  # Module exports
│   ├── common/                 # Core utilities
│   │   ├── constants.rs        # Configuration
│   │   ├── streams.rs          # Mempool monitoring
│   │   ├── utils.rs            # Helper functions
│   │   ├── pools.rs            # Pool management
│   │   ├── tokens.rs           # Token management
│   │   ├── bytecode.rs         # Contract bytecode
│   │   └── execution.rs        # Bundle submission
│   └── sandwich/               # Strategy implementation
│       ├── strategy.rs         # Main event loop
│       ├── simulation.rs       # Transaction tracing
│       ├── appetizer.rs        # Quick profit check
│       ├── optimization.rs     # Amount optimization
│       └── main_dish.rs        # Final simulation
├── contracts/                  # Solidity contracts
│   ├── src/
│   │   └── Sandooo.sol        # Sandwich contract
│   └── test/
│       └── Sandooo.t.sol      # Contract tests
├── claude/                     # Documentation
├── cache/                      # Pool/token cache
└── logs/                       # Runtime logs
```

## 🔧 Configuration

### Environment Variables

| Variable | Description | Example |
|----------|-------------|---------|
| `HTTPS_URL` | HTTP RPC endpoint | `http://localhost:8545` |
| `WSS_URL` | WebSocket endpoint | `ws://localhost:8546` |
| `BOT_ADDRESS` | Deployed contract address | `0x...` |
| `PRIVATE_KEY` | Your wallet private key | `0x...` |
| `IDENTITY_KEY` | Flashbots identity | `0x...` |
| `DEBUG` | Simulation mode (true/false) | `true` |

### Debug vs Production Mode

**Debug Mode** (`DEBUG=true`):
- Simulates opportunities only
- No real transactions sent
- Safe for testing and learning

**Production Mode** (`DEBUG=false`):
- Submits real bundles to builders
- Uses real funds
- Requires deployed contract

## 📊 How It Works

### 1. Detection
```
Mempool → Filter Uniswap V2 → Trace Call → Extract Swaps → WETH Pairs Only
```

### 2. Simulation
```
Appetizer (0.1 WETH) → Profitable? → Optimize Amount → Final Simulation
```

### 3. Execution
```
Build Bundle → Sign Transactions → Submit to Builders → Monitor Results
```

### 4. Profit Calculation
```
Profit = (Tokens Received from Backrun) - (WETH Spent in Frontrun)
Gas Cost = (Frontrun Gas + Backrun Gas) * Base Fee
Revenue = Profit - Gas Cost
Bribe = Revenue * 0.99  // 99% to builder
```

## 🎓 Learning Path

### For Beginners
1. Read [00-OVERVIEW.md](claude/00-OVERVIEW.md) to understand MEV
2. Review [01-ARCHITECTURE.md](claude/01-ARCHITECTURE.md) for system design
3. Follow [02-IMPLEMENTATION-GUIDE.md](claude/02-IMPLEMENTATION-GUIDE.md) step by step
4. Run in debug mode and observe logs
5. Use Eigenphi/Gambit Labs to analyze competition

### For Advanced Users
1. Review source code in `src/`
2. Optimize smart contract gas usage
3. Add Uniswap V3 support
4. Integrate arbitrage opportunities
5. Implement multi-victim bundling

## 🔍 Monitoring & Analysis

### Tools
- **Gambit Labs**: https://www.gmbit.co/auction - See bundle competition
- **Eigenphi**: https://eigenphi.io/ - Analyze winning strategies
- **Flashbots**: https://docs.flashbots.net/ - Builder documentation

### Key Metrics
- **Detection Rate**: Opportunities per block
- **Simulation Success**: % passing profitability check
- **Bundle Success**: % included in blocks
- **Average Profit**: Per successful sandwich
- **Latency**: Detection to submission time

## 🛡️ Safety & Risk Management

### Risk Monitoring System

**NEW:** Comprehensive risk management system with automatic circuit breakers, real-time monitoring, and alerts.

**Quick Integration:**
```rust
// 1. Setup monitoring
let risk_monitor = Arc::new(RiskMonitor::new());
risk_monitor.register_strategy(StrategyId::EthSandwich, 10.0, CircuitBreakerConfig::default()).await;

// 2. Before execution - check if allowed
if !risk_monitor.should_allow_execution(StrategyId::EthSandwich).await { return; }

// 3. After execution - record result
risk_monitor.record_transaction(strategy_id, success, profit, gas_cost, balance, capital, duration).await;
```

**Features:**
- ✅ Automatic circuit breakers (halt on excessive losses)
- ✅ Real-time profitability & risk metrics
- ✅ Multi-level alerts (Info/Warning/Critical/Emergency)
- ✅ Zero performance impact (async monitoring)

**See:** `RISK_MANAGEMENT_GUIDE.md` for complete guide | `src/risk/` for implementation

### Before Running in Production
- [ ] Read `RISK_MANAGEMENT_GUIDE.md`
- [ ] Test thoroughly on testnet
- [ ] Start with small amounts (<0.5 ETH)
- [ ] Setup risk monitoring system
- [ ] Configure circuit breakers
- [ ] Add poison token checker
- [ ] Secure private key storage

### Common Risks
- **Competition**: Many sophisticated bots competing
- **Gas Costs**: Can exceed profits (monitor gas efficiency ratio)
- **Smart Contract Bugs**: Can lose funds (audit before deployment)
- **Honeypot Tokens**: Can trap your tokens (add token checker)
- **Solana No Atomic Bundles**: Buy succeeds, sell fails = loss (CRITICAL)
- **Circuit Breaker Failure**: Bot continues losing money (✅ implemented)

## 🚧 Roadmap

### Current State (v0.1)
- ✅ Uniswap V2 sandwich detection
- ✅ Single victim sandwiches
- ✅ WETH pairs only
- ✅ Basic REVM simulation
- ✅ Multi-builder submission

### Next Steps (v0.2)
- ⏳ Uniswap V3 integration
- ⏳ Multi-victim bundling
- ⏳ Integrated arbitrage
- ⏳ Stablecoin sandwiches
- ⏳ Poison token filter

### Future (v1.0)
- 📋 JIT liquidity provision
- 📋 Cross-DEX opportunities
- 📋 Non-WETH token pairs
- 📋 Advanced bundle strategies
- 📋 ML-based opportunity scoring

## 🤝 Contributing

This is an educational project. Contributions welcome:
- Bug fixes
- Documentation improvements
- Performance optimizations
- New strategy implementations

## 📝 License

MIT License - See LICENSE file

## 🙏 Acknowledgments

- **libevm/subway**: Original JavaScript reference implementation
- **solidquant**: Rust implementation inspiration and guides
- **Flashbots**: MEV infrastructure and documentation
- **Foundry**: Smart contract development tools
- **REVM**: Fast EVM simulation

## 📞 Support

- **Discord**: Join MEV research communities
- **GitHub Issues**: Report bugs or ask questions
- **Documentation**: Check `claude/` directory for detailed guides

## ⚖️ Legal

This software is provided "as is" without warranty. MEV extraction may be subject to regulations in your jurisdiction. Ensure compliance with all applicable laws before use.

---

**Remember**: This is primarily an educational tool. Real profitability in MEV requires significant additional optimization, strategy development, and market understanding. The MEV space is highly competitive and constantly evolving.

**Good luck and happy researching! 🚀**
