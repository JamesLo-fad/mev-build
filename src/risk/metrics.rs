// Risk Metrics Collection
// Tracks profitability, risk, and operational metrics for all strategies

use std::time::{Duration, Instant};
use std::collections::VecDeque;

/// Profitability metrics for a strategy
#[derive(Debug, Clone, Default)]
pub struct ProfitabilityMetrics {
    // Per-strategy metrics
    pub total_profit_eth: f64,
    pub total_loss_eth: f64,
    pub net_pnl_eth: f64,
    pub roi_percentage: f64,

    // Efficiency metrics
    pub profit_per_transaction: f64,
    pub gas_efficiency_ratio: f64,  // profit / gas_cost
    pub capital_efficiency: f64,     // profit / capital_deployed

    // Success metrics
    pub total_attempts: u64,
    pub successful_txs: u64,
    pub failed_txs: u64,
    pub success_rate: f64,
}

impl ProfitabilityMetrics {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a successful transaction
    pub fn record_success(&mut self, profit: f64, gas_cost: f64) {
        self.total_attempts += 1;
        self.successful_txs += 1;
        self.total_profit_eth += profit;
        self.update_derived_metrics();
    }

    /// Record a failed transaction
    pub fn record_failure(&mut self, gas_cost: f64) {
        self.total_attempts += 1;
        self.failed_txs += 1;
        self.total_loss_eth += gas_cost;
        self.update_derived_metrics();
    }

    fn update_derived_metrics(&mut self) {
        self.net_pnl_eth = self.total_profit_eth - self.total_loss_eth;
        self.success_rate = if self.total_attempts > 0 {
            self.successful_txs as f64 / self.total_attempts as f64
        } else {
            0.0
        };
        self.profit_per_transaction = if self.successful_txs > 0 {
            self.total_profit_eth / self.successful_txs as f64
        } else {
            0.0
        };
        self.gas_efficiency_ratio = if self.total_loss_eth > 0.0 {
            self.total_profit_eth / self.total_loss_eth
        } else {
            0.0
        };
    }
}

/// Risk metrics for monitoring exposure and losses
#[derive(Debug, Clone, Default)]
pub struct RiskMetrics {
    // Loss metrics
    pub max_drawdown_eth: f64,
    pub current_drawdown_eth: f64,
    pub consecutive_losses: u32,
    pub largest_single_loss: f64,

    // Exposure metrics
    pub current_capital_deployed: f64,
    pub max_position_size: f64,
    pub capital_utilization: f64,

    // Volatility metrics
    pub profit_volatility: f64,
    pub sharpe_ratio: f64,

    // Internal tracking
    peak_balance: f64,
    profit_history: VecDeque<f64>,
}

impl RiskMetrics {
    pub fn new(initial_capital: f64) -> Self {
        Self {
            peak_balance: initial_capital,
            profit_history: VecDeque::with_capacity(100),
            ..Default::default()
        }
    }

    /// Update metrics after a transaction
    pub fn update(&mut self, current_balance: f64, profit: f64, capital_deployed: f64) {
        // Update peak and drawdown
        if current_balance > self.peak_balance {
            self.peak_balance = current_balance;
            self.current_drawdown_eth = 0.0;
        } else {
            self.current_drawdown_eth = self.peak_balance - current_balance;
            if self.current_drawdown_eth > self.max_drawdown_eth {
                self.max_drawdown_eth = self.current_drawdown_eth;
            }
        }

        // Track consecutive losses
        if profit < 0.0 {
            self.consecutive_losses += 1;
            if profit.abs() > self.largest_single_loss {
                self.largest_single_loss = profit.abs();
            }
        } else {
            self.consecutive_losses = 0;
        }

        // Update capital metrics
        self.current_capital_deployed = capital_deployed;
        self.capital_utilization = if self.peak_balance > 0.0 {
            capital_deployed / self.peak_balance
        } else {
            0.0
        };

        // Track profit history for volatility calculation
        self.profit_history.push_back(profit);
        if self.profit_history.len() > 100 {
            self.profit_history.pop_front();
        }

        self.calculate_volatility();
    }

    fn calculate_volatility(&mut self) {
        if self.profit_history.len() < 2 {
            return;
        }

        let mean: f64 = self.profit_history.iter().sum::<f64>() / self.profit_history.len() as f64;
        let variance: f64 = self.profit_history
            .iter()
            .map(|x| (x - mean).powi(2))
            .sum::<f64>() / self.profit_history.len() as f64;

        self.profit_volatility = variance.sqrt();

        // Sharpe ratio (simplified: mean / std_dev)
        self.sharpe_ratio = if self.profit_volatility > 0.0 {
            mean / self.profit_volatility
        } else {
            0.0
        };
    }

    /// Check if risk limits are breached
    pub fn is_risk_limit_breached(&self, max_drawdown_limit: f64, max_consecutive_losses: u32) -> bool {
        self.current_drawdown_eth > max_drawdown_limit || self.consecutive_losses > max_consecutive_losses
    }
}

/// Operational health metrics
#[derive(Debug, Clone, Default)]
pub struct OperationalMetrics {
    // Performance
    pub avg_execution_time_ms: f64,
    pub rpc_latency_ms: f64,
    pub bundle_submission_time_ms: f64,

    // Health
    pub rpc_error_rate: f64,
    pub transaction_timeout_rate: f64,
    pub last_successful_tx_timestamp: u64,

    // Competition
    pub mempool_competition_level: f64,
    pub bundle_success_rate: f64,
    pub avg_gas_price_gwei: f64,

    // Internal tracking
    execution_times: VecDeque<Duration>,
    rpc_requests: u64,
    rpc_errors: u64,
    tx_attempts: u64,
    tx_timeouts: u64,
}

impl OperationalMetrics {
    pub fn new() -> Self {
        Self {
            execution_times: VecDeque::with_capacity(100),
            ..Default::default()
        }
    }

    /// Record execution time
    pub fn record_execution_time(&mut self, duration: Duration) {
        self.execution_times.push_back(duration);
        if self.execution_times.len() > 100 {
            self.execution_times.pop_front();
        }

        let total_ms: u128 = self.execution_times.iter().map(|d| d.as_millis()).sum();
        self.avg_execution_time_ms = total_ms as f64 / self.execution_times.len() as f64;
    }

    /// Record RPC request result
    pub fn record_rpc_request(&mut self, success: bool, latency: Duration) {
        self.rpc_requests += 1;
        if !success {
            self.rpc_errors += 1;
        }
        self.rpc_error_rate = self.rpc_errors as f64 / self.rpc_requests as f64;
        self.rpc_latency_ms = latency.as_millis() as f64;
    }

    /// Record transaction attempt
    pub fn record_tx_attempt(&mut self, timed_out: bool) {
        self.tx_attempts += 1;
        if timed_out {
            self.tx_timeouts += 1;
        }
        self.transaction_timeout_rate = if self.tx_attempts > 0 {
            self.tx_timeouts as f64 / self.tx_attempts as f64
        } else {
            0.0
        };
    }

    /// Check if operational health is degraded
    pub fn is_unhealthy(&self) -> bool {
        self.rpc_error_rate > 0.5 || self.transaction_timeout_rate > 0.3
    }
}
