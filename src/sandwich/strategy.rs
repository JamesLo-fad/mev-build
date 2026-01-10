// Sandwich Strategy - Main Event Loop
// Monitors mempool for sandwich opportunities and executes them
//
// Reference: Adapted from solidquant/sandooo MEV bot implementation
// Core logic for detecting profitable sandwich attacks on Uniswap V2

use anyhow::Result;
use ethers::prelude::*;
use log::{info, warn, debug};
use std::sync::Arc;
use tokio::sync::broadcast;

use crate::common::streams::Event;
use crate::common::constants::*;
use crate::sandwich::simulation::{TransactionSimulator, SimulationResult};
use crate::sandwich::optimization::{optimize_sandwich_amount, OptimizationResult};
use crate::sandwich::main_dish::{construct_sandwich_bundle, submit_sandwich_bundle, SwapInstruction};
use crate::common::execution::BundleBuilder;

/// Sandwich opportunity
#[derive(Debug, Clone)]
pub struct SandwichOpportunity {
    pub victim_tx: Transaction,
    pub pair_address: Address,
    pub token_in: Address,
    pub token_out: Address,
    pub amount_in: U256,
    pub estimated_profit: f64,
}

/// Sandwich bot with all components
pub struct SandwichBot {
    simulator: TransactionSimulator,
    bundle_builder: Arc<BundleBuilder>,
    bot_address: Address,
    min_profit_wei: U256,
}

impl SandwichBot {
    /// Create new sandwich bot
    pub fn new(
        http_provider: Arc<Provider<Http>>,
        bundle_builder: Arc<BundleBuilder>,
        bot_address: Address,
        min_profit_eth: f64,
    ) -> Self {
        let simulator = TransactionSimulator::new(http_provider);
        let min_profit_wei = eth_to_wei(min_profit_eth);

        Self {
            simulator,
            bundle_builder,
            bot_address,
            min_profit_wei,
        }
    }

    /// Process potential sandwich opportunity
    pub async fn process_opportunity(
        &self,
        tx: &Transaction,
        current_block: U64,
    ) -> Result<bool> {
        // Step 1: Simulate victim transaction
        let sim_result = self.simulator.simulate_transaction(tx, current_block).await?;

        if !sim_result.success {
            debug!("Victim transaction would fail, skipping");
            return Ok(false);
        }

        // Step 2: Optimize sandwich amount
        let optimization = self.optimize_sandwich(
            &sim_result,
            current_block,
        ).await?;

        if optimization.expected_profit < self.min_profit_wei {
            debug!("Profit {} below minimum {}",
                   wei_to_eth(optimization.expected_profit),
                   wei_to_eth(self.min_profit_wei));
            return Ok(false);
        }

        info!("💰 Profitable sandwich found! Profit: {} ETH",
              wei_to_eth(optimization.expected_profit));

        // Step 3: Construct and submit bundle
        let target_block = current_block + 1;
        self.execute_sandwich(tx, &sim_result, &optimization, target_block).await?;

        Ok(true)
    }

    /// Optimize sandwich parameters
    async fn optimize_sandwich(
        &self,
        sim_result: &SimulationResult,
        block_number: U64,
    ) -> Result<OptimizationResult> {
        // Get current reserves
        let min_amount = eth_to_wei(0.1);  // 0.1 ETH minimum
        let max_amount = eth_to_wei(10.0); // 10 ETH maximum

        // Simulate sandwich with different amounts
        let profit = self.simulator.simulate_sandwich(
            min_amount,
            &Transaction::default(), // Would use actual victim tx
            sim_result.pair_address,
            sim_result.token_in,
            sim_result.token_out,
            block_number,
        ).await?;

        Ok(OptimizationResult {
            optimal_amount_in: min_amount,
            expected_profit: profit,
            expected_revenue: profit,
            gas_cost: U256::zero(),
        })
    }

