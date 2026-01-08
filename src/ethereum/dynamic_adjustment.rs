// Dynamic Market Adjustment System
// Real-time parameter tuning based on market conditions and performance

use std::collections::VecDeque;
use std::time::{Duration, Instant};
use tracing::{info, warn};

/// Market metrics for dynamic adjustment
#[derive(Debug, Clone)]
pub struct MarketMetrics {
    // Price volatility
    pub eth_volatility: f64,        // % price change per hour
    pub gas_price_gwei: f64,
    pub gas_volatility: f64,

    // Volume metrics
    pub hourly_volume_eth: f64,
    pub large_swap_frequency: f64,  // Large swaps per minute

    // Competition metrics
    pub bundle_success_rate: f64,
    pub avg_bundle_competition: f64, // Competing bundles per opportunity

    // Profitability
    pub avg_profit_per_tx: f64,
    pub profit_variance: f64,
}

/// Dynamic strategy parameters
#[derive(Debug, Clone)]
pub struct DynamicParameters {
    // Sandwich parameters
    pub min_profit_threshold: f64,
    pub max_position_size: f64,
    pub frontrun_gas_multiplier: f64,

    // Arbitrage parameters
    pub min_arb_spread: f64,
    pub arb_timeout_ms: u64,

    // Bundle parameters
    pub max_bundle_size: usize,
    pub bribe_percentage: f64,

    // Risk parameters
    pub max_slippage: f64,
    pub circuit_breaker_loss: f64,
}

impl Default for DynamicParameters {
    fn default() -> Self {
        Self {
            min_profit_threshold: 0.01,
            max_position_size: 2.0,
            frontrun_gas_multiplier: 1.2,
            min_arb_spread: 0.005,
            arb_timeout_ms: 500,
            max_bundle_size: 3,
            bribe_percentage: 0.99,
            max_slippage: 0.02,
            circuit_breaker_loss: 1.0,
        }
    }
}

/// Performance history for learning
#[derive(Debug, Clone)]
struct PerformanceRecord {
    timestamp: Instant,
    profit: f64,
    gas_cost: f64,
    success: bool,
    strategy_type: String,
}

/// Dynamic adjustment engine
pub struct DynamicAdjustmentEngine {
    current_params: DynamicParameters,
    market_metrics: MarketMetrics,
    performance_history: VecDeque<PerformanceRecord>,
    last_adjustment: Instant,
    adjustment_interval: Duration,
}

impl DynamicAdjustmentEngine {
    pub fn new() -> Self {
        Self {
            current_params: DynamicParameters::default(),
            market_metrics: MarketMetrics::default(),
            performance_history: VecDeque::with_capacity(1000),
            last_adjustment: Instant::now(),
            adjustment_interval: Duration::from_secs(60), // Adjust every minute
        }
    }

    /// Update market metrics from real-time data
    pub fn update_market_metrics(&mut self, metrics: MarketMetrics) {
        self.market_metrics = metrics;
    }

    /// Record performance for learning
    pub fn record_performance(
        &mut self,
        profit: f64,
        gas_cost: f64,
        success: bool,
        strategy_type: String,
    ) {
        let record = PerformanceRecord {
            timestamp: Instant::now(),
            profit,
            gas_cost,
            success,
            strategy_type,
        };

        self.performance_history.push_back(record);

        // Keep only last 1000 records
        if self.performance_history.len() > 1000 {
            self.performance_history.pop_front();
        }
    }

    /// Adjust parameters based on market conditions
    pub fn adjust_parameters(&mut self) -> bool {
        if self.last_adjustment.elapsed() < self.adjustment_interval {
            return false;
        }

        info!("🔧 Adjusting strategy parameters based on market conditions");

        let old_params = self.current_params.clone();

        // Adjust based on gas prices
        self.adjust_for_gas_prices();

        // Adjust based on volatility
        self.adjust_for_volatility();

        // Adjust based on competition
        self.adjust_for_competition();

        // Adjust based on recent performance
        self.adjust_for_performance();

        // Validate parameters
        self.validate_parameters();

        self.last_adjustment = Instant::now();

        // Log changes
        self.log_parameter_changes(&old_params);

        true
    }

    /// Adjust for gas price conditions
    fn adjust_for_gas_prices(&mut self) {
        let gas = self.market_metrics.gas_price_gwei;

        if gas > 100.0 {
            // High gas: increase profit threshold, reduce position size
            self.current_params.min_profit_threshold *= 1.2;
            self.current_params.max_position_size *= 0.8;
            info!("   High gas ({:.1} gwei): Increasing profit threshold", gas);
        } else if gas < 20.0 {
            // Low gas: decrease profit threshold, increase position size
            self.current_params.min_profit_threshold *= 0.9;
            self.current_params.max_position_size *= 1.1;
            info!("   Low gas ({:.1} gwei): Decreasing profit threshold", gas);
        }

        // Adjust gas multiplier based on volatility
        if self.market_metrics.gas_volatility > 0.5 {
            self.current_params.frontrun_gas_multiplier = 1.5; // More aggressive
        } else {
            self.current_params.frontrun_gas_multiplier = 1.2; // Conservative
        }
    }

