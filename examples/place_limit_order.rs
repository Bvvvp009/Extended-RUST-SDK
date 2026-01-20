/// Example: Place a Limit Order
///
/// This example demonstrates placing a limit buy order for BTC-USD
/// using the Extended Rust SDK with environment variables.
use extended_sdk::prelude::*;
use extended_sdk::signer::{DefaultSigner, Domain, Signer};
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::Decimal;

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    println!("🚀 Extended Rust SDK - Place Limit Order Example\n");

    // Read environment variables
    let api_key = std::env::var("EXTENDED_API_KEY")
        .or_else(|_| std::env::var("X10_API_KEY"))
        .expect("EXTENDED_API_KEY or X10_API_KEY must be set");

    let private_key = std::env::var("EXTENDED_PRIVATE_KEY")
        .or_else(|_| std::env::var("X10_PRIVATE_KEY"))
        .expect("EXTENDED_PRIVATE_KEY or X10_PRIVATE_KEY must be set");

    let public_key = std::env::var("EXTENDED_PUBLIC_KEY")
        .or_else(|_| std::env::var("X10_PUBLIC_KEY"))
        .expect("EXTENDED_PUBLIC_KEY or X10_PUBLIC_KEY must be set");

    let vault_id: u32 = std::env::var("EXTENDED_VAULT_ID")
        .or_else(|_| std::env::var("X10_VAULT_ID"))
        .expect("EXTENDED_VAULT_ID or X10_VAULT_ID must be set")
        .parse()
        .expect("VAULT_ID must be a number");

    let network = std::env::var("EXTENDED_NETWORK")
        .or_else(|_| std::env::var("X10_NETWORK"))
        .unwrap_or_else(|_| "testnet".to_string());

    println!("📋 Configuration:");
    println!("   Vault ID: {}", vault_id);
    println!("   Network: {}", network);
    println!("   Public Key: {}...", &public_key[..20]);
    println!();

    // Initialize the Extended client
    let config = ExtendedClient::new(api_key)
        .network(if network == "mainnet" {
            Network::Mainnet
        } else {
            Network::Testnet
        })
        .build();
    let client = ExtendedClient::from_config(config).await?;
    println!("✅ Client initialized");

    // Initialize the signer for order signing
    let signer = DefaultSigner::from_private_key_hex(&private_key, &public_key)
        .expect("Failed to create signer");
    println!("✅ Signer initialized");

    // Create order parameters
    let market = "BTC-USD";
    let side = OrderSide::Buy;
    let price = Price::new(Decimal::new(95000, 0)); // $95,000
    let quantity = Quantity::new(Decimal::from_f64(0.001).unwrap()); // 0.001 BTC
    let stop_loss = Some(Price::new(Decimal::new(93000, 0))); // $93,000
    let take_profit = Some(Price::new(Decimal::new(98000, 0))); // $98,000

    println!("\n📝 Order Details:");
    println!("   Market: {}", market);
    println!("   Side: {}", side);
    println!("   Type: LIMIT");
    println!("   Price: ${}", price.value());
    println!("   Quantity: {} BTC", quantity.value());
    println!("   Stop Loss: ${}", stop_loss.as_ref().unwrap().value());
    println!("   Take Profit: ${}", take_profit.as_ref().unwrap().value());

    // Build the order using fluent API
    let mut order_builder = Order::buy(market).quantity(quantity).at_price(price);

    if let Some(sl) = stop_loss {
        order_builder = order_builder.with_stop_loss(sl);
    }

    if let Some(tp) = take_profit {
        order_builder = order_builder.with_take_profit(tp);
    }

    let order = order_builder.build().expect("Failed to build order");

    println!("\n✅ Order built successfully");

    // Calculate order hash for signing
    let domain = Domain::perpetuals_testnet();

    // Example order hash calculation (you'll need actual asset IDs from API)
    let position_id = 1u32;
    let base_asset_id = "0x1"; // BTC
    let base_amount = (quantity.value().to_f64().unwrap() * 1e8) as i64; // Convert to sats
    let quote_asset_id = "0x2"; // USD
    let quote_amount =
        (price.value().to_f64().unwrap() * quantity.value().to_f64().unwrap() * 1e6) as i64;
    let fee_asset_id = quote_asset_id;
    let fee_amount = (quote_amount as f64 * 0.001) as u64; // 0.1% fee
    let expiration = chrono::Utc::now().timestamp() as u64 + 3600; // 1 hour
    let salt = rand::random::<u32>() as u64;

    println!("\n🔐 Signing order...");
    let order_hash = signer
        .get_order_hash(
            position_id,
            base_asset_id,
            base_amount,
            quote_asset_id,
            quote_amount,
            fee_asset_id,
            fee_amount,
            expiration,
            salt,
            &domain,
        )
        .expect("Failed to calculate order hash");

    println!("   Order Hash: {:#x}", order_hash);

    let (r, s, v) = signer.sign_hash(&order_hash).expect("Failed to sign order");

    println!("   Signature: r={:#x}, s={:#x}, v={:#x}", r, s, v);
    println!("✅ Order signed successfully");

    // Place the order using the simplified place method
    println!("\n📤 Placing order on Extended API...");
    let placed = client.orders.place(order.clone()).await?;
    println!("✅ Order placed successfully!");
    println!("   Order ID: {}", placed.id);
    println!("   Status: {:?}", placed.status);

    // Display order summary
    println!("\n📊 Order Summary:");
    println!("   ├─ Market: {}", order.market);
    println!("   ├─ Side: {:?}", order.side);
    println!("   ├─ Type: {:?}", order.order_type);
    println!("   ├─ Price: ${}", order.price.unwrap().0);
    println!("   ├─ Quantity: {}", order.quantity.0);
    println!(
        "   ├─ Notional: ${}",
        Notional::new(order.price.unwrap(), order.quantity).0
    );
    if let Some(sl) = order.stop_loss {
        println!("   ├─ Stop Loss: ${}", sl.0);
    }
    if let Some(tp) = order.take_profit {
        println!("   └─ Take Profit: ${}", tp.0);
    }

    println!("\n✅ Example completed successfully!");

    Ok(())
}
