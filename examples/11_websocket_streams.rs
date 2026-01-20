/// Example 11: WebSocket Streaming - Market Data
/// Minimal real-time orderbook, trades, and mark price streams
use extended_sdk::prelude::*;
use futures::StreamExt;
use tokio::time::{timeout, Duration};

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables
    dotenvy::dotenv().ok();

    let api_key = std::env::var("EXTENDED_API_KEY")
        .or_else(|_| std::env::var("X10_API_KEY"))
        .expect("Set EXTENDED_API_KEY or X10_API_KEY in .env");

    // Initialize client
    let config = ExtendedClient::new(api_key.clone()).mainnet().build();
    let client = ExtendedClient::from_config(config).await?;

    println!("WebSocket streaming (orderbook, trades, mark price)");

    let market_name = "BTC-USD";
    let depth = 10;

    // Stream real data with timeout
    match timeout(Duration::from_secs(5), async {
        let mut stream = client
            .stream
            .subscribe_orderbook(market_name, depth)
            .await?;
        println!("Connected to orderbook stream");

        // Receive a few updates
        for i in 0..3 {
            if let Some(orderbook) = stream.next().await {
                println!(
                    "Update #{} best bid {:?} ask {:?} spread {:?}",
                    i + 1,
                    orderbook.best_bid(),
                    orderbook.best_ask(),
                    orderbook.spread()
                );
            }
        }

        Ok::<(), ExtendedError>(())
    })
    .await
    {
        Ok(_) => println!("Orderbook stream complete"),
        Err(_) => println!("Orderbook demo timeout"),
    }

    println!("Subscribing to {} trades", market_name);

    match timeout(Duration::from_secs(5), async {
        let mut stream = client.stream.subscribe_trades(market_name).await?;
        println!("Connected to trades stream");

        // Receive a few trades
        for i in 0..5 {
            if let Some(trade) = stream.next().await {
                println!(
                    "Trade #{}: {} {} @ ${} (ID: {})",
                    i + 1,
                    trade.side,
                    trade.size,
                    trade.price,
                    trade.id
                );
            }
        }

        Ok::<(), ExtendedError>(())
    })
    .await
    {
        Ok(_) => println!("Trades stream complete"),
        Err(_) => println!("Trades demo timeout"),
    }

    println!("Subscribing to {} mark price", market_name);

    match timeout(Duration::from_secs(5), async {
        let mut stream = client.stream.subscribe_mark_price(market_name).await?;
        println!("Connected to mark price stream");

        for i in 0..3 {
            if let Some(price) = stream.next().await {
                println!(
                    "Mark Price #{}: ${} at {}",
                    i + 1,
                    price.mark_price,
                    price.timestamp.format("%H:%M:%S")
                );
            }
        }

        Ok::<(), ExtendedError>(())
    })
    .await
    {
        Ok(_) => println!("Mark price stream complete"),
        Err(_) => println!("Mark price demo timeout"),
    }

    Ok(())
}
