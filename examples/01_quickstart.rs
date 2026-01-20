/// Example 1: Quickstart - minimal 10-line example
use extended_sdk::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    // 1. Create client from environment variables
    let api_key = std::env::var("EXTENDED_API_KEY")
        .or_else(|_| std::env::var("X10_API_KEY"))
        .expect("Set EXTENDED_API_KEY or X10_API_KEY in .env");

    // Build configuration, then construct the client
    let config = ExtendedClient::new(api_key).mainnet().build();
    let client = ExtendedClient::from_config(config).await?;

    // 2. Your trading logic here
    println!("Client initialized successfully!");
    println!("Network: {:?}", client.config().network);

    Ok(())
}
