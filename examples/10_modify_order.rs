/// Example 10: Modify Orders
/// Demonstrates modifying existing orders using cancel-and-replace pattern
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

    println!("Modify order via cancel-replace");

    let market_name = "BTC-USD";
    let original_price = Decimal::new(60000, 0);
    let original_qty = Decimal::new(1, 3);

    let original_order = Order::buy(market_name)
        .quantity(Quantity::new(original_qty))
        .at_price(Price::new(original_price))
        .build()
        .map_err(ExtendedError::InvalidOrder)?;

    let placed = client.orders.place(original_order).await?;
    let order_id = OrderId(placed.id);
    println!("Placed {} ({:?})", order_id.0, placed.status);

    client.orders.cancel_order(order_id).await?;
    println!("Canceled order");

    let new_price = original_price * Decimal::new(999, 3);
    let replacement_order = Order::buy(market_name)
        .quantity(Quantity::new(original_qty))
        .at_price(Price::new(new_price))
        .build()
        .map_err(ExtendedError::InvalidOrder)?;

    let new_placed = client.orders.place(replacement_order).await?;
    println!("Replaced with {} ({:?})", new_placed.id, new_placed.status);

    Ok(())
}
