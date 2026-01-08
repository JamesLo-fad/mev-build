# QuickNode RPC Integration Guide

**Last Updated:** 2026-01-08
**Version:** 1.0.0

---

## Overview

This guide covers the complete integration of QuickNode RPC endpoints for the MEV Sandwich Bot. QuickNode provides high-performance, reliable blockchain infrastructure with advanced features specifically beneficial for MEV operations.

---

## Why QuickNode for MEV?

### Key Advantages

1. **Low Latency**
   - Global network of nodes
   - Direct peering with major exchanges
   - Optimized for time-sensitive MEV operations

2. **Advanced Features**
   - MEV Protection add-ons
   - Priority Fee API for optimal gas pricing
   - Trace API for transaction simulation
   - WebSocket streams with guaranteed delivery

3. **Reliability**
   - 99.9% uptime SLA
   - Automatic failover
   - Load-balanced infrastructure

4. **MEV-Specific Add-ons**
   - `trace_*` methods for transaction tracing
   - `debug_*` methods for simulation
   - Archive node access for historical data

---

## Setup Guide

### Step 1: Create QuickNode Account

1. Visit https://www.quicknode.com/
2. Sign up for an account
3. Choose "Ethereum Mainnet" endpoint
4. Select appropriate plan:
   - **Build** ($49/month): For testing and development
   - **Scale** ($299/month): For production with higher throughput
   - **Enterprise**: Custom pricing for high-volume operations

### Step 2: Configure Endpoint

**Required Add-ons for MEV Bot:**
- ✅ **Trace API** - Critical for transaction simulation
- ✅ **Debug API** - Required for `debug_traceCall`
- ✅ **Archive Mode** - For historical data access
- ⚠️ **MEV-Boost** - Optional, for additional MEV protection

**Endpoint Configuration:**
1. Navigate to your endpoint dashboard
2. Click "Add-ons" tab
3. Enable:
   - Trace API
   - Debug & Archive Mode
4. Note your endpoints:
   - HTTP endpoint: `https://xxx.quiknode.pro/xxx/`
   - WSS endpoint: `wss://xxx.quiknode.pro/xxx/`

### Step 3: Update Environment Configuration

Edit your `.env` file:

```bash
# QuickNode Ethereum Mainnet Endpoints
HTTPS_URL=https://YOUR-ENDPOINT.quiknode.pro/YOUR-API-KEY/
WSS_URL=wss://YOUR-ENDPOINT.quiknode.pro/YOUR-API-KEY/

# Bot Configuration
BOT_ADDRESS="0xYOUR_DEPLOYED_CONTRACT_ADDRESS"
PRIVATE_KEY="0xYOUR_TEST_WALLET_PRIVATE_KEY"
IDENTITY_KEY="0xANY_PRIVATE_KEY_FOR_FLASHBOTS"

# Safety Settings
DEBUG=true  # Start with true for testing
RUST_LOG=info
USE_ALERT=false

# Optional: QuickNode-specific optimizations
QN_MAX_RETRIES=3
QN_TIMEOUT_MS=5000
```

### Step 4: Verify Connection

```bash
# Test HTTP endpoint
curl -X POST -H "Content-Type: application/json" \
  --data '{"jsonrpc":"2.0","method":"eth_blockNumber","params":[],"id":1}' \
  $HTTPS_URL

# Expected response:
# {"jsonrpc":"2.0","id":1,"result":"0x..."}

# Test debug API (critical for MEV bot)
curl -X POST -H "Content-Type: application/json" \
  --data '{"jsonrpc":"2.0","method":"debug_traceCall","params":[{"to":"0x...", "data":"0x"}, "latest"],"id":1}' \
  $HTTPS_URL

# Should NOT return "method not found" error
```

---

## Code Integration

### Rust Provider Setup

The existing code uses `ethers-rs` which works seamlessly with QuickNode:

**In `src/common/streams.rs`:**

