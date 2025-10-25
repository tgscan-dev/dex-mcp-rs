use dex_mcp_rs::config::Config;
use dex_mcp_rs::ethereum::EthereumClient;
use dex_mcp_rs::tools;
use dex_mcp_rs::types::{GetBalanceInput, GetTokenPriceInput, SwapTokensInput};

// Note: These tests require a valid RPC connection and will make real network calls
// For CI/CD, you might want to use mocked responses instead

#[tokio::test]
#[ignore] // Remove this to run the test with a real RPC connection
async fn test_get_eth_balance() {
    let config = Config::from_env().expect("Failed to load config");
    let client = EthereumClient::new(config)
        .await
        .expect("Failed to create client");

    // Test with Vitalik's address (well-known address with ETH)
    let input = GetBalanceInput {
        address: "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045".to_string(),
        token_address: None,
    };

    let result = tools::get_balance(&client, input).await;
    assert!(
        result.is_ok(),
        "Failed to get ETH balance: {:?}",
        result.err()
    );

    let balance = result.unwrap();
    assert_eq!(balance.decimals, 18);
    assert_eq!(balance.symbol, Some("ETH".to_string()));
    println!("ETH Balance: {} ETH", balance.balance_formatted);
}

#[tokio::test]
#[ignore] // Remove this to run the test with a real RPC connection
async fn test_get_erc20_balance() {
    let config = Config::from_env().expect("Failed to load config");
    let client = EthereumClient::new(config)
        .await
        .expect("Failed to create client");

    // Test with USDC token
    let input = GetBalanceInput {
        address: "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045".to_string(),
        token_address: Some("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string()), // USDC
    };

    let result = tools::get_balance(&client, input).await;
    assert!(
        result.is_ok(),
        "Failed to get token balance: {:?}",
        result.err()
    );

    let balance = result.unwrap();
    assert_eq!(balance.decimals, 6); // USDC has 6 decimals
    println!("USDC Balance: {} USDC", balance.balance_formatted);
}

#[tokio::test]
#[ignore] // Remove this to run the test with a real RPC connection
async fn test_get_token_price() {
    let config = Config::from_env().expect("Failed to load config");
    let client = EthereumClient::new(config)
        .await
        .expect("Failed to create client");

    // Test with DAI token
    let input = GetTokenPriceInput {
        token_address: "0x6B175474E89094C44Da98b954EedeAC495271d0F".to_string(), // DAI
    };

    let result = tools::get_token_price(&client, input).await;
    assert!(
        result.is_ok(),
        "Failed to get token price: {:?}",
        result.err()
    );

    let price = result.unwrap();
    println!("DAI Price: {} ETH", price.price_in_eth);
    if let Some(usd_price) = price.price_in_usd {
        println!("DAI Price: ${}", usd_price);
    }
}

#[tokio::test]
#[ignore] // Remove this to run the test with a real RPC connection
async fn test_swap_simulation() {
    let config = Config::from_env().expect("Failed to load config");
    let client = EthereumClient::new(config)
        .await
        .expect("Failed to create client");

    // Test swap from WETH to USDC
    let input = SwapTokensInput {
        from_token: "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2".to_string(), // WETH
        to_token: "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),   // USDC
        amount: "1".to_string(),                                              // 1 WETH
        slippage_tolerance: 0.5,
    };

    let result = tools::swap_tokens(&client, input).await;
    assert!(
        result.is_ok(),
        "Failed to simulate swap: {:?}",
        result.err()
    );

    let swap = result.unwrap();
    assert!(swap.simulation_success);
    println!("Expected output: {} USDC", swap.expected_amount_out);
    println!("Minimum output: {} USDC", swap.minimum_amount_out);
    println!("Gas estimate: {}", swap.gas_estimate);
}

#[test]
fn test_config_loading() {
    // Test that config can be loaded from environment
    dotenvy::dotenv().ok();
    let result = Config::from_env();

    // This will fail if .env is not configured, which is expected
    if result.is_ok() {
        let config = result.unwrap();
        assert!(!config.rpc_url.is_empty());
        println!("Config loaded successfully");
    }
}