    /// Adjust for market volatility
    fn adjust_for_volatility(&mut self) {
        let vol = self.market_metrics.eth_volatility;

        if vol > 0.10 {
            // High volatility (>10% per hour)
            self.current_params.max_slippage = 0.05; // Allow more slippage
            self.current_params.min_arb_spread = 0.01; // Higher arb threshold
            info!("   High volatility ({:.1}%): Adjusting risk parameters", vol * 100.0);
        } else if vol < 0.02 {
            // Low volatility (<2% per hour)
            self.current_params.max_slippage = 0.01; // Tighter slippage
            self.current_params.min_arb_spread = 0.003; // Lower arb threshold
            info!("   Low volatility ({:.1}%): Tightening parameters", vol * 100.0);
        }
    }

    /// Adjust for competition level
    fn adjust_for_competition(&mut self) {
        let success_rate = self.market_metrics.bundle_success_rate;
        let competition = self.market_metrics.avg_bundle_competition;

        if success_rate < 0.10 {
            // Low success rate: increase bribe, reduce bundle size
            self.current_params.bribe_percentage = 0.995; // 99.5% to builder
            self.current_params.max_bundle_size = 2;
            info!("   High competition: Increasing bribe to {:.1}%",
                  self.current_params.bribe_percentage * 100.0);
        } else if success_rate > 0.30 {
            // High success rate: decrease bribe, increase bundle size
            self.current_params.bribe_percentage = 0.98; // 98% to builder
            self.current_params.max_bundle_size = 5;
            info!("   Low competition: Decreasing bribe to {:.1}%",
                  self.current_params.bribe_percentage * 100.0);
        }
    }

    /// Adjust based on recent performance
    fn adjust_for_performance(&mut self) {
        if self.performance_history.len() < 10 {
            return;
        }

        // Calculate recent success rate
        let recent_count = 50.min(self.performance_history.len());
        let recent: Vec<_> = self.performance_history
            .iter()
            .rev()
            .take(recent_count)
            .collect();

        let success_count = recent.iter().filter(|r| r.success).count();
        let success_rate = success_count as f64 / recent.len() as f64;

        // Calculate average profit
        let avg_profit: f64 = recent.iter()
            .filter(|r| r.success)
            .map(|r| r.profit - r.gas_cost)
            .sum::<f64>() / success_count.max(1) as f64;

        info!("   Recent performance: {:.1}% success, {:.4} ETH avg profit",
              success_rate * 100.0, avg_profit);

        // Adjust based on performance
        if success_rate < 0.05 {
            // Very low success: be more conservative
            self.current_params.min_profit_threshold *= 1.5;
            warn!("   Low success rate: Increasing profit threshold significantly");
        } else if success_rate > 0.25 && avg_profit > 0.05 {
            // High success and good profit: be more aggressive
            self.current_params.min_profit_threshold *= 0.8;
            self.current_params.max_position_size *= 1.2;
            info!("   Strong performance: Becoming more aggressive");
        }

        // Check for circuit breaker
        let total_loss: f64 = recent.iter()
            .filter(|r| !r.success)
            .map(|r| r.gas_cost)
            .sum();

        if total_loss > self.current_params.circuit_breaker_loss {
            warn!("⚠️  Circuit breaker triggered! Total loss: {:.4} ETH", total_loss);
            // Become very conservative
            self.current_params.min_profit_threshold *= 2.0;
            self.current_params.max_position_size *= 0.5;
        }
    }

    /// Validate parameters are within safe bounds
    fn validate_parameters(&mut self) {
        // Ensure parameters don't go out of safe ranges
        self.current_params.min_profit_threshold = self.current_params.min_profit_threshold
            .max(0.005)  // Min 0.005 ETH
            .min(0.5);   // Max 0.5 ETH

        self.current_params.max_position_size = self.current_params.max_position_size
            .max(0.1)    // Min 0.1 ETH
            .min(10.0);  // Max 10 ETH

        self.current_params.bribe_percentage = self.current_params.bribe_percentage
            .max(0.95)   // Min 95%
            .min(0.999); // Max 99.9%

        self.current_params.max_slippage = self.current_params.max_slippage
            .max(0.005)  // Min 0.5%
            .min(0.10);  // Max 10%
    }

    /// Log parameter changes
    fn log_parameter_changes(&self, old: &DynamicParameters) {
        if (self.current_params.min_profit_threshold - old.min_profit_threshold).abs() > 0.001 {
            info!("   Profit threshold: {:.4} -> {:.4} ETH",
                  old.min_profit_threshold,
                  self.current_params.min_profit_threshold);
        }

        if (self.current_params.max_position_size - old.max_position_size).abs() > 0.1 {
            info!("   Max position: {:.2} -> {:.2} ETH",
                  old.max_position_size,
                  self.current_params.max_position_size);
        }

        if (self.current_params.bribe_percentage - old.bribe_percentage).abs() > 0.001 {
            info!("   Bribe: {:.1}% -> {:.1}%",
                  old.bribe_percentage * 100.0,
                  self.current_params.bribe_percentage * 100.0);
        }
    }

    /// Get current parameters
    pub fn get_parameters(&self) -> &DynamicParameters {
        &self.current_params
    }

    /// Get market metrics
    pub fn get_metrics(&self) -> &MarketMetrics {
        &self.market_metrics
    }
}

impl Default for MarketMetrics {
    fn default() -> Self {
        Self {
            eth_volatility: 0.05,
            gas_price_gwei: 30.0,
            gas_volatility: 0.2,
            hourly_volume_eth: 1000.0,
            large_swap_frequency: 5.0,
            bundle_success_rate: 0.15,
            avg_bundle_competition: 3.0,
            avg_profit_per_tx: 0.05,
            profit_variance: 0.02,
        }
    }
}
