// Solana Common Configuration and Utilities

use anyhow::Result;
use std::str::FromStr;

/// Solana cluster types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SolanaCluster {
    Mainnet,
    Devnet,
    Testnet,
}

impl FromStr for SolanaCluster {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "mainnet" | "mainnet-beta" => Ok(Self::Mainnet),
            "devnet" => Ok(Self::Devnet),
            "testnet" => Ok(Self::Testnet),
            _ => anyhow::bail!("Unknown Solana cluster: {}", s),
        }
    }
}

/// Solana-specific configuration
#[derive(Debug, Clone)]
pub struct SolanaConfig {
    pub rpc_url: String,
    pub ws_url: String,
    pub cluster: SolanaCluster,
    pub wallet_path: Option<String>,
    pub commitment: String,
}

impl SolanaConfig {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            rpc_url: std::env::var("SOLANA_RPC_URL")
                .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string()),
            ws_url: std::env::var("SOLANA_WS_URL")
                .unwrap_or_else(|_| "wss://api.mainnet-beta.solana.com".to_string()),
            cluster: std::env::var("SOLANA_CLUSTER")
                .unwrap_or_else(|_| "mainnet".to_string())
                .parse()
                .unwrap_or(SolanaCluster::Mainnet),
            wallet_path: std::env::var("SOLANA_WALLET_PATH").ok(),
            commitment: std::env::var("SOLANA_COMMITMENT")
                .unwrap_or_else(|_| "confirmed".to_string()),
        })
    }

    pub fn validate_cluster(&self) -> Result<String> {
        Ok(match self.cluster {
            SolanaCluster::Mainnet => "Solana Mainnet".to_string(),
            SolanaCluster::Devnet => "Solana Devnet".to_string(),
            SolanaCluster::Testnet => "Solana Testnet".to_string(),
        })
    }
}

/// Solana DEX identifiers
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SolanaDEX {
    Raydium,
    Orca,
    Serum,
    Jupiter, // Aggregator
}

/// Solana lending protocol identifiers
#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
pub enum LendingProtocol {
    Solend,
    MangoMarkets,
    Drift,
    MarginFi,
}

/// Common Solana token addresses (Mainnet)
pub mod tokens {
    /// SOL (native)
    pub const SOL: &str = "So11111111111111111111111111111111111111112";

    /// USDC (Solana)
    pub const USDC: &str = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";

    /// USDT (Solana)
    pub const USDT: &str = "Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB";

    /// RAY (Raydium)
    pub const RAY: &str = "4k3Dyjzvzp8eMZWUXbBCjEvwSkkk59S5iCNLY3QrkX6R";

    /// ORCA
    pub const ORCA: &str = "orcaEKTdK7LKz57vaAYr9QeNsVEPfiu6QeMU1kektZE";
}

/// Common Solana program addresses
pub mod programs {
    /// Raydium AMM Program
    pub const RAYDIUM_AMM: &str = "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8";

    /// Orca Program
    pub const ORCA: &str = "9W959DqEETiGZocYWCQPaJ6sBmUzgfxXfqGeTEdp3aQP";

    /// Serum DEX Program
    pub const SERUM_DEX: &str = "9xQeWvG816bUx9EPjHmaT23yvVM2ZWbrrpZb9PusVFin";

    /// Solend Program
    pub const SOLEND: &str = "So1endDq2YkqhipRh3WViPa8hdiSpxWy6z3Z6tMCpAo";

    /// Mango Markets Program
    pub const MANGO: &str = "mv3ekLzLbnVPNxjSKvqBpU3ZeZXPQdEC3bp5MDEBG68";
}

/// Solana transaction fee (approximate, in lamports)
pub const TYPICAL_TX_FEE_LAMPORTS: u64 = 5_000; // ~0.000005 SOL

/// Solana block time (approximate, in milliseconds)
pub const BLOCK_TIME_MS: u64 = 400;
