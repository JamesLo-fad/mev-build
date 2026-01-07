# MEV Sandwich Bot

A comprehensive MEV sandwich bot framework built in Rust, designed for educational purposes and as a foundation for MEV research.

## ⚠️ Disclaimer

This software is provided for **educational and research purposes only**. Running MEV bots involves significant financial risk. The authors are not responsible for any financial losses incurred. Use at your own risk.

## 🎯 What is This?

This is a fully functional sandwich bot that:
- Monitors Ethereum mempool for profitable sandwich opportunities
- Identifies Uniswap V2 swaps using transaction tracing
- Simulates sandwich attacks using REVM
- Optimizes input amounts for maximum profit
- Submits bundles to multiple block builders
- Includes comprehensive documentation and learning materials

## 📚 Documentation

All documentation is in the `claude/` directory:

- **[00-OVERVIEW.md](claude/00-OVERVIEW.md)**: High-level understanding of MEV and sandwich bots
- **[01-ARCHITECTURE.md](claude/01-ARCHITECTURE.md)**: Detailed system architecture
- **[02-IMPLEMENTATION-GUIDE.md](claude/02-IMPLEMENTATION-GUIDE.md)**: Step-by-step implementation guide

## 🚀 Quick Start

### ⚡ Fastest Way to Start

```bash
# 1. Read security audit (MANDATORY)
open claude/SECURITY-AUDIT.md

# 2. Run interactive setup
./quickstart.sh

# 3. Follow the guide
# That's it! The script walks you through everything.
```

### 📚 Or Follow Manual Setup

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

3. **Ethereum Node** (Geth or RPC provider)
```bash
# Option A: Local node
geth --syncmode snap --http --ws

# Option B: Use Alchemy/Infura (easier)
# Get API key from https://www.alchemy.com/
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

### Before Running in Production
- [ ] Test thoroughly on testnet
- [ ] Start with small amounts (<0.5 ETH)
- [ ] Implement circuit breakers
- [ ] Add poison token checker
- [ ] Setup monitoring and alerts
- [ ] Secure private key storage
- [ ] Review smart contract security

### Common Risks
- **Competition**: Many sophisticated bots competing
- **Gas Costs**: Can exceed profits
- **Smart Contract Bugs**: Can lose funds
- **Honeypot Tokens**: Can trap your tokens
- **Uncle Blocks**: No protection implemented
- **Reorgs**: Can cause losses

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
