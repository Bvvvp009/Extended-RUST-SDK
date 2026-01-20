/// Example 5: TWAP (Time-Weighted Average Price) Order
/// Demonstrates slicing a large order into smaller pieces executed over time
use extended_sdk::prelude::*;
use rust_decimal::Decimal;
use tokio::time::{sleep, Duration};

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

    println!("TWAP order execution");

    // TWAP parameters
    let market_name = "BTC-USD";
    let total_quantity = Decimal::new(1, 3); // 0.001 BTC total (micro order)
    let num_slices = 5; // Split into 5 orders
    let delay_between_slices = Duration::from_secs(10); // 10 seconds between each
    let reference_price = Decimal::new(60000, 0);

    // Calculate slice size
    let slice_quantity = total_quantity / Decimal::new(num_slices as i64, 0);

    println!(
        "Market {} total {} BTC -> {} slices of {} BTC",
        market_name, total_quantity, num_slices, slice_quantity
    );
    println!("Reference price ${}", reference_price);

    // Calculate TP/SL for each slice
    let take_profit = reference_price * Decimal::new(101, 2); // 1% up
    let stop_loss = reference_price * Decimal::new(99, 2); // 1% down

    let mut order_ids: Vec<String> = Vec::new();

    // Execute TWAP slices
    println!("Executing TWAP slices...");

    for slice_num in 1..=num_slices {
        println!("Slice {}/{}", slice_num, num_slices);

        // Build slice order
        let slice_order = Order::buy(market_name)
            .quantity(Quantity::new(slice_quantity))
            .at_price(Price::new(reference_price))
            .with_take_profit(Price::new(take_profit))
            .with_stop_loss(Price::new(stop_loss))
            .build()
            .map_err(ExtendedError::InvalidOrder)?;

        let placed = client.orders.place(slice_order).await?;
        order_ids.push(placed.id.to_string());
        println!("  Placed order {} ({:?})", placed.id, placed.status);

        // Wait before next slice (except on last iteration)
        if slice_num < num_slices {
            sleep(delay_between_slices).await;
        }
    }

    println!("TWAP complete: {} orders", order_ids.len());

    Ok(())
}
