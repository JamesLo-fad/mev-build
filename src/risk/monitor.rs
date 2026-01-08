// Risk Monitor
// Central monitoring system that coordinates metrics, alerts, and circuit breakers

use std::sync::Arc;
use tokio::sync::RwLock;
use std::time::{Duration, Instant};
use tracing::{info, warn};

use super::metrics::{ProfitabilityMetrics, RiskMetrics, OperationalMetrics};
use super::alerts::{AlertSystem, AlertLevel, AlertType};
use super::circuit_breaker::{CircuitBreaker, CircuitBreakerConfig, CircuitBreakerState};

/// Strategy identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StrategyId {
    EthSandwich,
    EthArbitrage,
    EthJitLiquidity,
    EthMultiVictim,
    SolArbitrage,
    SolLiquidation,
}

/// Complete risk monitoring state for a strategy
pub struct StrategyRiskState {
    pub profitability: ProfitabilityMetrics,
    pub risk: RiskMetrics,
    pub operational: OperationalMetrics,
    pub circuit_breaker: CircuitBreaker,
}

impl StrategyRiskState {
    pub fn new(initial_capital: f64, circuit_breaker_config: CircuitBreakerConfig) -> Self {
        Self {
            profitability: ProfitabilityMetrics::new(),
            risk: RiskMetrics::new(initial_capital),
            operational: OperationalMetrics::new(),
            circuit_breaker: CircuitBreaker::new(circuit_breaker_config),
        }
    }
}

/// Central risk monitoring system
pub struct RiskMonitor {
    strategies: Arc<RwLock<std::collections::HashMap<StrategyId, StrategyRiskState>>>,
    alert_system: Arc<RwLock<AlertSystem>>,
    monitoring_interval: Duration,
}

impl RiskMonitor {
    pub fn new() -> Self {
        Self {
            strategies: Arc::new(RwLock::new(std::collections::HashMap::new())),
            alert_system: Arc::new(RwLock::new(AlertSystem::new())),
            monitoring_interval: Duration::from_secs(60),
        }
    }

    /// Register a strategy for monitoring
    pub async fn register_strategy(
        &self,
        strategy_id: StrategyId,
        initial_capital: f64,
        circuit_breaker_config: CircuitBreakerConfig,
    ) {
        let mut strategies = self.strategies.write().await;
        strategies.insert(
            strategy_id,
            StrategyRiskState::new(initial_capital, circuit_breaker_config),
        );
        info!("Registered strategy {:?} for risk monitoring", strategy_id);
    }

    /// Record a transaction result
    pub async fn record_transaction(
        &self,
        strategy_id: StrategyId,
        success: bool,
        profit: f64,
        gas_cost: f64,
        current_balance: f64,
        capital_deployed: f64,
        execution_time: Duration,
    ) {
        let mut strategies = self.strategies.write().await;
        if let Some(state) = strategies.get_mut(&strategy_id) {
            // Update profitability metrics
            if success {
                state.profitability.record_success(profit, gas_cost);
            } else {
                state.profitability.record_failure(gas_cost);
            }

            // Update risk metrics
            state.risk.update(current_balance, profit, capital_deployed);

            // Update operational metrics
            state.operational.record_execution_time(execution_time);

            // Update circuit breaker
            state.circuit_breaker.record_transaction(profit, success);

            // Check for alerts
            drop(strategies); // Release lock before checking alerts
            self.check_alerts(strategy_id).await;
        }
    }

    /// Check if strategy should be allowed to execute
    pub async fn should_allow_execution(&self, strategy_id: StrategyId) -> bool {
        let mut strategies = self.strategies.write().await;
        if let Some(state) = strategies.get_mut(&strategy_id) {
            state.circuit_breaker.should_allow_execution()
        } else {
            false
        }
    }

