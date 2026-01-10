// DEX Pool Management
// Manages Uniswap V2 pool information and reserves

use anyhow::Result;
use ethers::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Uniswap V2 pair information
#[derive(Debug, Clone)]
pub struct PairInfo {
    pub address: Address,
    pub token0: Address,
    pub token1: Address,
    pub reserve0: U256,
    pub reserve1: U256,
    pub last_update: u64,
}

/// Pool manager with caching
pub struct PoolManager {
    cache: Arc<RwLock<HashMap<Address, PairInfo>>>,
    provider: Arc<Provider<Http>>,
    factory: Address,
}

impl PoolManager {
    /// Create new pool manager
    pub fn new(provider: Arc<Provider<Http>>, factory: Address) -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
            provider,
            factory,
        }
    }

    /// Get pair address for two tokens
    pub async fn get_pair(&self, token_a: Address, token_b: Address) -> Result<Address> {
        abigen!(
            IUniswapV2Factory,
            r#"[
                function getPair(address tokenA, address tokenB) external view returns (address pair)
            ]"#
        );

        let factory = IUniswapV2Factory::new(self.factory, self.provider.clone());
        let pair = factory.get_pair(token_a, token_b).call().await?;

        Ok(pair)
    }

    /// Get pair info with reserves
    pub async fn get_pair_info(&self, pair_address: Address) -> Result<PairInfo> {
        abigen!(
            IUniswapV2Pair,
            r#"[
                function token0() external view returns (address)
                function token1() external view returns (address)
                function getReserves() external view returns (uint112 reserve0, uint112 reserve1, uint32 blockTimestampLast)
            ]"#
        );

        let pair = IUniswapV2Pair::new(pair_address, self.provider.clone());

        let token0 = pair.token_0().call().await?;
        let token1 = pair.token_1().call().await?;
        let (reserve0, reserve1, timestamp) = pair.get_reserves().call().await?;

        Ok(PairInfo {
            address: pair_address,
            token0,
            token1,
            reserve0: U256::from(reserve0),
            reserve1: U256::from(reserve1),
            last_update: timestamp as u64,
        })
    }

    /// Calculate output amount given input (Uniswap V2 formula)
    pub fn get_amount_out(
        &self,
        amount_in: U256,
        reserve_in: U256,
        reserve_out: U256,
    ) -> U256 {
        if amount_in.is_zero() || reserve_in.is_zero() || reserve_out.is_zero() {
            return U256::zero();
        }

        let amount_in_with_fee = amount_in * U256::from(997);
        let numerator = amount_in_with_fee * reserve_out;
        let denominator = (reserve_in * U256::from(1000)) + amount_in_with_fee;

        numerator / denominator
    }
}
