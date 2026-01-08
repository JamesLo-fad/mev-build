// Circuit Breaker System
// Automatic safety mechanism to halt strategies when risk limits are breached

use std::time::{Duration, Instant};
use tracing::{warn, error, info};

/// Circuit breaker state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitBreakerState {
    Closed,   // Normal operation
    Open,     // Breaker triggered, strategy halted
    HalfOpen, // Testing if conditions improved
}

/// Circuit breaker configuration
#[derive(Debug, Clone)]
pub struct CircuitBreakerConfig {
    // Loss limits
    pub max_loss_per_hour_eth: f64,
    pub max_consecutive_losses: u32,
    pub max_drawdown_eth: f64,

    // Success rate limits
    pub min_success_rate: f64,
    pub min_sample_size: u64,

    // Recovery settings
    pub cooldown_duration: Duration,
    pub test_transaction_count: u32,
}

impl Default for CircuitBreakerConfig {
    fn default() -> Self {
        Self {
            max_loss_per_hour_eth: 1.0,
            max_consecutive_losses: 10,
            max_drawdown_eth: 2.0,
            min_success_rate: 0.05,
            min_sample_size: 20,
            cooldown_duration: Duration::from_secs(600), // 10 minutes
            test_transaction_count: 5,
        }
    }
}

/// Circuit breaker for a strategy
pub struct CircuitBreaker {
    config: CircuitBreakerConfig,
    state: CircuitBreakerState,

    // Tracking
    consecutive_losses: u32,
    hourly_loss: f64,
    hourly_loss_window_start: Instant,
    trip_time: Option<Instant>,
    test_successes: u32,
    test_attempts: u32,
}

impl CircuitBreaker {
    pub fn new(config: CircuitBreakerConfig) -> Self {
        Self {
            config,
            state: CircuitBreakerState::Closed,
            consecutive_losses: 0,
            hourly_loss: 0.0,
            hourly_loss_window_start: Instant::now(),
            trip_time: None,
            test_successes: 0,
            test_attempts: 0,
        }
    }

    /// Check if strategy should be allowed to execute
    pub fn should_allow_execution(&mut self) -> bool {
        match self.state {
            CircuitBreakerState::Closed => true,
            CircuitBreakerState::Open => {
                // Check if cooldown period has elapsed
                if let Some(trip_time) = self.trip_time {
                    if trip_time.elapsed() >= self.config.cooldown_duration {
                        info!("Circuit breaker cooldown complete, entering half-open state");
                        self.state = CircuitBreakerState::HalfOpen;
                        self.test_successes = 0;
                        self.test_attempts = 0;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
            CircuitBreakerState::HalfOpen => {
                // Allow limited testing
                self.test_attempts < self.config.test_transaction_count
            }
        }
    }

    /// Record transaction result
    pub fn record_transaction(&mut self, profit: f64, success: bool) {
        // Update hourly loss window
        if self.hourly_loss_window_start.elapsed() >= Duration::from_secs(3600) {
            self.hourly_loss = 0.0;
            self.hourly_loss_window_start = Instant::now();
        }

        if success {
            self.consecutive_losses = 0;
            if self.state == CircuitBreakerState::HalfOpen {
                self.test_successes += 1;
                self.test_attempts += 1;

                // Check if we can close the breaker
                if self.test_attempts >= self.config.test_transaction_count {
                    let test_success_rate = self.test_successes as f64 / self.test_attempts as f64;
                    if test_success_rate >= self.config.min_success_rate {
                        info!("Circuit breaker test successful, closing breaker");
                        self.state = CircuitBreakerState::Closed;
                        self.trip_time = None;
                    } else {
                        warn!("Circuit breaker test failed, reopening breaker");
                        self.state = CircuitBreakerState::Open;
                        self.trip_time = Some(Instant::now());
                    }
                }
            }
        } else {
            self.consecutive_losses += 1;
            let loss = profit.abs();
            self.hourly_loss += loss;

            if self.state == CircuitBreakerState::HalfOpen {
                self.test_attempts += 1;
            }

            // Check trip conditions
            self.check_trip_conditions();
        }
    }

    fn check_trip_conditions(&mut self) {
        let mut should_trip = false;
        let mut reason = String::new();

        if self.consecutive_losses >= self.config.max_consecutive_losses {
            should_trip = true;
            reason = format!("Consecutive losses: {}", self.consecutive_losses);
        } else if self.hourly_loss >= self.config.max_loss_per_hour_eth {
            should_trip = true;
            reason = format!("Hourly loss: {:.4} ETH", self.hourly_loss);
        }

        if should_trip && self.state == CircuitBreakerState::Closed {
            error!("🚨 CIRCUIT BREAKER TRIGGERED: {}", reason);
            self.state = CircuitBreakerState::Open;
            self.trip_time = Some(Instant::now());
        }
    }

    /// Get current state
    pub fn get_state(&self) -> CircuitBreakerState {
        self.state
    }

    /// Manually reset circuit breaker
    pub fn manual_reset(&mut self) {
        warn!("Circuit breaker manually reset");
        self.state = CircuitBreakerState::Closed;
        self.consecutive_losses = 0;
        self.hourly_loss = 0.0;
        self.trip_time = None;
    }

    /// Get status information
    pub fn get_status(&self) -> CircuitBreakerStatus {
        CircuitBreakerStatus {
            state: self.state,
            consecutive_losses: self.consecutive_losses,
            hourly_loss_eth: self.hourly_loss,
            time_until_test: self.trip_time.map(|t| {
                let elapsed = t.elapsed();
                if elapsed < self.config.cooldown_duration {
                    self.config.cooldown_duration - elapsed
                } else {
                    Duration::from_secs(0)
                }
            }),
        }
    }
}

/// Circuit breaker status for monitoring
#[derive(Debug, Clone)]
pub struct CircuitBreakerStatus {
    pub state: CircuitBreakerState,
    pub consecutive_losses: u32,
    pub hourly_loss_eth: f64,
    pub time_until_test: Option<Duration>,
}
