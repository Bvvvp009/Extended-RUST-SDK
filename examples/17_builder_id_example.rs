/// Example 17: Builder ID Configuration
/// Demonstrates using custom builder IDs for order routing
/// Defaults to owner's builder code if not specified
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

    println!("🏗️  Builder ID Example");
    println!("====================\n");

    // Override with custom builder ID
    println!("📋 Placing order with custom builder ID:");

    let custom_order = Order::buy("ETH-USD")
        .quantity(Quantity::new(Decimal::new(1, 2))) // 0.01 ETH (minimum order size)
        .at_price(Price::new(Decimal::new(3300, 0)))
        .with_builder(127955) // Custom builder ID (numeric format)
        .build()
        .map_err(ExtendedError::InvalidOrder)?;

    println!("   ✅ Order created with builder ID: 127955");
    println!("   (Defaults to owner builder code if not specified)\n");

    match client.orders.place(custom_order).await {
        Ok(placed) => {
            println!("   ✅ Order placed: {}", placed.id);
            println!("   Status: {:?}\n", placed.status);
        }
        Err(e) => {
            eprintln!("   ⚠️  Order placement: {:?}\n", e);
        }
    }

    Ok(())
}
