use serde::{Deserialize, Serialize};

/// Response for get_balance tool
#[derive(Debug, Serialize, Deserialize)]
pub struct BalanceResponse {
    pub address: String,
    pub token_address: Option<String>,
    pub balance_raw: String,
    pub balance_formatted: String,
    pub decimals: u8,
    pub symbol: Option<String>,
}

/// Response for get_token_price tool
#[derive(Debug, Serialize, Deserialize)]
pub struct TokenPriceResponse {
    pub token_address: String,
    pub price_in_eth: String,
    pub price_in_usd: Option<String>,
    pub pair_address: String,
}

/// Response for swap_tokens tool
#[derive(Debug, Serialize, Deserialize)]
pub struct SwapResponse {
    pub from_token: String,
    pub to_token: String,
    pub amount_in: String,
    pub expected_amount_out: String,
    pub minimum_amount_out: String,
    pub price_impact: String,
    pub gas_estimate: String,
    pub simulation_success: bool,
}

/// Input for get_balance tool
#[derive(Debug, Deserialize)]
pub struct GetBalanceInput {
    pub address: String,
    pub token_address: Option<String>,
}

/// Input for get_token_price tool
#[derive(Debug, Deserialize)]
pub struct GetTokenPriceInput {
    pub token_address: String,
}

/// Input for swap_tokens tool
#[derive(Debug, Deserialize)]
pub struct SwapTokensInput {
    pub from_token: String,
    pub to_token: String,
    pub amount: String,
    pub slippage_tolerance: f64, // e.g., 0.5 for 0.5%
}

