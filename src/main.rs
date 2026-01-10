// Multi-Chain MEV Bot - Main Entry Point
// Framework Version: 0.1.0
//
// Production-grade multi-chain MEV extraction framework for profitable trading.
// Supports three operating modes:
// 1. Ethereum-only: Backward compatible with original sandwich bot
// 2. Solana-only: State-based MEV strategies on Solana
// 3. Multi-chain: Concurrent execution across both chains
//
// Configuration is loaded from .env file. See .env.example for all options.
//
// FRAMEWORK STATUS: Architecture complete, strategy implementation required.
// To begin profitable trading:
// - Implement strategy logic (copy from solidquant/sandooo or build custom)
// - Test thoroughly on testnet
// - Deploy to production with appropriate capital
// - Monitor and optimize for maximum profitability
//
// See claude/MULTI-CHAIN-IMPLEMENTATION.md for complete implementation guidance.

use anyhow::{Result, Context, bail};
use log::{info, warn, error};
use std::sync::Arc;

// Import common utilities
use mev_sandwich_bot::common::utils::setup_logger;

// Import orchestrator for multi-chain mode
use mev_sandwich_bot::orchestrator::MEVOrchestrator;

// Import chain-specific modules
use mev_sandwich_bot::ethereum::EthereumConfig;
use mev_sandwich_bot::solana::SolanaConfig;

/// Operating mode for the bot
///
/// Determines which blockchain(s) the bot will operate on and which
/// strategies will be active.
#[derive(Debug, Clone, Copy, PartialEq)]
enum BotMode {
    /// Ethereum-only mode: Runs only Ethereum strategies (sandwich, arbitrage)
    /// This is the backward-compatible mode from v1.0
    EthereumOnly,

    /// Solana-only mode: Runs only Solana strategies (arbitrage, liquidations)
    SolanaOnly,

    /// Multi-chain mode: Runs all strategies concurrently across both chains
    /// with dynamic capital allocation
    MultiChain,
}

impl BotMode {
    /// Load bot mode from BOT_MODE environment variable
    ///
    /// Accepts: "ethereum", "eth", "solana", "sol", "multi", "multichain", "both"
    /// Defaults to "ethereum" if not set or invalid
    ///
    /// # Returns
    /// The selected BotMode
    fn from_env() -> Self {
        let mode = std::env::var("BOT_MODE")
            .unwrap_or_else(|_| "ethereum".to_string())
            .to_lowercase();

        match mode.as_str() {
            "ethereum" | "eth" => Self::EthereumOnly,
            "solana" | "sol" => Self::SolanaOnly,
            "multi" | "multichain" | "both" => Self::MultiChain,
            _ => {
                warn!("Unknown BOT_MODE '{}', defaulting to ethereum-only", mode);
                Self::EthereumOnly
            }
        }
    }
}

/// Main entry point for the MEV bot
///
/// This function:
/// 1. Loads environment variables from .env file
/// 2. Sets up colored logging
/// 3. Determines operating mode from BOT_MODE env var
/// 4. Prints startup banner
/// 5. Runs the bot in the selected mode
///
/// # Returns
/// - `Ok(())` if the bot exits cleanly (rare - usually runs indefinitely)
/// - `Err` if setup fails or a critical error occurs
///
/// # Environment Variables Required
/// See .env.example for complete list. Key variables:
/// - `BOT_MODE`: Operating mode (ethereum/solana/multi)
/// - `DEBUG`: Set to "true" for simulation mode (no real transactions)
/// - `ETH_HTTPS_URL`, `ETH_WSS_URL`: Ethereum RPC endpoints
/// - `SOLANA_RPC_URL`: Solana RPC endpoint
/// - `BOT_ADDRESS`: Deployed contract address (Ethereum)
/// - `PRIVATE_KEY`: Wallet private key for signing
///
/// # Panics
/// Will panic if logger setup fails (should never happen in practice)
#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables from .env file
    dotenv::dotenv().ok();

    // Setup colored logging
    setup_logger().context("Failed to setup logger")?;

    // Determine operating mode
    let mode = BotMode::from_env();

    // Print banner
    print_banner(mode);

    // Run in selected mode
    match mode {
        BotMode::EthereumOnly => run_ethereum_only().await,
        BotMode::SolanaOnly => run_solana_only().await,
        BotMode::MultiChain => run_multi_chain().await,
    }
}

/// Print startup banner
fn print_banner(mode: BotMode) {
    info!("╔════════════════════════════════════════════════════════════╗");
    info!("║        Multi-Chain MEV Extraction Framework               ║");
    info!("║                                                            ║");

    match mode {
        BotMode::EthereumOnly => {
            info!("║  Mode: ETHEREUM ONLY                                       ║");
            info!("║  Strategies: Sandwich, Arbitrage                           ║");
        },
        BotMode::SolanaOnly => {
            info!("║  Mode: SOLANA ONLY                                         ║");
            info!("║  Strategies: Arbitrage, Liquidations, Back-running         ║");
        },
        BotMode::MultiChain => {
            info!("║  Mode: MULTI-CHAIN (Ethereum + Solana)                     ║");
            info!("║  Concurrent execution across both chains                   ║");
        },
    }

    info!("╚════════════════════════════════════════════════════════════╝");
    info!("");
}

