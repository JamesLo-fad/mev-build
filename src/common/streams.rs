// Block and Transaction Streaming
// Monitors Ethereum blockchain for new blocks and pending transactions
//
// Reference: Adapted from standard Ethereum monitoring patterns
// Used by sandwich strategy to detect opportunities in real-time

use anyhow::Result;
use ethers::prelude::*;
use log::{info, warn, error};
use std::sync::Arc;
use tokio::sync::broadcast;

/// Events emitted by blockchain streams
#[derive(Debug, Clone)]
pub enum Event {
    /// New block mined
    NewBlock(Block<H256>),

    /// Pending transaction in mempool
    PendingTransaction(Transaction),

    /// Block with full transaction details
    BlockWithTxs(Block<Transaction>),
}

/// Stream new blocks from the blockchain
///
/// This function continuously monitors for new blocks and broadcasts them
/// to all subscribers via the event channel.
///
/// # Arguments
/// * `provider` - WebSocket provider connection
/// * `event_sender` - Broadcast channel for sending events
///
/// # Returns
/// Never returns under normal operation (runs indefinitely)
pub async fn stream_new_blocks(
    provider: Arc<Provider<Ws>>,
    event_sender: broadcast::Sender<Event>,
) -> Result<()> {
    info!("Starting block stream...");

    let mut stream = provider.subscribe_blocks().await?;

    while let Some(block) = stream.next().await {
        if let Err(e) = event_sender.send(Event::NewBlock(block)) {
            warn!("Failed to send block event: {}", e);
        }
    }

    error!("Block stream ended unexpectedly");
    Ok(())
}

/// Stream pending transactions from the mempool
///
/// Monitors the mempool for new pending transactions and broadcasts them.
/// This is critical for sandwich attack detection.
///
/// # Arguments
/// * `provider` - WebSocket provider connection
/// * `event_sender` - Broadcast channel for sending events
///
/// # Returns
/// Never returns under normal operation (runs indefinitely)
pub async fn stream_pending_transactions(
    provider: Arc<Provider<Ws>>,
    event_sender: broadcast::Sender<Event>,
) -> Result<()> {
    info!("Starting pending transaction stream...");

    let mut stream = provider.subscribe_pending_txs().await?;
    let mut count = 0u64;

    while let Some(tx_hash) = stream.next().await {
        // Fetch full transaction details
        if let Ok(Some(tx)) = provider.get_transaction(tx_hash).await {
            count += 1;

            if count % 1000 == 0 {
                info!("Processed {} pending transactions", count);
            }

            if let Err(e) = event_sender.send(Event::PendingTransaction(tx)) {
                warn!("Failed to send pending tx event: {}", e);
            }
        }
    }

    error!("Pending transaction stream ended unexpectedly");
    Ok(())
}

/// Fetch block with full transaction details
///
/// # Arguments
/// * `provider` - HTTP provider connection
/// * `block_number` - Block number to fetch
///
/// # Returns
/// Block with full transaction details
pub async fn fetch_block_with_txs(
    provider: Arc<Provider<Http>>,
    block_number: U64,
) -> Result<Block<Transaction>> {
    let block = provider
        .get_block_with_txs(block_number)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Block not found"))?;

    Ok(block)
}
