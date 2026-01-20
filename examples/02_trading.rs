/// Example 2: Trading - place, modify, and cancel orders
use extended_sdk::prelude::*;
use rust_decimal::Decimal;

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

    println!("Trading example");

    // Create a buy order using fluent API
    let order = Order::buy("BTC-USD")
        .quantity(Quantity::new(Decimal::new(1, 4))) // 0.0001 BTC (minimum order size)
        .at_price(Price::new(Decimal::new(94000, 0))) // ~$94k limit price
        .with_stop_loss(Price::new(Decimal::new(90000, 0)))
        .with_take_profit(Price::new(Decimal::new(98000, 0)))
        .build()
        .map_err(ExtendedError::InvalidOrder)?;

    println!("Built BTC limit order, submitting...");
    match client.orders.place(order).await {
        Ok(placed) => {
            println!("Placed order {} ({:?})", placed.id, placed.status);
        }
        Err(e) => {
            eprintln!("Failed to place BTC order: {}", e);
            return Err(e);
        }
    }


    // Create a market sell order
    // Market orders need a limit price to prevent excessive slippage
    let market_order = Order::sell("ETH-USD")
        .quantity(Quantity::new(Decimal::new(1, 2))) // 0.01 ETH
        .at_market(Price::new(Decimal::new(3000, 0))) // Min price willing to accept (~$3000)
        .build()
        .map_err(ExtendedError::InvalidOrder)?;

    println!("Built ETH market order, submitting...");

    match client.orders.place(market_order).await {
        Ok(placed_market) => {
            println!("Placed market order {} ({:?})", placed_market.id, placed_market.status);
        }
        Err(e) => {
            eprintln!("Failed to place ETH market order: {}", e);
            return Err(e);
        }
    }

    Ok(())
}
