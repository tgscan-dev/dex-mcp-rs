use anyhow::{Context, Result};
use std::env;

/// Configuration for the Ethereum MCP server
#[derive(Debug, Clone)]
pub struct Config {
    pub rpc_url: String,
    pub private_key: String,
    pub uniswap_v2_router: String,
    pub uniswap_v2_factory: String,
    pub weth_address: String,
    pub usdc_address: String,
}

impl Config {
    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok(); // Load .env file if present

        Ok(Config {
            rpc_url: env::var("RPC_URL")
                .context("RPC_URL must be set")?,
            private_key: env::var("PRIVATE_KEY")
                .context("PRIVATE_KEY must be set")?,
            uniswap_v2_router: env::var("UNISWAP_V2_ROUTER")
                .unwrap_or_else(|_| "0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D".to_string()),
            uniswap_v2_factory: env::var("UNISWAP_V2_FACTORY")
                .unwrap_or_else(|_| "0x5C69bEe701ef814a2B6a3EDD4B1652CB9cc5aA6f".to_string()),
            weth_address: env::var("WETH_ADDRESS")
                .unwrap_or_else(|_| "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2".to_string()),
            usdc_address: env::var("USDC_ADDRESS")
                .unwrap_or_else(|_| "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string()),
        })
    }
}

