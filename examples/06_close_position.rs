/// Example 6: Close a Single Position
/// Demonstrates closing a specific position using a reduce-only market order
use extended_sdk::prelude::*;
use rust_decimal::Decimal;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let api_key = std::env::var("EXTENDED_API_KEY")
        .or_else(|_| std::env::var("X10_API_KEY"))
        .expect("Set EXTENDED_API_KEY or X10_API_KEY in .env");

    let config = ExtendedClient::new(api_key).mainnet().build();
    let client = ExtendedClient::from_config(config).await?;

    println!("Close single position with reduce-only order");

    // Example: close a 0.001 BTC long position on BTC-USD
    let market_name = "BTC-USD";
    let position_size = Decimal::new(1, 3); // 0.001 BTC (assuming you have this position)
    let current_price = Decimal::new(95000, 0); // Current BTC price estimate

    // To close a long position, place a SELL reduce-only order
    // To close a short position, place a BUY reduce-only order
    println!("Closing long position of {} BTC on {}", position_size, market_name);

    let close_order = Order::sell(market_name)
        .quantity(Quantity::new(position_size))
        .at_market(Price::new(current_price))
        .build()
        .map_err(ExtendedError::InvalidOrder)?;

    match client.orders.place_reduce_only(close_order).await {
        Ok(placed) => {
            println!("✓ Close order placed: {}", placed.id);
            println!("  Status: {:?}", placed.status);
            println!("  This order will only reduce your position, not open a new one");
        }
        Err(e) => {
            eprintln!("✗ Close order failed: {}", e);
            eprintln!("  Common reasons:");
            eprintln!("  - No open position on this market");
            eprintln!("  - Position size doesn't match order quantity");
            eprintln!("  - Market order rejected due to price limits");
        }
    }

    Ok(())
}
