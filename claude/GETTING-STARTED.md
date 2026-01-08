# 🚀 Getting Started - The Fastest Path

**Framework Version:** 0.1.0
**Target Use:** Production MEV trading for profit maximization
**Last Updated:** 2026-01-08

---

## ⚠️ **IMPORTANT: Framework for Profitable Trading**

This is a **production-grade framework** with complete architecture designed for **profitable MEV extraction**.

**Production-Ready:**
- ✅ Multi-chain architecture
- ✅ Smart contracts (gas-optimized)
- ✅ Configuration system
- ✅ Documentation

**Requires Implementation for Profitability:**
- ⏳ Strategy logic (copy from solidquant/sandooo or build custom)
- ⏳ Testing and optimization

**Path to Profit:**
1. Implement strategies
2. Test on testnet
3. Deploy with appropriate capital
4. Monitor and optimize

---

## ⚡ 5-Minute Quick Start

### For Experienced Developers

```bash
# 1. Navigate to project
cd /Users/jameslo-aa/mev-build

# 2. Read security audit (MANDATORY - 15 min)
open claude/SECURITY-AUDIT.md

# 3. Verify prerequisites
cargo --version && forge --version
# If missing, install: https://rustup.rs/ and https://getfoundry.sh/

# 4. Configure environment
cp .env.example .env
nano .env  # Add your RPC & private key (see CONFIGURATION-GUIDE.md)
chmod 600 .env

# 5. Test contracts (requires Foundry)
cd contracts
forge install foundry-rs/forge-std --no-commit
forge test --fork-url <your-rpc-url> -vv

# 6. Copy implementation (from solidquant/sandooo)
cd ..
# Follow STEP-BY-STEP-GUIDE.md Section 4

# 7. Test in debug mode (safe - no real transactions)
DEBUG=true cargo run

# 8. When ready, deploy to production
# Follow STEP-BY-STEP-GUIDE.md Section 3 & 7
```

---

## 📚 For Complete Beginners

### Week 1: Learning Phase

**Day 1-2 (4-6 hours):**
```bash
# 1. Read fundamentals
open claude/00-OVERVIEW.md        # 2 hours
open claude/01-ARCHITECTURE.md    # 2 hours

# 2. Understand security
open claude/SECURITY-AUDIT.md     # 1 hour

# 3. Review project structure
open claude/03-PROJECT-STRUCTURE.md  # 1 hour
```

**Day 3-4 (4-6 hours):**
```bash
# 1. Install prerequisites
# Rust: https://rustup.rs/
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Foundry: https://getfoundry.sh/
curl -L https://foundry.paradigm.xyz | bash && foundryup

# Verify installations
cargo --version  # Should show: cargo 1.75.0 or higher
forge --version  # Should show: forge 0.2.0 or higher

# 2. Configure environment
cp .env.example .env
# Edit .env with your settings (see CONFIGURATION-GUIDE.md for detailed instructions)
# Get RPC from QuickNode (recommended) or Alchemy/Infura if no local node

# 3. Read implementation guide
open claude/STEP-BY-STEP-GUIDE.md
```

### Week 2: Implementation Phase

**Day 5-7 (6-8 hours):**
```bash
# Deploy smart contract to TESTNET
cd contracts
forge test -vv
forge create --rpc-url <sepolia-rpc> \
  --private-key $PRIVATE_KEY \
  src/Sandooo.sol:Sandooo

# Save the deployed address
export BOT_ADDRESS=0x...
```

**Day 8-10 (8-10 hours):**
```bash
# Implement Rust code
# Option 1: Copy from reference
git clone https://github.com/solidquant/sandooo /tmp/sandooo-ref
cp /tmp/sandooo-ref/src/common/*.rs src/common/
cp /tmp/sandooo-ref/src/sandwich/*.rs src/sandwich/

# Option 2: Build from scratch
# Follow STEP-BY-STEP-GUIDE.md Section 4
```

**Day 11-14 (10-15 hours):**
```bash
# Build and test
cargo build

# Test in debug mode (safe - no real txs)
DEBUG=true cargo run

# Monitor output for 100+ blocks
# Analyze opportunities detected
```

