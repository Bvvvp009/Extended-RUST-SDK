/// Example 4: Market Order with TP/SL
/// Demonstrates placing market orders with take-profit and stop-loss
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

    println!("Market order with TP/SL");

    // Market parameters
    let market_name = "BTC-USD";
    let quantity = Decimal::new(1, 3); // 0.001 BTC (minimum trade size)
    let reference_price = Decimal::new(95000, 0); // ~$95,000 current BTC price

    // Calculate TP/SL prices
    let take_profit_price = reference_price * Decimal::new(101, 2); // 1% profit
    let stop_loss_price = reference_price * Decimal::new(99, 2); // 1% loss

    println!("Market: {} size {} BTC", market_name, quantity);
    println!("TP ${}, SL ${}", take_profit_price, stop_loss_price);

    // Create market buy order with TP/SL
    // For market orders, specify a limit price to prevent excessive slippage
    // BUY: set max price you're willing to pay (e.g., current price + 1-2%)
    // SELL: set min price you're willing to accept (e.g., current price - 1-2%)
    println!("Placing market buy with TP/SL...");
    let market_limit_price = Decimal::new(96000, 0); // Max price for market buy (~1% slippage tolerance)
    
    let market_order = Order::buy(market_name)
        .quantity(Quantity::new(quantity))
        .at_market(Price::new(market_limit_price))
        .with_take_profit(Price::new(take_profit_price))
        .with_stop_loss(Price::new(stop_loss_price))
        .build()
        .map_err(ExtendedError::InvalidOrder)?;

    let placed = client.orders.place(market_order).await?;
    println!("Placed buy order {} ({:?})", placed.id, placed.status);

    // Example: Create a market sell order
    println!("Building market sell...");
    let sell_limit_price = Decimal::new(94000, 0); // Min price for market sell (~1% slippage tolerance)
    
    let sell_order = Order::sell(market_name)
        .quantity(Quantity::new(quantity))
        .at_market(Price::new(sell_limit_price))
        .with_take_profit(Price::new(stop_loss_price)) // TP below for sell
        .with_stop_loss(Price::new(take_profit_price)) // SL above for sell
        .build()
        .map_err(ExtendedError::InvalidOrder)?;

    let placed_sell = client.orders.place(sell_order).await?;
    println!("Placed sell order {} ({:?})", placed_sell.id, placed_sell.status);

    Ok(())
}
