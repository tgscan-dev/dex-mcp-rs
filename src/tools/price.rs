use anyhow::{Context, Result};
use rust_decimal::Decimal;
use std::str::FromStr;

use crate::ethereum::EthereumClient;
use crate::types::{GetTokenPriceInput, TokenPriceResponse};

/// Get token price from Uniswap V2 pool reserves
pub async fn get_token_price(
    client: &EthereumClient,
    input: GetTokenPriceInput,
) -> Result<TokenPriceResponse> {
    let token_address =
        EthereumClient::parse_address(&input.token_address).context("Invalid token address")?;

    let weth_address = EthereumClient::parse_address(&client.config.weth_address)?;

    // Get the pair address for token/WETH
    let pair_address = client
        .get_pair_address(token_address, weth_address)
        .await
        .context("Failed to get pair address")?;

    // Get reserves from the pair
    let (reserve0, reserve1, token0, _token1) = client.get_pair_reserves(pair_address).await?;

    // Determine which reserve corresponds to which token
    let (token_reserve, weth_reserve) = if token0 == token_address {
        (reserve0, reserve1)
    } else {
        (reserve1, reserve0)
    };

    // Get token decimals
    let token_decimals = client.get_token_decimals(token_address).await?;

    // Calculate price: price = weth_reserve / token_reserve
    // Adjust for decimals (both tokens might have different decimals)
    let token_reserve_decimal = Decimal::from_str(&token_reserve.to_string())?;
    let weth_reserve_decimal = Decimal::from_str(&weth_reserve.to_string())?;

    // Both WETH and most tokens have 18 decimals, but let's be precise
    let token_divisor = Decimal::from(10u64.pow(token_decimals as u32));
    let weth_divisor = Decimal::from(10u64.pow(18)); // WETH always has 18 decimals

    let token_reserve_normalized = token_reserve_decimal / token_divisor;
    let weth_reserve_normalized = weth_reserve_decimal / weth_divisor;

    let price_in_eth = if token_reserve_normalized > Decimal::ZERO {
        weth_reserve_normalized / token_reserve_normalized
    } else {
        Decimal::ZERO
    };

    // Get USD price by getting ETH/USDC price
    let usdc_address = EthereumClient::parse_address(&client.config.usdc_address)?;
    let price_in_usd = match get_eth_price_in_usd(client, weth_address, usdc_address).await {
        Ok(eth_usd_price) => Some((price_in_eth * eth_usd_price).to_string()),
        Err(_) => None,
    };

    Ok(TokenPriceResponse {
        token_address: input.token_address,
        price_in_eth: price_in_eth.to_string(),
        price_in_usd,
        pair_address: format!("{:?}", pair_address),
    })
}

/// Helper function to get ETH price in USD from WETH/USDC pool
async fn get_eth_price_in_usd(
    client: &EthereumClient,
    weth_address: alloy::primitives::Address,
    usdc_address: alloy::primitives::Address,
) -> Result<Decimal> {
    let pair_address = client.get_pair_address(weth_address, usdc_address).await?;
    let (reserve0, reserve1, token0, _token1) = client.get_pair_reserves(pair_address).await?;

    let (weth_reserve, usdc_reserve) = if token0 == weth_address {
        (reserve0, reserve1)
    } else {
        (reserve1, reserve0)
    };

    let weth_reserve_decimal = Decimal::from_str(&weth_reserve.to_string())?;
    let usdc_reserve_decimal = Decimal::from_str(&usdc_reserve.to_string())?;

    // WETH has 18 decimals, USDC has 6 decimals
    let weth_divisor = Decimal::from(10u64.pow(18));
    let usdc_divisor = Decimal::from(10u64.pow(6));

    let weth_reserve_normalized = weth_reserve_decimal / weth_divisor;
    let usdc_reserve_normalized = usdc_reserve_decimal / usdc_divisor;

    let eth_price = if weth_reserve_normalized > Decimal::ZERO {
        usdc_reserve_normalized / weth_reserve_normalized
    } else {
        Decimal::ZERO
    };

    Ok(eth_price)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_price_calculation() {
        // Example: 10 ETH and 30000 USDC in pool
        let weth_reserve = Decimal::from(10);
        let usdc_reserve = Decimal::from(30000);
        let price = usdc_reserve / weth_reserve;
        assert_eq!(price, Decimal::from(3000));
    }
}
