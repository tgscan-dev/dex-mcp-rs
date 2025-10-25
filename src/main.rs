mod config;
mod ethereum;
mod tools;
mod types;

use std::sync::Arc;

use mcp_rs::error::McpError;
use mcp_rs::protocol::{Protocol, ProtocolOptions, RequestHandlerExtra};
use mcp_rs::transport::StdioTransport;
use serde_json::{json, Value};
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

use config::Config;
use ethereum::EthereumClient;
use types::{GetBalanceInput, GetTokenPriceInput, SwapTokensInput};

#[tokio::main]
async fn main() {
    // Initialize tracing - output to stderr for MCP compatibility
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    info!("Starting Ethereum MCP Server");

    // Load configuration
    let config = match Config::from_env() {
        Ok(cfg) => cfg,
        Err(e) => {
            error!("Failed to load configuration: {}", e);
            return;
        }
    };
    info!("Configuration loaded successfully");

    // Initialize Ethereum client
    let client = match EthereumClient::new(config).await {
        Ok(c) => Arc::new(c),
        Err(e) => {
            error!("Failed to initialize Ethereum client: {}", e);
            return;
        }
    };
    info!("Ethereum client initialized");
    info!("Signer address: {:?}", client.signer_address());

    // Create MCP protocol with handlers
    let mut protocol = create_protocol(client);

    // Create stdio transport
    let transport = StdioTransport::new(1);

    // Connect and run
    if let Err(e) = protocol.connect(transport).await {
        error!("Failed to connect transport: {}", e);
        return;
    }

    info!("MCP Server is running...");

    // Keep server running
    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    }
}

fn create_protocol(client: Arc<EthereumClient>) -> Protocol {
    let mut builder = Protocol::builder(Some(ProtocolOptions {
        enforce_strict_capabilities: false,
    }));

    // Initialize handler
    builder = builder.with_request_handler(
        "initialize",
        Box::new(|_request, _extra| {
            Box::pin(async move {
                Ok(json!({
                    "protocolVersion": "2024-11-05",
                    "capabilities": {
                        "tools": {}
                    },
                    "serverInfo": {
                        "name": "dex-mcp-rs",
                        "version": "0.1.0"
                    }
                }))
            })
        }),
    );

    // List tools handler
    builder = builder.with_request_handler(
        "tools/list",
        Box::new(|_request, _extra| {
            Box::pin(async move {
                Ok(json!({
                    "tools": [
                        {
                            "name": "get_balance",
                            "description": "Query ETH or ERC20 token balance for an address",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "address": {
                                        "type": "string",
                                        "description": "The wallet address to query"
                                    },
                                    "token_address": {
                                        "type": "string",
                                        "description": "Optional ERC20 token contract address"
                                    }
                                },
                                "required": ["address"]
                            }
                        },
                        {
                            "name": "get_token_price",
                            "description": "Get current token price in ETH and USD from Uniswap V2",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "token_address": {
                                        "type": "string",
                                        "description": "The token contract address"
                                    }
                                },
                                "required": ["token_address"]
                            }
                        },
                        {
                            "name": "swap_tokens",
                            "description": "Simulate a token swap on Uniswap V2",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "from_token": {
                                        "type": "string",
                                        "description": "Source token address"
                                    },
                                    "to_token": {
                                        "type": "string",
                                        "description": "Destination token address"
                                    },
                                    "amount": {
                                        "type": "string",
                                        "description": "Amount to swap"
                                    },
                                    "slippage_tolerance": {
                                        "type": "number",
                                        "description": "Slippage tolerance percentage"
                                    }
                                },
                                "required": ["from_token", "to_token", "amount"]
                            }
                        }
                    ]
                }))
            })
        }),
    );

    // Call tool handler
    let client_for_handler = Arc::clone(&client);
    builder = builder.with_request_handler(
        "tools/call",
        Box::new(move |request, _extra: RequestHandlerExtra| {
            let client = Arc::clone(&client_for_handler);
            Box::pin(async move {
                let params = request
                    .params
                    .ok_or_else(|| McpError::InvalidRequest("Missing parameters".to_string()))?;

                let tool_name = params
                    .get("name")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| McpError::InvalidRequest("Missing tool name".to_string()))?;

                let arguments = params.get("arguments").cloned();

                let result: Result<Value, anyhow::Error> = match tool_name {
                    "get_balance" => handle_get_balance(&client, arguments).await,
                    "get_token_price" => handle_get_token_price(&client, arguments).await,
                    "swap_tokens" => handle_swap_tokens(&client, arguments).await,
                    _ => Err(anyhow::anyhow!("Unknown tool: {}", tool_name)),
                };

                match result {
                    Ok(content) => Ok(json!({
                        "content": [content],
                        "isError": false
                    })),
                    Err(e) => {
                        error!("Tool execution error: {}", e);
                        Ok(json!({
                            "content": [{
                                "type": "text",
                                "text": format!("Error: {}", e)
                            }],
                            "isError": true
                        }))
                    }
                }
            })
        }),
    );

    builder.build()
}

async fn handle_get_balance(
    client: &EthereumClient,
    args: Option<Value>,
) -> Result<Value, anyhow::Error> {
    let input: GetBalanceInput = serde_json::from_value(args.unwrap_or(json!({})))?;
    let response = tools::get_balance(client, input).await?;
    Ok(json!({
        "type": "text",
        "text": serde_json::to_string_pretty(&response)?
    }))
}

async fn handle_get_token_price(
    client: &EthereumClient,
    args: Option<Value>,
) -> Result<Value, anyhow::Error> {
    let input: GetTokenPriceInput = serde_json::from_value(args.unwrap_or(json!({})))?;
    let response = tools::get_token_price(client, input).await?;
    Ok(json!({
        "type": "text",
        "text": serde_json::to_string_pretty(&response)?
    }))
}

async fn handle_swap_tokens(
    client: &EthereumClient,
    args: Option<Value>,
) -> Result<Value, anyhow::Error> {
    let input: SwapTokensInput = serde_json::from_value(args.unwrap_or(json!({})))?;
    let response = tools::swap_tokens(client, input).await?;
    Ok(json!({
        "type": "text",
        "text": serde_json::to_string_pretty(&response)?
    }))
}
