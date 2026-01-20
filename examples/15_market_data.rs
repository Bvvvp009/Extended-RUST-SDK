/// Example 15: Market Data & Analytics
/// Demonstrates fetching market configuration and stats with the Markets API
use extended_sdk::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let api_key = std::env::var("EXTENDED_API_KEY")
        .or_else(|_| std::env::var("X10_API_KEY"))
        .expect("Set EXTENDED_API_KEY or X10_API_KEY in .env");

    let config = ExtendedClient::new(api_key).mainnet().build();
    let client = ExtendedClient::from_config(config).await?;

    println!("Market data quick tour");

    let market_name = "BTC-USD";

    if let Ok(markets) = client.markets.get_markets().await {
        println!("Markets: {} (showing first 3)", markets.len());
        for m in markets.iter().take(3) {
            println!(
                "  {} mark {:?}",
                m.name,
                m.market_stats.mark_price
            );
        }
    } else {
        println!("Could not fetch markets list");
    }

    if let Ok(market) = client.markets.get_market(market_name).await {
        println!(
            "{}: min_order={:?} max_leverage={:?}",
            market.name,
            market.trading_config.min_order_size,
            market.trading_config.max_leverage
        );
    } else {
        println!("{} not found", market_name);
    }

    if let Ok(stats) = client.markets.get_market_stats(market_name).await {
        println!(
            "{} mark={:?} index={:?} predicted_funding={:?}",
            market_name, stats.mark_price, stats.index_price, stats.predicted_funding
        );
    } else {
        println!("Could not fetch stats for {}", market_name);
    }

    Ok(())
}
