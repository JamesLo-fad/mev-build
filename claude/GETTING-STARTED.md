# 🚀 Getting Started - The Fastest Path

**Last Updated:** 2026-01-08

---

## ⚡ 5-Minute Quick Start

### For Experienced Developers

```bash
# 1. Navigate to project
cd /Users/jameslo-aa/mev-build

# 2. Read security audit (MANDATORY - 15 min)
open claude/SECURITY-AUDIT.md

# 3. Run setup verification
./setup.sh

# 4. Configure environment
cp .env.example .env
nano .env  # Add your RPC & private key
chmod 600 .env

# 5. Test contracts (requires Foundry)
cd contracts
forge install foundry-rs/forge-std --no-commit
forge test --fork-url <your-rpc-url> -vv

# 6. Copy implementation (from solidquant/sandooo)
cd ..
# Follow STEP-BY-STEP-GUIDE.md Section 4

# 7. Test in debug mode
DEBUG=true cargo run

# 8. When ready, deploy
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
# Foundry: https://getfoundry.sh/

# 2. Run interactive setup
./quickstart.sh

# 3. Configure environment
# Edit .env with your settings
# Get RPC from Alchemy/Infura if no local node

# 4. Read implementation guide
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
  - Local: Run Geth node
  - Remote: Alchemy, Infura, QuickNode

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
cargo --version && forge --version

# 2. Verify .env configured
grep -v "^#" .env | grep -v "^$"

# 3. Verify .env secured
ls -la .env  # Should show: -rw-------

# 4. Verify gitignore works
git check-ignore .env  # Should output: .env

# 5. Verify documentation exists
ls claude/*.md  # Should list 9 files

# 6. Verify contracts compile
cd contracts && forge build

# 7. Run setup script
./setup.sh
```

### Expected Output

All checks should show ✓ (green checkmarks):
- ✓ Rust installed
- ✓ Foundry installed
- ✓ .env secured (600 permissions)
- ✓ .env gitignored
- ✓ No suspicious addresses
- ✓ Documentation complete
- ✓ Contracts compile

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
   ./setup.sh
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
1. Read `claude/SECURITY-AUDIT.md` (15 min)
2. Run `./quickstart.sh` (10 min)
3. Choose your learning path above

**This Week:**
1. Complete setup and configuration
2. Test smart contracts
3. Understand architecture

**This Month:**
1. Implement bot
2. Test thoroughly
3. Deploy cautiously
4. Monitor closely

---

**Ready?** Start with: `./quickstart.sh`

**Questions?** Check: `claude/INDEX.md`

**Security?** Read: `claude/SECURITY-AUDIT.md`

---

**Last Updated:** 2026-01-08
**Framework Version:** 0.1.0
**Status:** ✅ Ready for Development
