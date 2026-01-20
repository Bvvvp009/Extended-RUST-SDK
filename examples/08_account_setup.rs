/// Example 8: Account Setup and Onboarding
/// Demonstrates account initialization, onboarding, and balance checking
use extended_sdk::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    println!("Account setup");
    dotenvy::dotenv().ok();

    let api_key = std::env::var("EXTENDED_API_KEY")
        .or_else(|_| std::env::var("X10_API_KEY"))
        .expect("Set EXTENDED_API_KEY or X10_API_KEY in .env");

    let use_testnet = std::env::var("USE_TESTNET")
        .unwrap_or_else(|_| "true".to_string())
        .parse::<bool>()
        .unwrap_or(true);

    let config = if use_testnet {
        ExtendedClient::new(api_key.clone()).testnet().build()
    } else {
        ExtendedClient::new(api_key.clone()).mainnet().build()
    };

    let client = ExtendedClient::from_config(config).await?;
    println!("Connected to {:?}", client.config().network);

    match client.account.get_balance().await {
        Ok(account) => {
            println!(
                "Balance ${}, available ${}, margin used ${}",
                account.usdc_balance, account.available_balance, account.used_margin
            );
            println!("Account setup complete!");
        }
        Err(e) => eprintln!("Balance lookup failed: {}", e),
    }

    Ok(())
}
