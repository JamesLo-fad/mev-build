// Token Information Management
// Caches token metadata (decimals, symbols) for performance

use anyhow::Result;
use ethers::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Token information
#[derive(Debug, Clone)]
pub struct TokenInfo {
    pub address: Address,
    pub symbol: String,
    pub decimals: u8,
    pub name: String,
}

/// Token manager with caching
pub struct TokenManager {
    cache: Arc<RwLock<HashMap<Address, TokenInfo>>>,
    provider: Arc<Provider<Http>>,
}

impl TokenManager {
    /// Create new token manager
    pub fn new(provider: Arc<Provider<Http>>) -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
            provider,
        }
    }

    /// Get token info (with caching)
    pub async fn get_token_info(&self, address: Address) -> Result<TokenInfo> {
        // Check cache first
        {
            let cache = self.cache.read().await;
            if let Some(info) = cache.get(&address) {
                return Ok(info.clone());
            }
        }

        // Fetch from blockchain
        let info = self.fetch_token_info(address).await?;

        // Update cache
        {
            let mut cache = self.cache.write().await;
            cache.insert(address, info.clone());
        }

        Ok(info)
    }

    /// Fetch token info from blockchain
    async fn fetch_token_info(&self, address: Address) -> Result<TokenInfo> {
        // ERC20 ABI for basic token info
        abigen!(
            ERC20,
            r#"[
                function symbol() external view returns (string)
                function decimals() external view returns (uint8)
                function name() external view returns (string)
            ]"#
        );

        let contract = ERC20::new(address, self.provider.clone());

        let symbol = contract.symbol().call().await.unwrap_or_else(|_| "UNKNOWN".to_string());
        let decimals = contract.decimals().call().await.unwrap_or(18);
        let name = contract.name().call().await.unwrap_or_else(|_| "Unknown Token".to_string());

        Ok(TokenInfo {
            address,
            symbol,
            decimals,
            name,
        })
    }

    /// Pre-load common tokens
    pub async fn preload_common_tokens(&self) -> Result<()> {
        let common_tokens = vec![
            "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2", // WETH
            "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48", // USDC
            "0xdAC17F958D2ee523a2206206994597C13D831ec7", // USDT
            "0x6B175474E89094C44Da98b954EedeAC495271d0F", // DAI
        ];

        for addr_str in common_tokens {
            if let Ok(addr) = addr_str.parse() {
                let _ = self.get_token_info(addr).await;
            }
        }

        Ok(())
    }
}