    /// Check for alert conditions
    async fn check_alerts(&self, strategy_id: StrategyId) {
        let strategies = self.strategies.read().await;
        let mut alert_system = self.alert_system.write().await;

        if let Some(state) = strategies.get(&strategy_id) {
            // Check success rate
            if state.profitability.total_attempts >= 20
                && state.profitability.success_rate < 0.05
            {
                alert_system.send_alert(
                    AlertLevel::Critical,
                    AlertType::LowSuccessRate {
                        rate: state.profitability.success_rate,
                        threshold: 0.05,
                    },
                    format!(
                        "{:?}: Success rate critically low: {:.1}%",
                        strategy_id,
                        state.profitability.success_rate * 100.0
                    ),
                );
            }

            // Check drawdown
            if state.risk.current_drawdown_eth > 0.5 {
                alert_system.send_alert(
                    AlertLevel::Warning,
                    AlertType::HighDrawdown {
                        drawdown: state.risk.current_drawdown_eth,
                        limit: 0.5,
                    },
                    format!(
                        "{:?}: High drawdown: {:.4} ETH",
                        strategy_id, state.risk.current_drawdown_eth
                    ),
                );
            }

            // Check consecutive losses
            if state.risk.consecutive_losses >= 5 {
                alert_system.send_alert(
                    AlertLevel::Warning,
                    AlertType::ConsecutiveLosses {
                        count: state.risk.consecutive_losses,
                        limit: 5,
                    },
                    format!(
                        "{:?}: {} consecutive losses",
                        strategy_id, state.risk.consecutive_losses
                    ),
                );
            }

            // Check operational health
            if state.operational.is_unhealthy() {
                alert_system.send_alert(
                    AlertLevel::Critical,
                    AlertType::RpcFailure {
                        error_rate: state.operational.rpc_error_rate,
                    },
                    format!(
                        "{:?}: Operational health degraded - RPC error rate: {:.1}%",
                        strategy_id,
                        state.operational.rpc_error_rate * 100.0
                    ),
                );
            }

            // Check circuit breaker state
            match state.circuit_breaker.get_state() {
                CircuitBreakerState::Open => {
                    alert_system.send_alert(
                        AlertLevel::Emergency,
                        AlertType::CircuitBreakerTripped {
                            reason: format!("{:?} circuit breaker tripped", strategy_id),
                        },
                        format!("{:?}: Circuit breaker OPEN - strategy halted", strategy_id),
                    );
                }
                CircuitBreakerState::HalfOpen => {
                    alert_system.send_alert(
                        AlertLevel::Warning,
                        AlertType::CircuitBreakerTesting,
                        format!("{:?}: Circuit breaker testing recovery", strategy_id),
                    );
                }
                CircuitBreakerState::Closed => {}
            }
        }
    }

    /// Get strategy metrics
    pub async fn get_strategy_metrics(&self, strategy_id: StrategyId) -> Option<StrategySnapshot> {
        let strategies = self.strategies.read().await;
        strategies.get(&strategy_id).map(|state| StrategySnapshot {
            profitability: state.profitability.clone(),
            risk: state.risk.clone(),
            operational: state.operational.clone(),
            circuit_breaker_state: state.circuit_breaker.get_state(),
        })
    }

    /// Start monitoring loop
    pub async fn start_monitoring(self: Arc<Self>) {
        info!("Starting risk monitoring loop");
        let mut interval = tokio::time::interval(self.monitoring_interval);

        loop {
            interval.tick().await;
            self.print_dashboard().await;
        }
    }

    /// Print monitoring dashboard
    async fn print_dashboard(&self) {
        let strategies = self.strategies.read().await;

        info!("╔════════════════════════════════════════════════════════════╗");
        info!("║              MEV BOT RISK DASHBOARD                        ║");
        info!("╠════════════════════════════════════════════════════════════╣");

        for (strategy_id, state) in strategies.iter() {
            let status_icon = match state.circuit_breaker.get_state() {
                CircuitBreakerState::Closed => "✅",
                CircuitBreakerState::HalfOpen => "⚠️",
                CircuitBreakerState::Open => "❌",
            };

            info!("║  {:?} {}", strategy_id, status_icon);
            info!(
                "║    PnL: {:.4} ETH | Success: {:.1}% | Drawdown: {:.4} ETH",
                state.profitability.net_pnl_eth,
                state.profitability.success_rate * 100.0,
                state.risk.current_drawdown_eth
            );
        }

        info!("╚════════════════════════════════════════════════════════════╝");
    }
}

/// Snapshot of strategy metrics
#[derive(Debug, Clone)]
pub struct StrategySnapshot {
    pub profitability: ProfitabilityMetrics,
    pub risk: RiskMetrics,
    pub operational: OperationalMetrics,
    pub circuit_breaker_state: CircuitBreakerState,
}

impl Default for RiskMonitor {
    fn default() -> Self {
        Self::new()
    }
}
