use anyhow::Result;
use ethers::providers::{Provider, Ws};
use log::info;
use std::sync::Arc;
use tokio::sync::broadcast::{self, Sender};
use tokio::task::JoinSet;

// Import our modules
use mev_sandwich_bot::common::constants::Env;
use mev_sandwich_bot::common::streams::{stream_new_blocks, stream_pending_transactions, Event};
use mev_sandwich_bot::common::utils::setup_logger;
use mev_sandwich_bot::sandwich::strategy::run_sandwich_strategy;

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables from .env file
    dotenv::dotenv().ok();

    // Setup colored logging
    setup_logger().unwrap();

    info!("🚀 Starting MEV Sandwich Bot");
    info!("====================================");

    // Load environment configuration
    let env = Env::new();

    info!("Configuration:");
    info!("  WSS URL: {}", env.wss_url);
    info!("  Debug Mode: {}", env.debug);
    info!("  Bot Address: {}", env.bot_address);
    info!("====================================\n");

    // Connect to Ethereum node via WebSocket
    info!("Connecting to Ethereum node...");
    let ws = Ws::connect(env.wss_url.clone()).await?;
    let provider = Arc::new(Provider::new(ws));

    // Verify connection
    let block_number = provider.get_block_number().await?;
    info!("✓ Connected! Current block: {}\n", block_number);

    // Create broadcast channel for events
    // Buffer size of 512 events
    let (event_sender, _): (Sender<Event>, _) = broadcast::channel(512);

    // Create JoinSet to manage async tasks
    let mut set = JoinSet::new();

    info!("Starting event streams...");

    // Spawn task to stream new blocks
    set.spawn(stream_new_blocks(provider.clone(), event_sender.clone()));
    info!("✓ Block stream started");

    // Spawn task to stream pending transactions
    set.spawn(stream_pending_transactions(
        provider.clone(),
        event_sender.clone(),
    ));
    info!("✓ Pending transaction stream started");

    // Spawn main sandwich strategy task
    set.spawn(run_sandwich_strategy(
        provider.clone(),
        event_sender.clone(),
    ));
    info!("✓ Sandwich strategy engine started\n");

    info!("====================================");
    info!("🎯 Bot is now monitoring for opportunities!");
    info!("====================================\n");

    // Wait for any task to complete (they should run forever)
    while let Some(res) = set.join_next().await {
        match res {
            Ok(_) => info!("Task completed"),
            Err(e) => info!("Task error: {:?}", e),
        }
    }

    Ok(())
}