/// Run the bot in Ethereum-only mode (backward compatible with v1.0)
///
/// This mode monitors the Ethereum mempool for sandwich opportunities and
/// submits bundles to Flashbots and other builders.
///
/// # What This Does
/// 1. Loads Ethereum configuration from environment variables
/// 2. Connects to Ethereum node (HTTP + WebSocket)
/// 3. Validates chain ID and connection
/// 4. Spawns concurrent tasks:
///    - Block stream: Monitors new blocks
///    - Pending transaction stream: Monitors mempool
///    - Sandwich strategy: Detects and executes opportunities
/// 5. Runs indefinitely until error or manual stop
///
/// # Configuration Required
/// - `ETH_HTTPS_URL` or `HTTPS_URL`: HTTP RPC endpoint
/// - `ETH_WSS_URL` or `WSS_URL`: WebSocket endpoint (required for mempool)
/// - `BOT_ADDRESS`: Deployed Sandooo.sol contract address
/// - `PRIVATE_KEY`: Wallet private key for signing transactions
/// - `FLASHBOTS_ENABLED`: Enable Flashbots bundle submission (default: true)
///
/// # Returns
/// - `Ok(())` if all tasks complete (should never happen in normal operation)
/// - `Err` if setup fails or connection is lost
///
/// # Implementation Status
/// ⚠️ FRAMEWORK STUB: The sandwich strategy logic is a placeholder.
/// You need to implement the actual strategy by copying from solidquant/sandooo
/// or building from scratch. See claude/STEP-BY-STEP-GUIDE.md Section 4.
///
/// # Example
/// ```bash
/// # Set mode in .env
/// BOT_MODE=ethereum
/// DEBUG=true  # Start in simulation mode
/// cargo run
/// ```
async fn run_ethereum_only() -> Result<()> {
    info!("🔷 Starting Ethereum-Only Mode");
    info!("====================================\n");

    // Load Ethereum configuration
    let config = EthereumConfig::from_env()?;

    info!("Configuration:");
    info!("  HTTPS URL: {}", config.https_url);
    info!("  WSS URL: {}", config.wss_url);
    info!("  Flashbots: {}", if config.flashbots_enabled { "Enabled" } else { "Disabled" });
    info!("====================================\n");

    // Connect to Ethereum node
    info!("Connecting to Ethereum node...");
    let provider = mev_sandwich_bot::ethereum::common::EthereumProvider::new(&config).await?;

    // Validate chain ID
    let chain_id = provider.validate_chain_id().await?;
    let chain_name = EthereumConfig { chain_id, ..config.clone() }.validate_chain()?;
    info!("✓ Connected to {}", chain_name);

    // Get current block
    let block_number = provider.http.get_block_number().await?;
    info!("✓ Current block: {}", block_number);

    // Check if we have WebSocket for mempool monitoring
    if provider.ws.is_none() {
        warn!("⚠️  No WebSocket connection - mempool monitoring disabled");
        warn!("⚠️  Sandwich strategy requires WSS_URL to be set");
    }

    info!("");
    info!("Starting Ethereum strategies...");

    // For backward compatibility, use the original sandwich bot implementation
    // (This would integrate with existing common/streams.rs and sandwich/strategy.rs)

    use ethers::providers::{Provider, Ws, Middleware};
    use tokio::sync::broadcast;
    use tokio::task::JoinSet;
    use mev_sandwich_bot::common::streams::{stream_new_blocks, stream_pending_transactions, Event};
    use mev_sandwich_bot::sandwich::strategy::run_sandwich_strategy;

    // Recreate WebSocket provider for backward compatibility
    let ws = Ws::connect(&config.wss_url).await?;
    let eth_ws_provider = Arc::new(Provider::new(ws));

    // Create HTTP provider for simulations
    let eth_http_provider = Arc::new(Provider::try_from(&config.https_url)?);

    // Create Flashbots bundle builder
    use ethers::signers::{LocalWallet, Signer};
    use mev_sandwich_bot::common::execution::BundleBuilder;

    let wallet: LocalWallet = config.private_key
        .as_ref()
        .context("PRIVATE_KEY not set")?
        .parse()?;

    // Use same wallet as identity key if not specified
    let identity_key: LocalWallet = std::env::var("FLASHBOTS_IDENTITY_KEY")
        .ok()
        .and_then(|k| k.parse().ok())
        .unwrap_or_else(|| wallet.clone());

    let flashbots_enabled = config.flashbots_enabled;

    let bundle_builder = Arc::new(
        BundleBuilder::new(
            eth_http_provider.clone(),
            wallet.clone(),
            identity_key,
            flashbots_enabled,
            chain_id,
        ).await?
    );

    // Parse bot address
    let bot_address: ethers::types::Address = config.bot_address
        .context("BOT_ADDRESS not set")?;

    let (event_sender, event_receiver) = broadcast::channel(512);
    let mut set = JoinSet::new();

    set.spawn(stream_new_blocks(eth_ws_provider.clone(), event_sender.clone()));
    info!("✓ Block stream started");

    set.spawn(stream_pending_transactions(eth_ws_provider.clone(), event_sender.clone()));
    info!("✓ Pending transaction stream started");

    set.spawn(run_sandwich_strategy(
        eth_ws_provider.clone(),
        eth_http_provider.clone(),
        bundle_builder,
        bot_address,
        event_receiver
    ));
    info!("✓ Sandwich strategy engine started\n");

    info!("====================================");
    info!("🎯 Bot is now monitoring for opportunities!");
    info!("====================================\n");

    // Wait for any task to complete
    while let Some(res) = set.join_next().await {
        match res {
            Ok(_) => info!("Task completed"),
            Err(e) => error!("Task error: {:?}", e),
        }
    }

    Ok(())
}

