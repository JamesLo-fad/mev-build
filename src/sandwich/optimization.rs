// Amount Optimization
// Optimizes sandwich attack input amount for maximum profit
//
// Reference: Binary search algorithm adapted from solidquant/sandooo
// Finds optimal frontrun amount that maximizes profit after gas costs

use anyhow::Result;
use ethers::prelude::*;
use log::debug;

/// Optimization result
#[derive(Debug, Clone)]
pub struct OptimizationResult {
    pub optimal_amount_in: U256,
    pub expected_profit: U256,
    pub expected_revenue: U256,
    pub gas_cost: U256,
}

/// Optimize sandwich amount using binary search
///
/// Finds the optimal frontrun amount that maximizes:
/// profit = (backrun_output - frontrun_input) - gas_costs
///
/// # Arguments
/// * `min_amount` - Minimum amount to try
/// * `max_amount` - Maximum amount to try
/// * `victim_amount` - Victim's swap amount
/// * `reserves` - Pool reserves
///
/// # Returns
/// Optimal amount and expected profit
pub fn optimize_sandwich_amount(
    min_amount: U256,
    max_amount: U256,
    victim_amount: U256,
    reserve_in: U256,
    reserve_out: U256,
) -> Result<OptimizationResult> {
    debug!("Optimizing sandwich amount between {} and {}", min_amount, max_amount);

    // Binary search for optimal amount
    let mut left = min_amount;
    let mut right = max_amount;
    let mut best_profit = U256::zero();
    let mut best_amount = min_amount;

    while right - left > U256::from(1000) {
        let mid = (left + right) / 2;

        // Simulate with this amount
        let profit = simulate_profit(mid, victim_amount, reserve_in, reserve_out);

        if profit > best_profit {
            best_profit = profit;
            best_amount = mid;
        }

        // Adjust search range
        let profit_left = simulate_profit(left, victim_amount, reserve_in, reserve_out);
        let profit_right = simulate_profit(right, victim_amount, reserve_in, reserve_out);

        if profit_left > profit_right {
            right = mid;
        } else {
            left = mid;
        }
    }

    Ok(OptimizationResult {
        optimal_amount_in: best_amount,
        expected_profit: best_profit,
        expected_revenue: best_profit, // Simplified
        gas_cost: U256::zero(), // Would calculate actual gas cost
    })
}

/// Simulate profit for given frontrun amount
fn simulate_profit(
    frontrun_amount: U256,
    victim_amount: U256,
    reserve_in: U256,
    reserve_out: U256,
) -> U256 {
    // Simplified profit calculation
    // In production, this would do full REVM simulation

    // Calculate output after frontrun
    let frontrun_out = get_amount_out(frontrun_amount, reserve_in, reserve_out);

    // Update reserves
    let new_reserve_in = reserve_in + frontrun_amount;
    let new_reserve_out = reserve_out - frontrun_out;

    // Calculate output after victim
    let victim_out = get_amount_out(victim_amount, new_reserve_in, new_reserve_out);

    // Update reserves again
    let final_reserve_in = new_reserve_in + victim_amount;
    let final_reserve_out = new_reserve_out - victim_out;

    // Calculate backrun output
    let backrun_out = get_amount_out(frontrun_out, final_reserve_out, final_reserve_in);

    // Profit = backrun_out - frontrun_amount
    if backrun_out > frontrun_amount {
        backrun_out - frontrun_amount
    } else {
        U256::zero()
    }
}

/// Uniswap V2 getAmountOut formula
fn get_amount_out(amount_in: U256, reserve_in: U256, reserve_out: U256) -> U256 {
    if amount_in.is_zero() || reserve_in.is_zero() || reserve_out.is_zero() {
        return U256::zero();
    }

    let amount_in_with_fee = amount_in * U256::from(997);
    let numerator = amount_in_with_fee * reserve_out;
    let denominator = (reserve_in * U256::from(1000)) + amount_in_with_fee;

    numerator / denominator
}