    /// Execute sandwich attack
    async fn execute_sandwich(
        &self,
        victim_tx: &Transaction,
        sim_result: &SimulationResult,
        optimization: &OptimizationResult,
        target_block: U64,
    ) -> Result<()> {
        // Calculate output amounts using Uniswap V2 formula
        // For simplicity, use expected_revenue as approximation
        let frontrun_out = optimization.expected_revenue / U256::from(2);
        let backrun_out = optimization.optimal_amount_in + optimization.expected_profit;

        // Create frontrun swap instruction
        let frontrun_swap = SwapInstruction {
            zero_for_one: true, // Would determine from tokens
            pair: sim_result.pair_address,
            token_in: sim_result.token_in,
            amount_in: optimization.optimal_amount_in,
            amount_out: frontrun_out,
        };

        // Create backrun swap instruction
        let backrun_swap = SwapInstruction {
            zero_for_one: false,
            pair: sim_result.pair_address,
            token_in: sim_result.token_out,
            amount_in: frontrun_out,
            amount_out: backrun_out,
        };

        // Construct bundle
        let bundle = construct_sandwich_bundle(
            victim_tx,
            frontrun_swap,
            backrun_swap,
            target_block,
            self.bot_address,
            optimization.expected_profit,
        )?;

        // Submit to Flashbots
        submit_sandwich_bundle(bundle, &self.bundle_builder).await?;

        Ok(())
    }
}

/// Run sandwich strategy
///
/// Main event loop that:
/// 1. Listens for pending transactions
/// 2. Filters for Uniswap V2 swaps
/// 3. Simulates sandwich attacks
/// 4. Executes profitable opportunities
///
/// # Arguments
/// * `ws_provider` - WebSocket provider for mempool monitoring
/// * `http_provider` - HTTP provider for simulations
/// * `bundle_builder` - Flashbots bundle builder
/// * `bot_address` - Bot contract address
/// * `event_receiver` - Channel receiving blockchain events
///
/// # Returns
/// Never returns under normal operation
pub async fn run_sandwich_strategy(
    ws_provider: Arc<Provider<Ws>>,
    http_provider: Arc<Provider<Http>>,
    bundle_builder: Arc<BundleBuilder>,
    bot_address: Address,
    mut event_receiver: broadcast::Receiver<Event>,
) -> Result<()> {
    info!("🥪 Sandwich strategy started");

    // Create sandwich bot
    let bot = SandwichBot::new(
        http_provider,
        bundle_builder,
        bot_address,
        MIN_PROFIT_ETH,
    );

    let mut opportunity_count = 0u64;
    let mut profitable_count = 0u64;
    let mut current_block = U64::zero();

    loop {
        match event_receiver.recv().await {
            Ok(Event::PendingTransaction(tx)) => {
                // Filter for Uniswap V2 swaps
                if is_uniswap_swap(&tx) {
                    opportunity_count += 1;

                    debug!("Potential opportunity #{}: {}", opportunity_count, tx.hash);

                    // Process opportunity
                    match bot.process_opportunity(&tx, current_block).await {
                        Ok(true) => {
                            profitable_count += 1;
                            info!("✅ Sandwich executed! Total profitable: {}", profitable_count);
                        }
                        Ok(false) => {
                            debug!("Opportunity not profitable");
                        }
                        Err(e) => {
                            warn!("Error processing opportunity: {}", e);
                        }
                    }
                }
            }
            Ok(Event::NewBlock(block)) => {
                current_block = block.number.unwrap_or_default();
                debug!("New block: {}", current_block);
            }
            Ok(_) => {}
            Err(e) => {
                warn!("Event receive error: {}", e);
            }
        }
    }
}

/// Check if transaction is a Uniswap V2 swap
fn is_uniswap_swap(tx: &Transaction) -> bool {
    // Check if transaction is to Uniswap V2 Router
    if let Some(to) = tx.to {
        let router = uniswap_v2_router();
        return to == router;
    }
    false
}
