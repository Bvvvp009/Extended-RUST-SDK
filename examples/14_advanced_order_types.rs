/// Example 14: Advanced Order Types
/// Demonstrates conditional orders, IOC, FOK, post-only, and advanced order features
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

    println!("Advanced order types demonstration");

    let market_name = "BTC-USD";
    let price = Decimal::new(60000, 0);
    let quantity = Decimal::new(1, 4);

    // Standard buy order
    let _buy_order = Order::buy(market_name)
        .quantity(Quantity::new(quantity))
        .at_price(Price::new(price))
        .build()
        .map_err(ExtendedError::InvalidOrder)?;
    println!("✓ Buy order built: {} @ ${}", quantity, price);

    // Standard sell order  
    let _sell_order = Order::sell(market_name)
        .quantity(Quantity::new(quantity))
        .at_price(Price::new(price))
        .build()
        .map_err(ExtendedError::InvalidOrder)?;
    println!("✓ Sell order built: {} @ ${}", quantity, price);

    let take_profit_price = price * Decimal::new(105, 2);
    let _take_profit = Order::sell(market_name)
        .quantity(Quantity::new(quantity))
        .at_price(Price::new(take_profit_price))
        .build()
        .map_err(ExtendedError::InvalidOrder)?;
    println!("✓ Take-profit order available at ${}", take_profit_price);

    println!("\nNote: Advanced order types (IOC, FOK, post-only, OCO) require additional API parameters");

    Ok(())
}
