/// Example 9: Cancel Orders
/// Demonstrates canceling individual orders and mass cancellation
use extended_sdk::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let api_key = std::env::var("EXTENDED_API_KEY")
        .or_else(|_| std::env::var("X10_API_KEY"))
        .expect("Set EXTENDED_API_KEY or X10_API_KEY in .env");

    let config = ExtendedClient::new(api_key).mainnet().build();
    let client = ExtendedClient::from_config(config).await?;

    println!("Cancel orders");

    // Cancel all open orders for the account
    match client.orders.cancel_all_orders().await {
        Ok(()) => println!("Canceled all open orders"),
        Err(e) => eprintln!("Cancel-all failed: {}", e),
    }

    // Example: cancel all orders for a specific market
    let market_name = "BTC-USD";
    match client.orders.cancel_all_orders_for_market(market_name).await {
        Ok(()) => println!("Canceled all orders for {}", market_name),
        Err(e) => eprintln!("Market cancel failed: {}", e),
    }

    println!("Cancel routines executed");

    Ok(())
}
