pub mod contracts;

use alloy::network::EthereumWallet;
use alloy::primitives::{Address, U256};
use alloy::providers::{Provider, ProviderBuilder, RootProvider};
use alloy::signers::local::PrivateKeySigner;
use alloy::transports::http::{Client, Http};
use anyhow::{Context, Result};
use std::str::FromStr;

use crate::config::Config;
use contracts::*;

pub type EthProvider = RootProvider<Http<Client>>;

/// Ethereum client wrapper
#[derive(Clone)]
pub struct EthereumClient {
    pub provider: EthProvider,
    pub wallet: EthereumWallet,
    pub config: Config,
}

impl EthereumClient {
    /// Create a new Ethereum client
    pub async fn new(config: Config) -> Result<Self> {
        // Setup signer from private key
        let private_key = config.private_key.trim_start_matches("0x");
        let signer = PrivateKeySigner::from_str(private_key)
            .context("Failed to parse private key")?;
        
        let wallet = EthereumWallet::from(signer);

        // Create provider
        let provider = ProviderBuilder::new()
            .on_http(config.rpc_url.parse().context("Invalid RPC URL")?);

        Ok(Self {
            provider,
            wallet,
            config,
        })
    }

    /// Get the signer address
    pub fn signer_address(&self) -> Address {
        self.wallet.default_signer().address()
    }

    /// Parse address from string
    pub fn parse_address(addr: &str) -> Result<Address> {
        let addr = addr.trim_start_matches("0x");
        Address::from_str(addr).context("Invalid address format")
    }

    /// Get ETH balance for an address
    pub async fn get_eth_balance(&self, address: Address) -> Result<U256> {
        self.provider
            .get_balance(address)
            .await
            .context("Failed to get ETH balance")
    }

    /// Get ERC20 token balance
    pub async fn get_token_balance(&self, token_address: Address, account: Address) -> Result<U256> {
        let contract = ERC20::new(token_address, &self.provider);
        let balance = contract.balanceOf(account).call().await?;
        Ok(balance._0)
    }

    /// Get ERC20 token decimals
    pub async fn get_token_decimals(&self, token_address: Address) -> Result<u8> {
        let contract = ERC20::new(token_address, &self.provider);
        let decimals = contract.decimals().call().await?;
        Ok(decimals._0)
    }

    /// Get ERC20 token symbol
    pub async fn get_token_symbol(&self, token_address: Address) -> Result<String> {
        let contract = ERC20::new(token_address, &self.provider);
        let symbol = contract.symbol().call().await?;
        Ok(symbol._0)
    }

    /// Get Uniswap V2 pair address for two tokens
    pub async fn get_pair_address(&self, token_a: Address, token_b: Address) -> Result<Address> {
        let factory_address = Self::parse_address(&self.config.uniswap_v2_factory)?;
        let factory = UniswapV2Factory::new(factory_address, &self.provider);
        
        let pair = factory.getPair(token_a, token_b).call().await?;
        
        if pair.pair == Address::ZERO {
            anyhow::bail!("No Uniswap V2 pair found for these tokens");
        }
        
        Ok(pair.pair)
    }

    /// Get reserves from a Uniswap V2 pair
    pub async fn get_pair_reserves(&self, pair_address: Address) -> Result<(U256, U256, Address, Address)> {
        let pair = UniswapV2Pair::new(pair_address, &self.provider);
        
        let reserves = pair.getReserves().call().await?;
        let token0 = pair.token0().call().await?._0;
        let token1 = pair.token1().call().await?._0;
        
        Ok((
            U256::from(reserves.reserve0),
            U256::from(reserves.reserve1),
            token0,
            token1,
        ))
    }

    /// Get amounts out for a swap using Uniswap V2 Router
    pub async fn get_amounts_out(&self, amount_in: U256, path: Vec<Address>) -> Result<Vec<U256>> {
        let router_address = Self::parse_address(&self.config.uniswap_v2_router)?;
        let router = UniswapV2Router02::new(router_address, &self.provider);
        
        let amounts = router.getAmountsOut(amount_in, path).call().await?;
        Ok(amounts.amounts)
    }
}