### Week 3: Testing & Deployment

**Day 15-18 (8-10 hours):**
```bash
# Security verification
cargo audit
./setup.sh

# Deploy contract to mainnet
cd contracts
forge create --rpc-url $HTTPS_URL \
  --private-key $PRIVATE_KEY \
  --verify \
  src/Sandooo.sol:Sandooo

# Fund with small amount (0.1 WETH)
```

**Day 19-21 (varies):**
```bash
# Production mode (start small!)
DEBUG=false cargo run --release

# Monitor closely
# Check Etherscan
# Analyze competition on Gambit Labs
# Review results
```

---

## 🎯 Prerequisites Checklist

### Required Software

- [ ] **Rust** (latest stable)
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

- [ ] **Foundry** (latest)
  ```bash
  curl -L https://foundry.paradigm.xyz | bash && foundryup
  ```

- [ ] **Git**
  ```bash
  git --version
  ```

### Required Knowledge

- [ ] Basic Rust programming
- [ ] Solidity smart contracts
- [ ] Ethereum fundamentals
- [ ] MEV concepts (read 00-OVERVIEW.md)
- [ ] Security awareness (read SECURITY-AUDIT.md)

### Required Resources

- [ ] Ethereum RPC endpoint
  - **Recommended:** QuickNode (see `QUICKNODE-INTEGRATION.md`)
  - Alternative: Local Geth node (requires 2TB+ storage)
  - Alternative: Alchemy, Infura (may have higher latency)

- [ ] Test wallet with small ETH
  - NOT your main wallet
  - <0.5 ETH for testing

- [ ] Etherscan API key (optional, for verification)

---

## 📝 Configuration Template

### Minimal .env Setup

```bash
# Node endpoints
HTTPS_URL=https://eth-mainnet.g.alchemy.com/v2/YOUR_API_KEY
WSS_URL=wss://eth-mainnet.g.alchemy.com/v2/YOUR_API_KEY

# Bot configuration
BOT_ADDRESS=""  # Fill after deploying contract
PRIVATE_KEY="0xYOUR_TEST_WALLET_PRIVATE_KEY"
IDENTITY_KEY="0xANY_PRIVATE_KEY_FOR_FLASHBOTS"

# Safety settings
DEBUG=true  # ALWAYS start with true!
RUST_LOG=info
USE_ALERT=false
```

---

## ⚠️ Common Mistakes to Avoid

### Security Mistakes

1. ❌ **Using main wallet**
   - ✅ Create separate test wallet

2. ❌ **Committing .env to git**
   - ✅ Verify: `git check-ignore .env`

3. ❌ **Starting with large amounts**
   - ✅ Start with <0.5 ETH

4. ❌ **Skipping security audit**
   - ✅ Read SECURITY-AUDIT.md first

5. ❌ **Using Solana bot without review**
   - ✅ Audit code thoroughly first

### Implementation Mistakes

1. ❌ **Not testing on testnet**
   - ✅ Always test testnet first

2. ❌ **Skipping debug mode**
   - ✅ Run DEBUG=true extensively

3. ❌ **Copying code blindly**
   - ✅ Review every file copied

4. ❌ **Not monitoring closely**
   - ✅ Watch Etherscan, check logs

5. ❌ **Expecting immediate profit**
   - ✅ Understand 1-5% success rate

---

## 🔍 Quick Verification

### After Setup

```bash
# 1. Verify prerequisites
cargo --version  # Should show: cargo 1.75.0+
forge --version  # Should show: forge 0.2.0+

# 2. Verify .env configured
grep -v "^#" .env | grep -v "^$"
# Should show your actual values (not 0x000...)

# 3. Verify .env secured
ls -la .env  # Should show: -rw------- (600 permissions)

# 4. Verify gitignore works
git check-ignore .env  # Should output: .env

# 5. Verify documentation exists
ls claude/*.md | wc -l  # Should show: 20 (or more)

# 6. Verify contracts compile
cd contracts && forge build
# Should complete without errors

# 7. Verify Rust code compiles
cd .. && cargo check
# Should complete (may show warnings about unused code - that's expected for framework)
```

### Expected Output