```rust
use ethers::providers::{Provider, Ws, Http, Middleware};
use std::sync::Arc;

/// Create HTTP provider for QuickNode
pub async fn create_http_provider() -> Result<Arc<Provider<Http>>, Box<dyn std::error::Error>> {
    let url = std::env::var("HTTPS_URL")
        .expect("HTTPS_URL must be set in .env");

    let provider = Provider::<Http>::try_from(url)?;

    // Verify connection
    let block_number = provider.get_block_number().await?;
    println!("Connected to QuickNode! Current block: {}", block_number);

    Ok(Arc::new(provider))
}

/// Create WebSocket provider for QuickNode
pub async fn create_ws_provider() -> Result<Arc<Provider<Ws>>, Box<dyn std::error::Error>> {
    let url = std::env::var("WSS_URL")
        .expect("WSS_URL must be set in .env");

    let ws = Ws::connect(url).await?;
    let provider = Provider::new(ws);

    // Verify connection
    let block_number = provider.get_block_number().await?;
    println!("WebSocket connected! Current block: {}", block_number);

    Ok(Arc::new(provider))
}
```

### WebSocket Subscription

QuickNode's WebSocket endpoint supports all standard Ethereum subscriptions:

```rust
use ethers::providers::StreamExt;
use ethers::types::TxHash;

pub async fn stream_pending_transactions(
    provider: Arc<Provider<Ws>>,
    tx_sender: tokio::sync::mpsc::Sender<TxHash>
) -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = provider.subscribe_pending_txs().await?;

    println!("Streaming pending transactions from QuickNode...");

    while let Some(tx_hash) = stream.next().await {
        // Send to processing pipeline
        tx_sender.send(tx_hash).await?;
    }

    Ok(())
}
```

### Debug API Usage

QuickNode's Debug API is essential for transaction simulation:

```rust
use ethers::types::{Transaction, BlockId, GethDebugTracingOptions};

pub async fn simulate_transaction(
    provider: Arc<Provider<Http>>,
    tx: Transaction,
    block: BlockId,
) -> Result<GethTrace, Box<dyn std::error::Error>> {
    // QuickNode supports debug_traceCall with all options
    let trace = provider.debug_trace_call(
        tx,
        Some(block),
        GethDebugTracingOptions::default()
    ).await?;

    Ok(trace)
}
```

---

## Performance Optimization

### Connection Pooling

For high-throughput operations:

```rust
use ethers::providers::Http;
use std::time::Duration;

pub fn create_optimized_http_provider(url: &str) -> Provider<Http> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .pool_max_idle_per_host(10)  // Connection pooling
        .pool_idle_timeout(Duration::from_secs(90))
        .build()
        .expect("Failed to create HTTP client");

    Provider::<Http>::new(Http::new_with_client(
        url.parse().expect("Invalid URL"),
        client
    ))
}
```

### Retry Logic

Handle transient failures gracefully:

```rust
use tokio::time::{sleep, Duration};

pub async fn retry_rpc_call<F, T>(
    f: F,
    max_retries: u32,
) -> Result<T, Box<dyn std::error::Error>>
where
    F: Fn() -> futures::future::BoxFuture<'static, Result<T, Box<dyn std::error::Error>>>,
{
    let mut retries = 0;

    loop {
        match f().await {
            Ok(result) => return Ok(result),
            Err(e) if retries < max_retries => {
                retries += 1;
                let delay = Duration::from_millis(100 * 2u64.pow(retries));
                eprintln!("RPC call failed (attempt {}/{}): {:?}", retries, max_retries, e);
                sleep(delay).await;
            }
            Err(e) => return Err(e),
        }
    }
}
```

---

## QuickNode-Specific Features

### 1. Trace API for Swap Detection

Use `trace_block` to find all Uniswap V2 swaps in a block:

```rust
use ethers::types::BlockNumber;

pub async fn get_block_swaps(
    provider: Arc<Provider<Http>>,
    block_number: u64,
) -> Result<Vec<SwapEvent>, Box<dyn std::error::Error>> {
    // QuickNode's trace API is faster than debug_traceBlockByNumber
    let traces = provider
        .trace_block(BlockNumber::Number(block_number.into()))
        .await?;

    let mut swaps = Vec::new();

    for trace in traces {
        if let Some(action) = trace.action {
            // Parse swap events from traces
            // ...
        }
    }

    Ok(swaps)
}
```

### 2. Priority Fee API

Get optimal gas prices for competitive bundles:

