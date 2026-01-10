// Common Utility Functions
// Logging, formatting, and helper functions

use anyhow::Result;
use colored::Colorize;
use fern::colors::{Color, ColoredLevelConfig};
use log::LevelFilter;

/// Setup colored logging with fern
pub fn setup_logger() -> Result<()> {
    let colors = ColoredLevelConfig::new()
        .error(Color::Red)
        .warn(Color::Yellow)
        .info(Color::Green)
        .debug(Color::Blue)
        .trace(Color::Magenta);

    fern::Dispatch::new()
        .format(move |out, message, record| {
            out.finish(format_args!(
                "{} [{}] {}",
                chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
                colors.color(record.level()),
                message
            ))
        })
        .level(log::LevelFilter::Info)
        .level_for("ethers", LevelFilter::Warn)
        .level_for("tokio", LevelFilter::Warn)
        .chain(std::io::stdout())
        .chain(fern::log_file("logs/bot.log")?)
        .apply()?;

    Ok(())
}

/// Format ETH amount with proper decimals
pub fn format_eth(wei: ethers::types::U256) -> String {
    let eth = wei.as_u128() as f64 / 1e18;
    format!("{:.6} ETH", eth)
}

/// Format USD amount
pub fn format_usd(amount: f64) -> String {
    format!("${:.2}", amount)
}

/// Format percentage
pub fn format_percent(value: f64) -> String {
    format!("{:.2}%", value * 100.0)
}

/// Format gas price in Gwei
pub fn format_gas_price(wei: ethers::types::U256) -> String {
    let gwei = wei.as_u128() as f64 / 1e9;
    format!("{:.2} Gwei", gwei)
}

/// Print success message
pub fn print_success(msg: &str) {
    println!("{}", msg.green());
}

/// Print error message
pub fn print_error(msg: &str) {
    eprintln!("{}", msg.red());
}

/// Print warning message
pub fn print_warning(msg: &str) {
    println!("{}", msg.yellow());
}

/// Print info message
pub fn print_info(msg: &str) {
    println!("{}", msg.cyan());
}

/// Calculate profit percentage
pub fn calculate_profit_percent(cost: f64, revenue: f64) -> f64 {
    if cost == 0.0 {
        return 0.0;
    }
    ((revenue - cost) / cost) * 100.0
}

/// Check if debug mode is enabled
pub fn is_debug_mode() -> bool {
    std::env::var("DEBUG")
        .unwrap_or_else(|_| "false".to_string())
        .to_lowercase()
        == "true"
}

/// Get environment variable or default
pub fn get_env_or_default(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}
