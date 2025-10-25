use anyhow::{Context, Result};
use rust_decimal::Decimal;
use std::str::FromStr;

use crate::ethereum::EthereumClient;
use crate::types::{BalanceResponse, GetBalanceInput};

/// Get balance for ETH or ERC20 tokens
pub async fn get_balance(client: &EthereumClient, input: GetBalanceInput) -> Result<BalanceResponse> {
    let address = EthereumClient::parse_address(&input.address)
        .context("Invalid wallet address")?;

    if let Some(token_addr_str) = input.token_address {
        // ERC20 token balance
        let token_address = EthereumClient::parse_address(&token_addr_str)
            .context("Invalid token address")?;

        let balance = client.get_token_balance(token_address, address).await?;
        let decimals = client.get_token_decimals(token_address).await?;
        let symbol = client.get_token_symbol(token_address).await.ok();

        // Format balance with decimals
        let balance_str = balance.to_string();
        let balance_decimal = Decimal::from_str(&balance_str)?;
        let divisor = Decimal::from(10u64.pow(decimals as u32));
        let formatted = balance_decimal / divisor;

        Ok(BalanceResponse {
            address: input.address,
            token_address: Some(token_addr_str),
            balance_raw: balance_str,
            balance_formatted: formatted.to_string(),
            decimals,
            symbol,
        })
    } else {
        // ETH balance
        let balance = client.get_eth_balance(address).await?;
        let balance_str = balance.to_string();
        
        // ETH has 18 decimals
        let balance_decimal = Decimal::from_str(&balance_str)?;
        let divisor = Decimal::from(10u64.pow(18));
        let formatted = balance_decimal / divisor;

        Ok(BalanceResponse {
            address: input.address,
            token_address: None,
            balance_raw: balance_str,
            balance_formatted: formatted.to_string(),
            decimals: 18,
            symbol: Some("ETH".to_string()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_balance_formatting() {
        let balance_str = "1000000000000000000"; // 1 ETH in wei
        let balance_decimal = Decimal::from_str(balance_str).unwrap();
        let divisor = Decimal::from(10u64.pow(18));
        let formatted = balance_decimal / divisor;
        assert_eq!(formatted.to_string(), "1");
    }
}