/// Run Solana-only mode
async fn run_solana_only() -> Result<()> {
    info!("🟣 Starting Solana-Only Mode");
    info!("====================================\n");

    // Load Solana configuration
    let config = SolanaConfig::from_env()?;

    info!("Configuration:");
    info!("  RPC URL: {}", config.rpc_url);
    info!("  Cluster: {:?}", config.cluster);
    info!("  Commitment: {}", config.commitment);
    info!("====================================\n");

    // Validate cluster
    let cluster_name = config.validate_cluster()?;
    info!("✓ Connecting to {}", cluster_name);

    // Get total capital for Solana
    let total_capital = std::env::var("TOTAL_CAPITAL_SOL")
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(10.0); // Default 10 SOL

    info!("💰 Total capital allocated: {:.2} SOL\n", total_capital);

    // Run Solana strategies with simplified orchestrator
    use mev_sandwich_bot::solana::{ArbitrageStrategy, LiquidationStrategy};

    info!("Starting Solana strategies...");

    let arb_strategy = ArbitrageStrategy::new(config.clone());
    let liq_strategy = LiquidationStrategy::new(config.clone());

    // Allocate capital (60% arbitrage, 40% liquidations)
    let arb_capital = total_capital * 0.6;
    let liq_capital = total_capital * 0.4;

    info!("  Arbitrage: {:.2} SOL (60%)", arb_capital);
    info!("  Liquidations: {:.2} SOL (40%)\n", liq_capital);

    // Spawn concurrent tasks
    let arb_handle = tokio::spawn(async move {
        arb_strategy.run(arb_capital).await
    });

    let liq_handle = tokio::spawn(async move {
        liq_strategy.run(liq_capital).await
    });

    info!("====================================");
    info!("🎯 Bot is now monitoring Solana!");
    info!("====================================\n");

    // Wait for both strategies
    tokio::select! {
        res = arb_handle => {
            error!("Arbitrage strategy exited: {:?}", res);
        }
        res = liq_handle => {
            error!("Liquidation strategy exited: {:?}", res);
        }
    }

    Ok(())
}

/// Run multi-chain mode (both Ethereum and Solana concurrently)
async fn run_multi_chain() -> Result<()> {
    info!("🔷🟣 Starting Multi-Chain Mode");
    info!("====================================\n");

    // Load configurations for both chains
    let eth_config = EthereumConfig::from_env()?;
    let sol_config = SolanaConfig::from_env()?;

    info!("Ethereum Configuration:");
    info!("  HTTPS URL: {}", eth_config.https_url);
    info!("  WSS URL: {}", eth_config.wss_url);

    info!("\nSolana Configuration:");
    info!("  RPC URL: {}", sol_config.rpc_url);
    info!("  Cluster: {:?}", sol_config.cluster);

    info!("====================================\n");

    // Validate Ethereum connection
    info!("Validating Ethereum connection...");
    let eth_provider = mev_sandwich_bot::ethereum::common::EthereumProvider::new(&eth_config).await?;
    let eth_chain_id = eth_provider.validate_chain_id().await?;
    let eth_chain_name = EthereumConfig { chain_id: eth_chain_id, ..eth_config.clone() }.validate_chain()?;
    info!("✓ Connected to {}", eth_chain_name);

    // Validate Solana connection
    info!("Validating Solana connection...");
    let sol_cluster_name = sol_config.validate_cluster()?;
    info!("✓ Connected to {}\n", sol_cluster_name);

    // Get total capital
    let total_capital_eth = std::env::var("TOTAL_CAPITAL_ETH")
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(5.0); // Default 5 ETH equivalent

    info!("💰 Total capital: {:.2} ETH (multi-chain equivalent)\n", total_capital_eth);

    // Create and run orchestrator
    info!("Starting Multi-Chain Orchestrator...");
    let orchestrator = MEVOrchestrator::new(total_capital_eth);

    info!("✓ Orchestrator initialized");
    info!("✓ Dynamic capital allocation enabled");
    info!("✓ Market condition monitoring enabled\n");

    info!("====================================");
    info!("🎯 Multi-Chain MEV Bot Running!");
    info!("====================================\n");

    // Run orchestrator (this runs all strategies concurrently)
    orchestrator.run().await?;

    Ok(())
}
