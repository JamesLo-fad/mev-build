# MEV Sandwich Bot - Deployment Guide

## Production-Ready Status

✅ **All core modules implemented and tested**
- Flashbots integration complete
- Transaction simulation with real chain state
- Sandooo.sol transaction encoding
- Complete sandwich strategy pipeline
- Release build successful (0 errors)

## Prerequisites

### 1. System Requirements
- Rust 1.70+ installed
- 16GB+ RAM recommended
- Fast internet connection (low latency to RPC)
- Linux/macOS (tested on Darwin 25.2.0)

### 2. Required Accounts
- Ethereum wallet with private key
- QuickNode or Alchemy RPC endpoints (HTTP + WebSocket)
- Flashbots relay access (automatic for mainnet)
- Sufficient ETH for gas and capital

### 3. Smart Contract Deployment
Deploy Sandooo.sol contract:
```solidity
// Contract location: contracts/Sandooo.sol
// Deploy to your target network
// Save the deployed address
```

## Configuration

### 1. Environment Setup

Copy and configure `.env`:
```bash
cp .env.example .env
```

### 2. Required Variables

Edit `.env` with your values:

```bash
# Network Configuration
ETH_HTTPS_URL=https://your-rpc-endpoint.com/
ETH_WSS_URL=wss://your-rpc-endpoint.com/

# Bot Configuration
BOT_ADDRESS=0xYourDeployedSandoooContract
PRIVATE_KEY=your_private_key_here

# Flashbots (optional for testnet)
FLASHBOTS_ENABLED=true
FLASHBOTS_IDENTITY_KEY=optional_separate_key

# Strategy Parameters
MIN_PROFIT_ETH=0.01
MAX_POSITION_SIZE=10.0
GAS_PRICE_MULTIPLIER=1.2

# Safety
DEBUG=true  # Set to false for production
```

### 3. Testnet Configuration (Holesky)

For testing on Holesky testnet:
```bash
ETH_HTTPS_URL=https://tame-skilled-card.ethereum-hoodi.quiknode.pro/ba7e601c8f1fd4ccf79167eb23e3def2c01a7a5e/
ETH_WSS_URL=wss://tame-skilled-card.ethereum-hoodi.quiknode.pro/ba7e601c8f1fd4ccf79167eb23e3def2c01a7a5e/
DEBUG=true
FLASHBOTS_ENABLED=false  # Flashbots not available on testnet
```

## Building

### Development Build
```bash
cargo build
```

### Production Build (Optimized)
```bash
cargo build --release
```

Binary location: `target/release/mev-sandwich-bot`

## Testing

### 1. Dry Run (Simulation Only)
```bash
# Set DEBUG=true in .env
DEBUG=true cargo run
```

This will:
- Connect to RPC endpoints
- Monitor mempool
- Detect opportunities
- Simulate sandwiches
- **NOT submit real transactions**

### 2. Monitor Output
```
🥪 Sandwich strategy started
✓ Block stream started
✓ Pending transaction stream started
✓ Sandwich strategy engine started

====================================
🎯 Bot is now monitoring for opportunities!
====================================
```

### 3. Expected Log Output

When opportunities are detected:
```
Potential opportunity #1: 0xabc...
🔬 Simulating sandwich attack
  Step 1: Frontrun with 1000000000000000000 tokens
  Step 2: Victim transaction
  Step 3: Backrun with 997000000000000000 tokens
  Profit: 50000000000000000 tokens
💰 Profitable sandwich found! Profit: 0.05 ETH
📦 Submitting bundle with 3 transactions for block 12345
✓ Bundle submitted successfully
✅ Sandwich executed! Total profitable: 1
```

### 4. Testnet Validation Checklist

Before mainnet deployment:
- [ ] Bot connects to RPC successfully
- [ ] Block stream receives new blocks
- [ ] Pending transactions are monitored
- [ ] Uniswap V2 swaps are detected
- [ ] Simulations run without errors
- [ ] Bundle construction works
- [ ] No crashes after 24h runtime

## Production Deployment

### 1. Pre-Deployment Checklist

**Critical Safety Checks:**
- [ ] Sandooo.sol contract deployed and verified
- [ ] BOT_ADDRESS matches deployed contract
- [ ] PRIVATE_KEY has sufficient ETH (gas + capital)
- [ ] MIN_PROFIT_ETH set appropriately (recommend 0.05+)
- [ ] Flashbots relay configured correctly
- [ ] DEBUG=false in production .env
- [ ] Tested on testnet for 24+ hours
- [ ] Monitoring/alerting configured

### 2. Capital Management