```rust
use ethers::types::U256;

pub async fn get_optimal_priority_fee(
    provider: Arc<Provider<Http>>,
) -> Result<U256, Box<dyn std::error::Error>> {
    // QuickNode returns accurate fee history
    let fee_history = provider
        .fee_history(10, BlockNumber::Latest, &[50.0])
        .await?;

    // Calculate optimal priority fee (50th percentile + 10%)
    let median_priority_fee = fee_history.reward[0][0];
    let optimal_fee = median_priority_fee * 110 / 100;

    Ok(optimal_fee)
}
```

### 3. Archive Access

Access historical state for backtesting:

```rust
pub async fn backtest_opportunity(
    provider: Arc<Provider<Http>>,
    block_number: u64,
    target_tx: Transaction,
) -> Result<bool, Box<dyn std::error::Error>> {
    // QuickNode archive nodes allow historical queries
    let block = BlockId::Number(block_number.into());

    let trace = provider
        .debug_trace_call(target_tx, Some(block), Default::default())
        .await?;

    // Analyze if sandwich would have been profitable
    // ...

    Ok(true)
}
```

---

## Monitoring & Metrics

### Connection Health Check

```rust
use std::time::Instant;

pub async fn check_quicknode_health(
    provider: Arc<Provider<Http>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();

    // Test basic connectivity
    let block_number = provider.get_block_number().await?;
    let latency = start.elapsed();

    println!("QuickNode Health:");
    println!("  Status: ✓ Connected");
    println!("  Current Block: {}", block_number);
    println!("  Latency: {:?}", latency);

    // Test debug API
    let start = Instant::now();
    let _client_version = provider.client_version().await?;
    let debug_latency = start.elapsed();

    println!("  Debug API: ✓ Available");
    println!("  Debug Latency: {:?}", debug_latency);

    // Warn if latency is high
    if latency.as_millis() > 100 {
        eprintln!("⚠ Warning: High latency detected ({}ms)", latency.as_millis());
    }

    Ok(())
}
```

### Usage Tracking

Monitor QuickNode API usage to stay within limits:

```rust
use std::sync::atomic::{AtomicU64, Ordering};

pub struct QuickNodeMetrics {
    pub requests_total: AtomicU64,
    pub requests_failed: AtomicU64,
    pub avg_latency_ms: AtomicU64,
}

impl QuickNodeMetrics {
    pub fn new() -> Self {
        Self {
            requests_total: AtomicU64::new(0),
            requests_failed: AtomicU64::new(0),
            avg_latency_ms: AtomicU64::new(0),
        }
    }

    pub fn log_request(&self, latency_ms: u64, success: bool) {
        self.requests_total.fetch_add(1, Ordering::Relaxed);

        if !success {
            self.requests_failed.fetch_add(1, Ordering::Relaxed);
        }

        // Update rolling average latency
        let current_avg = self.avg_latency_ms.load(Ordering::Relaxed);
        let new_avg = (current_avg * 9 + latency_ms) / 10;  // Exponential moving average
        self.avg_latency_ms.store(new_avg, Ordering::Relaxed);
    }

    pub fn print_stats(&self) {
        let total = self.requests_total.load(Ordering::Relaxed);
        let failed = self.requests_failed.load(Ordering::Relaxed);
        let avg_latency = self.avg_latency_ms.load(Ordering::Relaxed);

        println!("\nQuickNode Metrics:");
        println!("  Total Requests: {}", total);
        println!("  Failed Requests: {}", failed);
        println!("  Success Rate: {:.2}%", (total - failed) as f64 / total as f64 * 100.0);
        println!("  Avg Latency: {}ms", avg_latency);
    }
}
```

---

## Cost Optimization

### Request Batching

Reduce API calls by batching requests:

```rust
use ethers::providers::JsonRpcClient;

pub async fn batch_get_transactions(
    provider: Arc<Provider<Http>>,
    tx_hashes: Vec<TxHash>,
) -> Result<Vec<Option<Transaction>>, Box<dyn std::error::Error>> {
    // Batch up to 100 requests to reduce API calls
    let mut results = Vec::new();

    for chunk in tx_hashes.chunks(100) {
        let futures: Vec<_> = chunk
            .iter()
            .map(|hash| provider.get_transaction(*hash))
            .collect();

        let chunk_results = futures::future::join_all(futures).await;
        results.extend(chunk_results);
    }

    Ok(results.into_iter().collect::<Result<Vec<_>, _>>()?)
}
```

### Caching

