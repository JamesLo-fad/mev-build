// Appetizer - Quick Profit Check
// Fast preliminary check to filter out unprofitable opportunities
//
// Reference: First-pass filter before expensive full simulation
// Uses simple heuristics to quickly reject bad opportunities

use anyhow::Result;
use ethers::prelude::*;
use log::debug;

use crate::common::constants::*;

/// Quick profit estimation
#[derive(Debug)]
pub struct QuickEstimate {
    pub profitable: bool,
    pub estimated_profit_eth: f64,
    pub confidence: f64,
}

/// Perform quick profitability check
///
/// This is a fast heuristic check that filters out obviously unprofitable
/// opportunities before doing expensive full simulation.
///
/// # Arguments
/// * `victim_tx` - The transaction to sandwich
/// * `amount_in` - Victim's input amount
/// * `reserves` - Pool reserves
///
/// # Returns
/// Quick profit estimate
pub fn quick_profit_check(
    victim_tx: &Transaction,
    amount_in: U256,
    reserve_in: U256,
    reserve_out: U256,
) -> Result<QuickEstimate> {
    debug!("Quick profit check for tx: {}", victim_tx.hash);

    // Calculate price impact
    let price_impact = calculate_price_impact(amount_in, reserve_in);

    // Estimate profit (simplified)
    let estimated_profit = if price_impact > 0.01 {
        // More than 1% price impact might be profitable
        price_impact * 0.5 // Rough estimate
    } else {
        0.0
    };

    let profitable = estimated_profit > MIN_PROFIT_ETH;

    Ok(QuickEstimate {
        profitable,
        estimated_profit_eth: estimated_profit,
        confidence: 0.5, // Low confidence, needs full simulation
    })
}

/// Calculate price impact percentage
fn calculate_price_impact(amount_in: U256, reserve_in: U256) -> f64 {
    if reserve_in.is_zero() {
        return 0.0;
    }

    let amount_f = amount_in.as_u128() as f64;
    let reserve_f = reserve_in.as_u128() as f64;

    amount_f / reserve_f
}