**Recommended Starting Capital:**
- Minimum: 1 ETH (for gas + small positions)
- Recommended: 5-10 ETH (for competitive opportunities)
- Maximum position size: Set MAX_POSITION_SIZE conservatively

**Risk Management:**
- Start with small MIN_PROFIT_ETH (0.05 ETH)
- Monitor first 100 transactions closely
- Gradually increase position sizes
- Keep emergency stop mechanism ready

### 3. Running in Production

**Using systemd (recommended):**

Create `/etc/systemd/system/mev-bot.service`:
```ini
[Unit]
Description=MEV Sandwich Bot
After=network.target

[Service]
Type=simple
User=your-user
WorkingDirectory=/path/to/mev-build
ExecStart=/path/to/mev-build/target/release/mev-sandwich-bot
Restart=always
RestartSec=10

[Install]
WantedBy=multi-user.target
```

Start the service:
```bash
sudo systemctl enable mev-bot
sudo systemctl start mev-bot
sudo journalctl -u mev-bot -f  # View logs
```

**Using screen (alternative):**
```bash
screen -S mev-bot
cd /path/to/mev-build
./target/release/mev-sandwich-bot
# Ctrl+A, D to detach
```

### 4. Monitoring

**Key Metrics to Track:**
- Opportunities detected per hour
- Profitable opportunities (%)
- Successful bundle submissions
- Average profit per sandwich
- Gas costs vs profits
- Failed simulations
- RPC connection stability

**Log Analysis:**
```bash
# Count opportunities
grep "Potential opportunity" logs.txt | wc -l

# Count profitable
grep "Profitable sandwich found" logs.txt | wc -l

# Sum profits
grep "Profit:" logs.txt | awk '{sum+=$NF} END {print sum}'
```

## Troubleshooting

### Common Issues

**1. "No WebSocket connection"**
- Check WSS_URL is set correctly
- Verify WebSocket endpoint is accessible
- Test: `wscat -c wss://your-endpoint`

**2. "Bundle submission failed"**
- Verify FLASHBOTS_ENABLED=true
- Check Flashbots relay URL for your chain
- Ensure wallet has ETH for gas

**3. "Transaction simulation failed"**
- Victim transaction may be invalid
- Insufficient liquidity in pool
- Slippage too high
- Normal - bot will skip and continue

**4. "Profit below minimum"**
- Adjust MIN_PROFIT_ETH lower (carefully)
- Increase MAX_POSITION_SIZE
- Check gas price settings
- Market may have low volatility

**5. High CPU/Memory Usage**
- Normal for mempool monitoring
- Reduce if needed by filtering more aggressively
- Consider upgrading server specs

### Performance Optimization

**1. RPC Latency**
- Use geographically close RPC
- Consider dedicated node
- QuickNode/Alchemy premium tiers

**2. Simulation Speed**
- Already optimized with REVM
- Profile with `cargo flamegraph` if needed

**3. Bundle Success Rate**
- Increase GAS_PRICE_MULTIPLIER
- Submit to multiple relays
- Optimize transaction ordering

## Security Considerations

### 1. Private Key Management
- Never commit .env to git
- Use hardware wallet for large amounts
- Rotate keys periodically
- Consider multi-sig for contract ownership

### 2. Smart Contract Security
- Sandooo.sol audited (reference implementation)
- Verify deployment on Etherscan
- Test withdrawal functions
- Set appropriate access controls

### 3. Operational Security
- Run on dedicated server
- Firewall RPC endpoints
- Monitor for unusual activity
- Keep dependencies updated

## Maintenance

### Regular Tasks
- Monitor logs daily
- Check profitability weekly
- Update dependencies monthly
- Backup configuration
- Review and optimize parameters

### Updates
```bash
git pull
cargo build --release
sudo systemctl restart mev-bot
```

## Support and Resources

### Documentation
- README.md - Project overview
- IMPLEMENTATION-STATUS.md - Technical details
- contracts/Sandooo.sol - Smart contract

### References
- Flashbots: https://docs.flashbots.net
- Uniswap V2: https://docs.uniswap.org/protocol/V2
- REVM: https://github.com/bluealloy/revm

### Community
- Report issues: GitHub Issues
- Discussions: GitHub Discussions

## Legal Disclaimer

This software is for educational and research purposes. MEV extraction may be subject to regulations in your jurisdiction. Users are responsible for:
- Compliance with local laws
- Tax obligations
- Risk management
- Ethical considerations

Use at your own risk. No warranty provided.

---

**Ready to Trade:** All systems operational. Good luck! 🚀