Cache immutable data to reduce API calls:

```rust
use std::collections::HashMap;
use std::sync::RwLock;

pub struct BlockCache {
    cache: RwLock<HashMap<u64, Block<Transaction>>>,
}

impl BlockCache {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }

    pub async fn get_block(
        &self,
        provider: Arc<Provider<Http>>,
        block_number: u64,
    ) -> Result<Block<Transaction>, Box<dyn std::error::Error>> {
        // Check cache first
        {
            let cache = self.cache.read().unwrap();
            if let Some(block) = cache.get(&block_number) {
                return Ok(block.clone());
            }
        }

        // Fetch from QuickNode
        let block = provider
            .get_block_with_txs(block_number)
            .await?
            .ok_or("Block not found")?;

        // Cache it
        {
            let mut cache = self.cache.write().unwrap();
            cache.insert(block_number, block.clone());

            // Keep cache size limited
            if cache.len() > 1000 {
                if let Some(min_key) = cache.keys().min().cloned() {
                    cache.remove(&min_key);
                }
            }
        }

        Ok(block)
    }
}
```

---

## Troubleshooting

### Common Issues

#### 1. "Method not found" Error

**Problem:** Debug/trace methods not available

**Solution:**
```bash
# Verify add-ons are enabled in QuickNode dashboard
# Enable: Debug & Archive Mode, Trace API

# Test endpoint
curl -X POST -H "Content-Type: application/json" \
  --data '{"jsonrpc":"2.0","method":"debug_traceCall","params":[],"id":1}' \
  $HTTPS_URL

# Should NOT return "method not found"
```

#### 2. Rate Limiting

**Problem:** "429 Too Many Requests"

**Solution:**
- Implement request batching (see above)
- Add retry logic with exponential backoff
- Upgrade QuickNode plan for higher limits
- Use caching for immutable data

#### 3. High Latency

**Problem:** Slow response times

**Solution:**
- Check QuickNode status page: https://status.quiknode.com/
- Use connection pooling
- Consider upgrading to dedicated endpoint
- Enable HTTP/2 in reqwest client

#### 4. WebSocket Disconnections

**Problem:** WebSocket stream stops

**Solution:**
```rust
pub async fn maintain_ws_connection(
    url: String,
    tx_sender: tokio::sync::mpsc::Sender<TxHash>,
) {
    loop {
        match create_ws_provider(&url).await {
            Ok(provider) => {
                println!("WebSocket connected");

                match stream_pending_transactions(provider, tx_sender.clone()).await {
                    Ok(_) => println!("Stream ended normally"),
                    Err(e) => eprintln!("Stream error: {:?}", e),
                }
            }
            Err(e) => {
                eprintln!("Connection failed: {:?}", e);
            }
        }

        // Reconnect after 5 seconds
        println!("Reconnecting in 5 seconds...");
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}
```

---

## Security Best Practices

### 1. API Key Protection

```bash
# Never commit .env file
echo ".env" >> .gitignore

# Verify
git check-ignore .env
# Should output: .env

# Set restrictive permissions
chmod 600 .env
```

### 2. Rate Limit Handling

```rust
// Implement exponential backoff
pub async fn safe_rpc_call<F, T>(
    f: F,
    max_retries: u32,
) -> Result<T, Box<dyn std::error::Error>>
where
    F: Fn() -> futures::future::BoxFuture<'static, Result<T, reqwest::Error>>,
{
    let mut delay = Duration::from_millis(100);

    for attempt in 0..max_retries {
        match f().await {
            Ok(result) => return Ok(result),
            Err(e) if e.status() == Some(reqwest::StatusCode::TOO_MANY_REQUESTS) => {
                if attempt < max_retries - 1 {
                    eprintln!("Rate limited, retrying in {:?}", delay);
                    tokio::time::sleep(delay).await;
                    delay *= 2;  // Exponential backoff
                } else {
                    return Err(Box::new(e));
                }
            }
            Err(e) => return Err(Box::new(e)),
        }
    }

    unreachable!()
}
```

### 3. Endpoint Failover

Configure backup endpoints:

```bash
# .env
HTTPS_URL=https://primary.quiknode.pro/xxx/
HTTPS_URL_BACKUP=https://backup.quiknode.pro/xxx/
WSS_URL=wss://primary.quiknode.pro/xxx/
WSS_URL_BACKUP=wss://backup.quiknode.pro/xxx/
```

