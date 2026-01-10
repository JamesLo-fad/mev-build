// Bundle Execution and Submission
// Handles transaction bundling and submission to Flashbots/builders
//
// Reference: Flashbots documentation and ethers-flashbots library
// Production-ready bundle submission with proper error handling

use anyhow::{Result, Context};
use ethers::prelude::*;
use ethers::types::transaction::eip2718::TypedTransaction;
use ethers_flashbots::{FlashbotsMiddleware, BundleRequest};
use log::{info, warn, error, debug};
use std::sync::Arc;
use url::Url;

use crate::common::constants::*;

/// Bundle builder for Flashbots submission
pub struct BundleBuilder {
    flashbots_client: Option<Arc<SignerMiddleware<FlashbotsMiddleware<Arc<Provider<Http>>, LocalWallet>, LocalWallet>>>,
    provider: Arc<Provider<Http>>,
    signer: LocalWallet,
    chain_id: u64,
}

impl BundleBuilder {
    /// Create new bundle builder with Flashbots support
    pub async fn new(
        provider: Arc<Provider<Http>>,
        signer: LocalWallet,
        identity_key: LocalWallet,
        flashbots_enabled: bool,
        chain_id: u64,
    ) -> Result<Self> {
        let flashbots_client = if flashbots_enabled {
            info!("Initializing Flashbots client...");

            // Get Flashbots relay URL for chain
            let relay_url = flashbots_relay_url(chain_id);
            info!("Using Flashbots relay: {}", relay_url);

            // Create Flashbots middleware
            let flashbots_middleware = FlashbotsMiddleware::new(
                provider.clone(),
                Url::parse(relay_url)?,
                identity_key,
            );

            // Wrap with signer
            let client = SignerMiddleware::new(flashbots_middleware, signer.clone());

            info!("✓ Flashbots client initialized");
            Some(Arc::new(client))
        } else {
            warn!("Flashbots disabled - bundles will not be submitted");
            None
        };

        Ok(Self {
            flashbots_client,
            provider,
            signer,
            chain_id,
        })
    }

    /// Submit bundle to Flashbots
    pub async fn submit_bundle(
        &self,
        transactions: Vec<Bytes>,
        target_block: U64,
    ) -> Result<Option<H256>> {
        if let Some(client) = &self.flashbots_client {
            info!("📦 Submitting bundle with {} transactions for block {}",
                  transactions.len(), target_block);

            let mut bundle = BundleRequest::new();
            for (i, tx) in transactions.iter().enumerate() {
                debug!("  Transaction {}: {} bytes", i, tx.len());
                bundle = bundle.push_transaction(tx.clone());
            }

            bundle = bundle.set_block(target_block);
            bundle = bundle.set_simulation_block(target_block - 1);

            match client.inner().send_bundle(&bundle).await {
                Ok(pending_bundle) => {
                    info!("✓ Bundle submitted successfully");
                    // bundle_hash might be Option<TxHash>
                    let hash = pending_bundle.bundle_hash.unwrap_or_default();
                    debug!("  Bundle hash: {:?}", hash);
                    Ok(Some(hash))
                }
                Err(e) => {
                    error!("✗ Bundle submission failed: {}", e);
                    Err(anyhow::anyhow!("Bundle submission failed: {}", e))
                }
            }
        } else {
            warn!("Flashbots not enabled, skipping bundle submission");
            Ok(None)
        }
    }

    /// Simulate bundle before submission
    pub async fn simulate_bundle(
        &self,
        transactions: Vec<Bytes>,
        block_number: U64,
    ) -> Result<bool> {
        if let Some(client) = &self.flashbots_client {
            info!("🔬 Simulating bundle with {} transactions", transactions.len());

            let mut bundle = BundleRequest::new();
            for tx in transactions {
                bundle = bundle.push_transaction(tx);
            }
            bundle = bundle.set_block(block_number);
            bundle = bundle.set_simulation_block(block_number - 1);

            match client.inner().simulate_bundle(&bundle).await {
                Ok(simulation) => {
                    info!("✓ Simulation successful");
                    debug!("  Simulation result: {:?}", simulation);
                    Ok(true)
                }
                Err(e) => {
                    warn!("✗ Simulation failed: {}", e);
                    Ok(false)
                }
            }
        } else {
            info!("Flashbots not enabled, skipping simulation");
            Ok(true)
        }
    }
}

/// Helper function to sign transaction
pub fn sign_transaction(
    mut tx: TypedTransaction,
    signer: &LocalWallet,
    chain_id: u64,
) -> Result<Bytes> {
    // Set chain ID
    tx.set_chain_id(chain_id);

    // Sign transaction
    let signature = signer.sign_transaction_sync(&tx)?;
    let rlp = tx.rlp_signed(&signature);
    Ok(rlp)
}
