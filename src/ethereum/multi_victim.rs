// Multi-Victim Bundle Strategy
// Combines multiple sandwich opportunities into a single atomic bundle
// Maximizes profit by reducing gas overhead and increasing bundle value

use ethers::prelude::*;
use std::sync::Arc;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{info, debug, warn};

use super::common::EthereumProvider;
use super::sandwich::SandwichOpportunity;

/// Multi-victim bundle configuration
#[derive(Debug, Clone)]
pub struct MultiVictimConfig {
    pub max_victims_per_bundle: usize,
    pub min_total_profit_wei: U256,
    pub max_bundle_gas: u64,
    pub bundle_timeout_ms: u64,
}

impl Default for MultiVictimConfig {
    fn default() -> Self {
        Self {
            max_victims_per_bundle: 5,
            min_total_profit_wei: U256::from(10).pow(U256::from(17)), // 0.1 ETH
            max_bundle_gas: 1_000_000,
            bundle_timeout_ms: 500,
        }
    }
}

/// Bundle of multiple sandwich opportunities
#[derive(Debug, Clone)]
pub struct MultiVictimBundle {
    pub opportunities: Vec<SandwichOpportunity>,
    pub total_profit: U256,
    pub total_gas: u64,
    pub pool_addresses: Vec<Address>,
}

/// Multi-victim bundling strategy
pub struct MultiVictimStrategy {
    provider: Arc<EthereumProvider>,
    config: MultiVictimConfig,
    pending_opportunities: HashMap<H256, SandwichOpportunity>,
}

impl MultiVictimStrategy {
    pub fn new(provider: Arc<EthereumProvider>, config: MultiVictimConfig) -> Self {
        Self {
            provider,
            config,
            pending_opportunities: HashMap::new(),
        }
    }

    /// Add opportunity to pending pool
    pub fn add_opportunity(&mut self, opportunity: SandwichOpportunity) {
        self.pending_opportunities.insert(opportunity.victim_tx_hash, opportunity);
    }

    /// Try to build multi-victim bundle from pending opportunities
    pub async fn try_build_bundle(&mut self) -> Result<Option<MultiVictimBundle>> {
        if self.pending_opportunities.is_empty() {
            return Ok(None);
        }

        // Group opportunities by pool to avoid conflicts
        let mut pool_groups: HashMap<Address, Vec<SandwichOpportunity>> = HashMap::new();

        for opp in self.pending_opportunities.values() {
            pool_groups.entry(opp.pool_address)
                .or_insert_with(Vec::new)
                .push(opp.clone());
        }

        // Find best combination across different pools
        let mut best_bundle: Option<MultiVictimBundle> = None;
        let mut max_profit = U256::zero();

        // Try different pool combinations
        for pool_combo in self.generate_pool_combinations(&pool_groups) {
            if let Some(bundle) = self.build_bundle_from_pools(&pool_combo).await? {
                if bundle.total_profit > max_profit {
                    max_profit = bundle.total_profit;
                    best_bundle = Some(bundle);
                }
            }
        }

        Ok(best_bundle)
    }

    /// Generate valid pool combinations (non-conflicting)
    fn generate_pool_combinations(
        &self,
        pool_groups: &HashMap<Address, Vec<SandwichOpportunity>>
    ) -> Vec<Vec<Address>> {
        let pools: Vec<Address> = pool_groups.keys().copied().collect();
        let mut combinations = Vec::new();

        // Generate all subsets up to max_victims_per_bundle
        for size in 1..=self.config.max_victims_per_bundle.min(pools.len()) {
            for combo in Self::combinations(&pools, size) {
                combinations.push(combo);
            }
        }

        combinations
    }

    /// Helper: Generate combinations
    fn combinations<T: Clone>(items: &[T], k: usize) -> Vec<Vec<T>> {
        if k == 0 {
            return vec![vec![]];
        }
        if items.is_empty() {
            return vec![];
        }

        let mut result = Vec::new();
        let first = items[0].clone();
        let rest = &items[1..];

        // Include first item
        for mut combo in Self::combinations(rest, k - 1) {
            combo.insert(0, first.clone());
            result.push(combo);
        }

        // Exclude first item
        result.extend(Self::combinations(rest, k));

        result
    }

    /// Build bundle from selected pools
    async fn build_bundle_from_pools(
        &self,
        pools: &[Address]
    ) -> Result<Option<MultiVictimBundle>> {
        let mut opportunities = Vec::new();
        let mut total_profit = U256::zero();
        let mut total_gas = 0u64;

        for pool in pools {
            if let Some(opps) = self.pending_opportunities.values()
                .filter(|o| o.pool_address == *pool)
                .take(1)
                .next() {

                opportunities.push(opps.clone());
                total_profit += opps.expected_profit;
                total_gas += 150_000; // Estimated gas per sandwich
            }
        }

        // Check constraints
        if total_gas > self.config.max_bundle_gas {
            return Ok(None);
        }

        if total_profit < self.config.min_total_profit_wei {
            return Ok(None);
        }

        Ok(Some(MultiVictimBundle {
            opportunities,
            total_profit,
            total_gas,
            pool_addresses: pools.to_vec(),
        }))
    }

    /// Execute multi-victim bundle
    pub async fn execute_bundle(&self, bundle: &MultiVictimBundle) -> Result<()> {
        info!("🎯 Executing multi-victim bundle:");
        info!("   Victims: {}", bundle.opportunities.len());
        info!("   Total Profit: {} ETH",
              ethers::utils::format_ether(bundle.total_profit));
        info!("   Total Gas: {}", bundle.total_gas);

        // Build atomic bundle with all frontrun/victim/backrun transactions
        // Submit to Flashbots with higher priority due to larger profit

        Ok(())
    }

    /// Clear expired opportunities
    pub fn clear_expired(&mut self, max_age_ms: u64) {
        // Remove opportunities older than max_age_ms
        // Implementation depends on timestamp tracking
        self.pending_opportunities.clear();
    }
}
