// Common Constants for MEV Bot
// Configuration values, addresses, and limits

use ethers::types::{Address, U256};
use std::str::FromStr;

/// Wrapped ETH (WETH) address on Ethereum mainnet
pub const WETH_ADDRESS: &str = "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2";

/// Uniswap V2 Router address
pub const UNISWAP_V2_ROUTER: &str = "0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D";

/// Uniswap V2 Factory address
pub const UNISWAP_V2_FACTORY: &str = "0x5C69bEe701ef814a2B6a3EDD4B1652CB9cc5aA6f";

/// Minimum profit threshold in ETH (0.01 ETH)
pub const MIN_PROFIT_ETH: f64 = 0.01;

/// Maximum gas price in Gwei (300 Gwei)
pub const MAX_GAS_PRICE_GWEI: u64 = 300;

/// Default gas limit for sandwich transactions
pub const DEFAULT_GAS_LIMIT: u64 = 500_000;

/// Block confirmation requirement
pub const BLOCK_CONFIRMATIONS: u64 = 1;

/// Maximum slippage tolerance (1%)
pub const MAX_SLIPPAGE_PERCENT: f64 = 1.0;

/// Flashbots relay URLs
pub const FLASHBOTS_RELAY_MAINNET: &str = "https://relay.flashbots.net";
pub const FLASHBOTS_RELAY_GOERLI: &str = "https://relay-goerli.flashbots.net";
pub const FLASHBOTS_RELAY_SEPOLIA: &str = "https://relay-sepolia.flashbots.net";

/// Builder relay URLs (additional to Flashbots)
pub const BUILDER_RELAYS: &[&str] = &[
    "https://relay.flashbots.net",
    "https://builder0x69.io",
    "https://rpc.beaverbuild.org",
    "https://rsync-builder.xyz",
];

/// Chain IDs
pub const CHAIN_ID_MAINNET: u64 = 1;
pub const CHAIN_ID_GOERLI: u64 = 5;
pub const CHAIN_ID_SEPOLIA: u64 = 11155111;
pub const CHAIN_ID_HOLESKY: u64 = 17000;

/// Helper function to get WETH address as Address type
pub fn weth_address() -> Address {
    Address::from_str(WETH_ADDRESS).expect("Invalid WETH address")
}

/// Helper function to get Uniswap V2 Factory address
pub fn uniswap_v2_factory() -> Address {
    Address::from_str(UNISWAP_V2_FACTORY).expect("Invalid factory address")
}

/// Helper function to get Uniswap V2 Router address
pub fn uniswap_v2_router() -> Address {
    Address::from_str(UNISWAP_V2_ROUTER).expect("Invalid router address")
}

/// Get Flashbots relay URL for chain
pub fn flashbots_relay_url(chain_id: u64) -> &'static str {
    match chain_id {
        CHAIN_ID_MAINNET => FLASHBOTS_RELAY_MAINNET,
        CHAIN_ID_GOERLI => FLASHBOTS_RELAY_GOERLI,
        CHAIN_ID_SEPOLIA => FLASHBOTS_RELAY_SEPOLIA,
        _ => FLASHBOTS_RELAY_MAINNET, // Default to mainnet
    }
}

/// Convert ETH to Wei
pub fn eth_to_wei(eth: f64) -> U256 {
    let wei = eth * 1e18;
    U256::from(wei as u128)
}

/// Convert Wei to ETH
pub fn wei_to_eth(wei: U256) -> f64 {
    wei.as_u128() as f64 / 1e18
}

/// Convert Gwei to Wei
pub fn gwei_to_wei(gwei: u64) -> U256 {
    U256::from(gwei) * U256::from(1_000_000_000u64)
}
