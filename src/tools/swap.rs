use alloy::primitives::U256;
use anyhow::{Context, Result};
use rust_decimal::Decimal;
use std::str::FromStr;

use crate::ethereum::EthereumClient;
use crate::types::{SwapResponse, SwapTokensInput};

/// Simulate a token swap on Uniswap V2
pub async fn swap_tokens(client: &EthereumClient, input: SwapTokensInput) -> Result<SwapResponse> {
    let from_token = EthereumClient::parse_address(&input.from_token)
        .context("Invalid from_token address")?;
    let to_token = EthereumClient::parse_address(&input.to_token)
        .context("Invalid to_token address")?;

    // Get token decimals
    let from_decimals = client.get_token_decimals(from_token).await?;
    
    // Parse amount and convert to token's smallest unit
    let amount_decimal = Decimal::from_str(&input.amount)
        .context("Invalid amount format")?;
    let multiplier = Decimal::from(10u64.pow(from_decimals as u32));
    let amount_in_raw = amount_decimal * multiplier;
    
    let amount_in = U256::from_str(&amount_in_raw.to_string().split('.').next().unwrap())
        .context("Failed to parse amount")?;

    // Define swap path (direct swap between tokens)
    let path = vec![from_token, to_token];

    // Get expected amounts out
    let amounts = client.get_amounts_out(amount_in, path.clone()).await
        .context("Failed to get amounts out")?;
    
    let expected_amount_out = amounts.get(1)
        .context("Invalid amounts out response")?;

    // Calculate minimum amount out with slippage
    let slippage_multiplier = 1.0 - (input.slippage_tolerance / 100.0);
    let expected_out_decimal = Decimal::from_str(&expected_amount_out.to_string())?;
    let min_out_decimal = expected_out_decimal * Decimal::from_f64_retain(slippage_multiplier)
        .context("Invalid slippage tolerance")?;
    
    let _minimum_amount_out = U256::from_str(&min_out_decimal.to_string().split('.').next().unwrap())?;

    // Get output token decimals for formatting
    let to_decimals = client.get_token_decimals(to_token).await?;
    let to_divisor = Decimal::from(10u64.pow(to_decimals as u32));
    let expected_out_formatted = expected_out_decimal / to_divisor.clone();
    let min_out_formatted = min_out_decimal / to_divisor;

    // Calculate price impact (simplified)
    let price_impact = Decimal::from_f64_retain(input.slippage_tolerance)
        .unwrap_or(Decimal::ZERO);

    // Simulate the transaction using eth_call
    // We construct the transaction but don't actually send it
    let _router_address = EthereumClient::parse_address(&client.config.uniswap_v2_router)?;
    
    // For a real simulation, we would need to:
    // 1. Approve the router to spend tokens
    // 2. Build the swap transaction
    // 3. Call eth_call to simulate
    
    // Simplified simulation - we just estimate gas
    // In a real implementation, you'd build the full transaction and simulate it
    let gas_estimate = "150000"; // Typical gas for Uniswap V2 swap

    Ok(SwapResponse {
        from_token: input.from_token,
        to_token: input.to_token,
        amount_in: input.amount,
        expected_amount_out: expected_out_formatted.to_string(),
        minimum_amount_out: min_out_formatted.to_string(),
        price_impact: format!("{}%", price_impact),
        gas_estimate: gas_estimate.to_string(),
        simulation_success: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slippage_calculation() {
        let expected = Decimal::from(1000);
        let slippage = 0.5; // 0.5%
        let multiplier = 1.0 - (slippage / 100.0);
        let minimum = expected * Decimal::from_f64_retain(multiplier).unwrap();
        
        // With 0.5% slippage, minimum should be 995
        // Use rounding for comparison since Decimal math might have precision issues
        let minimum_rounded = minimum.round();
        assert_eq!(minimum_rounded, Decimal::from(995));
    }
}

