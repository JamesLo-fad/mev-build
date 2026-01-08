// Alert System
// Sends notifications when risk thresholds are breached

use std::time::Instant;
use tracing::{warn, error, info};

/// Alert severity level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AlertLevel {
    Info,
    Warning,
    Critical,
    Emergency,
}

/// Alert type
#[derive(Debug, Clone)]
pub enum AlertType {
    // Profitability alerts
    LowSuccessRate { rate: f64, threshold: f64 },
    NegativePnL { pnl: f64 },
    HighGasCost { ratio: f64 },

    // Risk alerts
    HighDrawdown { drawdown: f64, limit: f64 },
    ConsecutiveLosses { count: u32, limit: u32 },
    LargeSingleLoss { loss: f64 },

    // Operational alerts
    RpcFailure { error_rate: f64 },
    HighLatency { latency_ms: f64 },
    TransactionTimeout { timeout_rate: f64 },

    // Circuit breaker alerts
    CircuitBreakerTripped { reason: String },
    CircuitBreakerTesting,
    CircuitBreakerClosed,

    // Security alerts
    UnexpectedBalanceChange { expected: f64, actual: f64 },
    SuspiciousActivity { description: String },
}

/// Alert message
#[derive(Debug, Clone)]
pub struct Alert {
    pub level: AlertLevel,
    pub alert_type: AlertType,
    pub message: String,
    pub timestamp: Instant,
}

impl Alert {
    pub fn new(level: AlertLevel, alert_type: AlertType, message: String) -> Self {
        Self {
            level,
            alert_type,
            message,
            timestamp: Instant::now(),
        }
    }
}

/// Alert system for monitoring and notifications
pub struct AlertSystem {
    alerts: Vec<Alert>,
    max_alerts: usize,
}

impl AlertSystem {
    pub fn new() -> Self {
        Self {
            alerts: Vec::new(),
            max_alerts: 1000,
        }
    }

    /// Send an alert
    pub fn send_alert(&mut self, level: AlertLevel, alert_type: AlertType, message: String) {
        let alert = Alert::new(level, alert_type, message.clone());

        // Log based on severity
        match level {
            AlertLevel::Info => info!("ℹ️  {}", message),
            AlertLevel::Warning => warn!("⚠️  {}", message),
            AlertLevel::Critical => error!("🚨 CRITICAL: {}", message),
            AlertLevel::Emergency => error!("🆘 EMERGENCY: {}", message),
        }

        // Store alert
        self.alerts.push(alert);

        // Trim old alerts
        if self.alerts.len() > self.max_alerts {
            self.alerts.drain(0..self.alerts.len() - self.max_alerts);
        }

        // TODO: Send to external monitoring system (Telegram, Discord, PagerDuty, etc.)
    }

    /// Get recent alerts
    pub fn get_recent_alerts(&self, count: usize) -> Vec<&Alert> {
        self.alerts.iter().rev().take(count).collect()
    }

    /// Get alerts by level
    pub fn get_alerts_by_level(&self, level: AlertLevel) -> Vec<&Alert> {
        self.alerts.iter().filter(|a| a.level == level).collect()
    }

    /// Clear all alerts
    pub fn clear_alerts(&mut self) {
        self.alerts.clear();
    }
}

impl Default for AlertSystem {
    fn default() -> Self {
        Self::new()
    }
}
