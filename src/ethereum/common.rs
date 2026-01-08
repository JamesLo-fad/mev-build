// Ethereum Common Configuration and Utilities

use ethers::prelude::*;
use std::sync::Arc;
use anyhow::Result;

/// Supported Ethereum Chain IDs
pub const ETHEREUM_MAINNET: u64 = 1;
pub const GOERLI_TESTNET: u64 = 5;
pub const SEPOLIA_TESTNET: u64 = 11155111;

/// Ethereum-specific configuration
#[derive(Debug, Clone)]
pub struct EthereumConfig {
    pub https_url: String,
    pub wss_url: String,
    pub chain_id: u64,
    pub bot_address: Option<Address>,
    pub private_key: Option<String>,
    pub flashbots_enabled: bool,
}

impl EthereumConfig {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            https_url: std::env::var("ETH_HTTPS_URL")
                .or_else(|_| std::env::var("HTTPS_URL"))
                .unwrap_or_else(|_| "http://localhost:8545".to_string()),
            wss_url: std::env::var("ETH_WSS_URL")
                .or_else(|_| std::env::var("WSS_URL"))
                .unwrap_or_else(|_| "ws://localhost:8546".to_string()),
            chain_id: 1, // Will be validated at runtime
            bot_address: std::env::var("BOT_ADDRESS")
                .ok()
                .and_then(|s| s.parse().ok()),
            private_key: std::env::var("PRIVATE_KEY").ok(),
            flashbots_enabled: std::env::var("FLASHBOTS_ENABLED")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
        })
    }

    pub fn validate_chain(&self) -> Result<String> {
        match self.chain_id {
            ETHEREUM_MAINNET => Ok("Ethereum Mainnet".to_string()),
            GOERLI_TESTNET => Ok("Goerli Testnet".to_string()),
            SEPOLIA_TESTNET => Ok("Sepolia Testnet".to_string()),
            other => anyhow::bail!("Unsupported Ethereum chain ID: {}", other),
        }
    }
}

/// Ethereum provider wrapper
pub struct EthereumProvider {
    pub http: Arc<Provider<Http>>,
    pub ws: Option<Arc<Provider<Ws>>>,
}

impl EthereumProvider {
    pub async fn new(config: &EthereumConfig) -> Result<Self> {
        // HTTP provider
        let http = Provider::<Http>::try_from(&config.https_url)?;
        let http = Arc::new(http);

        // WebSocket provider (for mempool monitoring)
        let ws = if !config.wss_url.is_empty() {
            match Ws::connect(&config.wss_url).await {
                Ok(ws) => Some(Arc::new(Provider::new(ws))),
                Err(e) => {
                    tracing::warn!("Failed to connect to WebSocket: {}. Mempool monitoring disabled.", e);
                    None
                }
            }
        } else {
            None
        };

        Ok(Self { http, ws })
    }

    pub async fn validate_chain_id(&self) -> Result<u64> {
        let chain_id = self.http.get_chainid().await?;
        Ok(chain_id.as_u64())
    }
}

/// Uniswap V2 Router address (Ethereum mainnet)
pub const UNISWAP_V2_ROUTER: &str = "0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D";

/// WETH address (Ethereum mainnet)
pub const WETH_ADDRESS: &str = "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2";

/// Uniswap V2 Factory address
pub const UNISWAP_V2_FACTORY: &str = "0x5C69bEe701ef814a2B6a3EDD4B1652CB9cc5aA6f";
