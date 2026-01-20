/// Example 12: Leverage Management
/// Demonstrates checking and updating leverage for different markets
use extended_sdk::prelude::*;
use rust_decimal::Decimal;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let api_key = std::env::var("EXTENDED_API_KEY")
        .or_else(|_| std::env::var("X10_API_KEY"))
        .expect("Set EXTENDED_API_KEY or X10_API_KEY in .env");

    let config = ExtendedClient::new(api_key).mainnet().build();
    let _client = ExtendedClient::from_config(config).await?;

    println!("Leverage management");

    let market_name = "BTC-USD";
    println!("Market: {}", market_name);
    println!("Leverage API methods not yet implemented in SDK");

    let new_leverage = Decimal::new(5, 0);
    let account_balance = Decimal::new(10000, 0);
    let btc_price = Decimal::new(60000, 0);
    let max_position_value = account_balance * new_leverage;
    let max_btc_quantity = max_position_value / btc_price;
    println!(
        "With ${} and {}x you can size up to {} BTC",
        account_balance, new_leverage, max_btc_quantity
    );

    Ok(())
}
