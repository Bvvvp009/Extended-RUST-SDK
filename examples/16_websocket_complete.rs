/// Example 16: Complete WebSocket Streaming Demo
/// Full working example with real WebSocket connections
use extended_sdk::prelude::*;
use tokio::time::{timeout, Duration};

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables
    dotenvy::dotenv().ok();

    let api_key = std::env::var("EXTENDED_API_KEY")
        .or_else(|_| std::env::var("X10_API_KEY"))
        .expect("Set EXTENDED_API_KEY or X10_API_KEY in .env");

    println!("🚀 Complete WebSocket Streaming Demo");
    println!("====================================\n");

    // Initialize client
    let config = ExtendedClient::new(api_key.clone()).mainnet().build();
    let client = ExtendedClient::from_config(config).await?;

    let market = "BTC-USD";

    // Demo 1: Real-time Orderbook
    println!("📊 Demo 1: Real-time Orderbook Updates");
    println!("--------------------------------------");

    match timeout(Duration::from_secs(10), async {
        let mut stream = client.stream.subscribe_orderbook(market, 5).await?;
        println!("✅ Connected to orderbook stream\n");

        let mut count = 0;
        while let Some(orderbook) = stream.next().await {
            count += 1;
            println!("Update #{}:", count);

            if let Some(bid) = orderbook.best_bid() {
                println!("  Best Bid: ${:.2}", bid);
            }
            if let Some(ask) = orderbook.best_ask() {
                println!("  Best Ask: ${:.2}", ask);
            }
            if let Some(spread) = orderbook.spread() {
                println!("  Spread: ${:.2}", spread);
            }
            if let Some(mid) = orderbook.mid_price() {
                println!("  Mid Price: ${:.2}", mid);
            }
            println!("  Sequence: {}\n", orderbook.sequence);

            if count >= 3 {
                break;
            }
        }

        Ok::<(), ExtendedError>(())
    })
    .await
    {
        Ok(_) => println!("✅ Orderbook demo completed\n"),
        Err(_) => println!("⏱️  Timeout (this is normal)\n"),
    }

    // Demo 2: Real-time Trades
    println!("💱 Demo 2: Real-time Trade Feed");
    println!("-------------------------------");

    match timeout(Duration::from_secs(10), async {
        let mut stream = client.stream.subscribe_trades(market).await?;
        println!("✅ Connected to trades stream\n");

        let mut count = 0;
        while let Some(trade) = stream.next().await {
            count += 1;
            println!("Trade #{}:", count);
            println!("  {} {} BTC @ ${:.2}", trade.side, trade.size, trade.price);
            println!("  Time: {}", trade.timestamp.format("%H:%M:%S"));
            println!("  ID: {}\n", trade.id);

            if count >= 5 {
                break;
            }
        }

        Ok::<(), ExtendedError>(())
    })
    .await
    {
        Ok(_) => println!("✅ Trades demo completed\n"),
        Err(_) => println!("⏱️  Timeout\n"),
    }

    // Demo 3: Mark Price Updates
    println!("💲 Demo 3: Mark Price Stream");
    println!("----------------------------");

    match timeout(Duration::from_secs(10), async {
        let mut stream = client.stream.subscribe_mark_price(market).await?;
        println!("✅ Connected to mark price stream\n");

        let mut count = 0;
        while let Some(price) = stream.next().await {
            count += 1;
            println!(
                "Mark Price #{}: ${:.2} at {}",
                count,
                price.mark_price,
                price.timestamp.format("%H:%M:%S")
            );

            if count >= 5 {
                break;
            }
        }

        Ok::<(), ExtendedError>(())
    })
    .await
    {
        Ok(_) => println!("\n✅ Mark price demo completed\n"),
        Err(_) => println!("\n⏱️  Timeout\n"),
    }

    println!("WebSocket demo complete");

    Ok(())
}
