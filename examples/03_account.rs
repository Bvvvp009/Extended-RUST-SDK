/// Example 3: Account Management - check balance and positions
use extended_sdk::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables
    dotenvy::dotenv().ok();

    let api_key = std::env::var("EXTENDED_API_KEY")
        .or_else(|_| std::env::var("X10_API_KEY"))
        .expect("Set EXTENDED_API_KEY or X10_API_KEY in .env");

    // Initialize client
    let config = ExtendedClient::new(api_key).mainnet().build();
    let client = ExtendedClient::from_config(config).await?;

    // Get account balance      
    let balance = client.account.get_balance().await?;
    println!("USDC Balance: {}", balance.usdc_balance);
    println!("Available: {}", balance.available_balance);
    println!("Margin Usage: {:.1}%", balance.margin_ratio() * 100.0);

    println!("Account operations ready!");

    Ok(())
}