All checks should pass:
- ✓ Rust installed (1.75.0 or higher)
- ✓ Foundry installed (0.2.0 or higher)
- ✓ .env secured (600 permissions)
- ✓ .env gitignored
- ✓ Documentation complete (20+ files)
- ✓ Contracts compile successfully
- ✓ Rust code compiles (warnings OK for framework stubs)

---

## 📞 When You Need Help

### 1. Check Documentation First

| Problem | Reference |
|---------|-----------|
| Setup issues | `STEP-BY-STEP-GUIDE.md` Section 2 |
| Security questions | `SECURITY-AUDIT.md` |
| Contract problems | `STEP-BY-STEP-GUIDE.md` Section 3 |
| Rust errors | `QUICK-REFERENCE.md` |
| General questions | `INDEX.md` |

### 2. Self-Diagnosis

```bash
# Check logs
tail -100 logs/bot.log | grep -i error

# Verify configuration
cat .env

# Test contract
cd contracts && forge test -vvvv

# Check compilation
cargo check
```

### 3. Community Resources

- Flashbots Discord
- Ethereum Stack Exchange
- GitHub Issues (solidquant/sandooo)
- MEV research forums

---

## 🎯 Success Milestones

### Week 1: Setup Complete ✓
- [ ] All documentation read
- [ ] Security audit understood
- [ ] Environment configured
- [ ] Prerequisites installed
- [ ] Contracts tested

### Week 2: Bot Running ✓
- [ ] Contract deployed (testnet)
- [ ] Rust code implemented
- [ ] Bot runs in debug mode
- [ ] Opportunities detected
- [ ] No errors in simulation

### Week 3: Production Ready ✓
- [ ] Contract deployed (mainnet)
- [ ] Debug mode tested (100+ blocks)
- [ ] Small amount funded
- [ ] Production mode tested
- [ ] Monitoring setup

### Month 1: Operational ✓
- [ ] Bot running stable
- [ ] 0+ bundles landed
- [ ] No security incidents
- [ ] Performance data collected
- [ ] Optimization plan ready

---

## 💡 Pro Tips

### Development Tips

1. **Use tmux/screen** for long-running processes
   ```bash
   tmux new -s mev-bot
   cargo run
   # Ctrl+B, D to detach
   ```

2. **Set up logging rotation**
   ```bash
   # Add to crontab
   0 0 * * * mv logs/bot.log logs/bot-$(date +\%Y\%m\%d).log
   ```

3. **Monitor resources**
   ```bash
   watch -n 5 'ps aux | grep mev-sandwich-bot'
   ```

4. **Use aliases**
   ```bash
   alias mev-run='cd /Users/jameslo-aa/mev-build && cargo run'
   alias mev-logs='tail -f /Users/jameslo-aa/mev-build/logs/bot.log'
   ```

### Security Tips

1. **Never expose private keys**
   - Use environment variables
   - Set restrictive permissions
   - Don't screenshot .env

2. **Regular audits**
   ```bash
   cargo audit
   # Note: setup.sh removed - use verification commands above instead
   ```

3. **Backup strategy**
   ```bash
   # Weekly backups
   tar -czf backup-$(date +%Y%m%d).tar.gz \
     .env Cargo.toml src/ contracts/
   ```

---

## 🚀 Next Steps

**Right Now:**
1. Read `claude/SECURITY-AUDIT.md` (15 min - MANDATORY)
2. Verify prerequisites installed (cargo --version && forge --version)
3. Choose your learning path above

**This Week:**
1. Complete setup and configuration (see detailed .env.example)
2. Test smart contracts on testnet
3. Understand architecture thoroughly

**This Month:**
1. Implement strategy logic (copy from solidquant/sandooo or build yourself)
2. Test thoroughly in debug mode (100+ blocks)
3. Deploy cautiously to production
4. Monitor closely

---

**Ready?** Start with: `open claude/SECURITY-AUDIT.md`

**Questions?** Check: `claude/INDEX.md` for navigation

**Configuration help?** See: Detailed comments in .env.example

---

**Last Updated:** 2026-01-08
**Framework Version:** 0.1.0
**Status:** ✅ Framework Ready | ⏳ Strategy Implementation Required