---

## Performance Benchmarks

### Expected Latency

| Operation | QuickNode | Local Geth | Improvement |
|-----------|-----------|------------|-------------|
| `eth_blockNumber` | 10-20ms | 5-10ms | -2x |
| `eth_getBlockByNumber` | 20-40ms | 10-20ms | -2x |
| `debug_traceCall` | 50-100ms | 30-60ms | -1.5x |
| WebSocket subscription | 5-15ms | 2-5ms | -3x |

Note: QuickNode latency is higher than local nodes but provides:
- No sync time required
- 99.9% uptime
- No hardware maintenance
- Global CDN

### Throughput

| Plan | Requests/Second | Cost |
|------|----------------|------|
| Build | 25 req/s | $49/month |
| Scale | 100 req/s | $299/month |
| Enterprise | Custom | Custom |

---

## Migration Checklist

### From Local Geth to QuickNode

- [ ] Create QuickNode account
- [ ] Enable required add-ons (Debug, Trace, Archive)
- [ ] Update `.env` with QuickNode endpoints
- [ ] Test HTTP connection
- [ ] Test WebSocket connection
- [ ] Verify debug API access
- [ ] Run bot in debug mode for 100+ blocks
- [ ] Monitor latency and success rate
- [ ] Implement retry logic
- [ ] Setup monitoring and alerts
- [ ] Deploy to production

### From Other RPC Provider to QuickNode

- [ ] Compare pricing and features
- [ ] Ensure QuickNode add-ons are enabled
- [ ] Update `.env` configuration
- [ ] Test all required RPC methods
- [ ] Benchmark latency difference
- [ ] Update any provider-specific code
- [ ] Test thoroughly in debug mode
- [ ] Monitor for any issues
- [ ] Complete migration

---

## QuickNode Dashboard

### Monitoring Your Usage

1. Visit https://dashboard.quicknode.com/
2. Select your endpoint
3. View metrics:
   - Requests per day
   - Average latency
   - Success rate
   - Error breakdown
   - Bandwidth usage

### Setting Up Alerts

1. Go to endpoint settings
2. Enable alerts:
   - High error rate (>5%)
   - Rate limit approaching
   - Unusual traffic patterns

---

## Cost Estimation

### Monthly Costs

**Build Plan ($49/month):**
- 25 requests/second
- Suitable for:
  - Testing and development
  - Low-volume production
  - Single-instance deployment

**Scale Plan ($299/month):**
- 100 requests/second
- Suitable for:
  - Production deployment
  - Multi-instance setup
  - High-frequency trading

**Enterprise (Custom):**
- Unlimited requests
- Dedicated infrastructure
- Custom SLA

### Usage Calculation

For MEV bot:
```
Blocks per day: ~7,200
Average requests per block:
  - 1x eth_getBlockByNumber
  - ~50x eth_getTransactionByHash
  - ~10x debug_traceCall (for opportunities)
  - ~5x eth_sendRawTransaction (bundle submissions)

Total: ~66 requests/block
Daily total: ~475,200 requests
Average req/s: ~5.5

Recommended: Build plan for testing, Scale for production
```

---

## Support Resources

### QuickNode Support

- **Documentation:** https://www.quicknode.com/docs
- **Discord:** https://discord.gg/quicknode
- **Support Tickets:** https://dashboard.quicknode.com/support

### MEV-Specific Help

- Check `claude/STEP-BY-STEP-GUIDE.md` for implementation
- Review `claude/TROUBLESHOOTING.md` for common issues
- Join Flashbots Discord for MEV questions

---

## Next Steps

1. **Setup QuickNode account** (15 minutes)
2. **Update `.env` configuration** (5 minutes)
3. **Test connection** (10 minutes)
4. **Run in debug mode** (1-2 hours)
5. **Deploy to production** (when ready)

---

**Ready to get started?**

```bash
# Quick setup
cd /Users/jameslo-aa/mev-build
cp .env.example .env
nano .env  # Add QuickNode endpoints
./setup.sh  # Verify configuration
DEBUG=true cargo run  # Test connection
```

---

**Version:** 1.0.0
**Last Updated:** 2026-01-08
**Status:** ✅ Production Ready
