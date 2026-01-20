/// Example 7: Close All Open Positions
/// Demonstrates closing all positions by placing reduce-only orders for each market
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

    println!("Close all positions (example with predefined positions)");

    // Example: Define positions you want to close
    // In a real scenario, you'd fetch these from client.account.get_positions()
    // For now, we'll demonstrate with example position data
    #[derive(Debug)]
    struct Position {
        market: String,
        size: Decimal,
        mark_price: Decimal,
    }

    let example_positions: Vec<Position> = vec![
        // Uncomment and modify these based on your actual positions:
        // Position {
        //     market: "BTC-USD".to_string(),
        //     size: Decimal::new(1, 3), // 0.001 BTC long
        //     mark_price: Decimal::new(95000, 0),
        // },
        // Position {
        //     market: "ETH-USD".to_string(),
        //     size: Decimal::new(-5, 2), // -0.05 ETH short
        //     mark_price: Decimal::new(3300, 0),
        // },
    ];

    if example_positions.is_empty() {
        println!("No positions defined. Edit this example to add your positions.");
        println!("To close real positions, uncomment and modify the example_positions vector.");
        return Ok(());
    }

    println!("Attempting to close {} position(s)...", example_positions.len());

    for pos in example_positions {
        let is_long = pos.size > Decimal::ZERO;
        let qty = pos.size.abs();

        println!("\nClosing {} {} {} BTC:", pos.market, if is_long { "long" } else { "short" }, qty);

        // To close long: sell reduce-only. To close short: buy reduce-only.
        let close_order = if is_long {
            Order::sell(pos.market.as_str())
                .quantity(Quantity::new(qty))
                .at_market(Price::new(pos.mark_price))
                .build()
                .map_err(ExtendedError::InvalidOrder)?
        } else {
            Order::buy(pos.market.as_str())
                .quantity(Quantity::new(qty))
                .at_market(Price::new(pos.mark_price))
                .build()
                .map_err(ExtendedError::InvalidOrder)?
        };

        match client.orders.place_reduce_only(close_order).await {
            Ok(placed) => println!("  ✓ Close order placed: {} ({:?})", placed.id, placed.status),
            Err(e) => eprintln!("  ✗ Failed to close {}: {}", pos.market, e),
        }
    }

    println!("\nClose operations complete");
    Ok(())
}
