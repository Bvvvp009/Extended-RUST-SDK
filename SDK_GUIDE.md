# Extended Rust SDK - Quick Start Guide

⚠️ Community built Rust SDK for Extended Exchange (X10) perpetual futures trading.

## 🚀 Features

- **Order Management**: Place, modify, and cancel limit/market orders
- **Account Operations**: Balance queries, margin tracking
- **Market Data**: Real-time WebSocket streams (orderbook, trades, mark prices)
- **Position Management**: Reduce-only orders for safe position closing
- **StarkNet Integration**: Native L2 signature generation and settlement
- **Type-Safe**: Full Rust type safety with comprehensive error handling

## 📋 Prerequisites

- Rust 1.70+ (`rustup` recommended)
- Extended Exchange API credentials ([get yours here](https://app.extended.exchange))
- Mainnet or Testnet access

## 🔧 Environment Setup

1. **Copy the environment template**:
   ```bash
   cp .env.example .env
   ```

2. **Fill in your credentials** in `.env`:
   ```env
   # Required API credentials
   EXTENDED_API_KEY=your_api_key_here
   EXTENDED_PUBLIC_KEY=0x...your_stark_public_key
   EXTENDED_PRIVATE_KEY=0x...your_stark_private_key
   EXTENDED_VAULT_ID=your_vault_id
   EXTENDED_CLIENT_ID=your_builder_id
   
   # Network selection
   EXTENDED_NETWORK=mainnet  # or 'testnet'
   USE_TESTNET=false
   ```

3. **Verify setup**:
   ```bash
   cargo run --example 01_quickstart
   ```

## 📚 Example Usage

### Initialize Client

```rust
use extended_sdk::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    
    let api_key = std::env::var("EXTENDED_API_KEY")?;
    let config = ExtendedClient::new(api_key).mainnet().build();
    let client = ExtendedClient::from_config(config).await?;
    
    println!("Connected to {:?}", client.config().network);
    Ok(())
}
```

### Place a Limit Order

```rust
use rust_decimal::Decimal;

let order = Order::buy("BTC-USD")
    .quantity(Quantity::new(Decimal::new(1, 3))) // 0.001 BTC
    .at_price(Price::new(Decimal::new(95000, 0))) // $95,000
    .build()
    .map_err(ExtendedError::InvalidOrder)?;

let placed = client.orders.place(order).await?;
println!("Order placed: {}", placed.id);
```

### Place a Market Order

```rust
let market_order = Order::buy("ETH-USD")
    .quantity(Quantity::new(Decimal::new(5, 2))) // 0.05 ETH
    .at_market(Price::new(Decimal::new(3300, 0))) // Max slippage price
    .build()
    .map_err(ExtendedError::InvalidOrder)?;

let placed = client.orders.place(market_order).await?;
```

### Close a Position (Reduce-Only)

```rust
// Close a long position by selling with reduce_only flag
let close_order = Order::sell("BTC-USD")
    .quantity(Quantity::new(Decimal::new(1, 3)))
    .at_market(Price::new(Decimal::new(95000, 0)))
    .build()
    .map_err(ExtendedError::InvalidOrder)?;

let placed = client.orders.place_reduce_only(close_order).await?;
println!("Position close order: {}", placed.id);
```

### Cancel Orders

```rust
use extended_sdk::types::OrderId;

// Cancel a specific order by ID
client.orders.cancel_order(OrderId(order_id)).await?;

// Cancel all open orders
client.orders.cancel_all_orders().await?;

// Cancel all orders for a specific market
client.orders.cancel_all_orders_for_market("BTC-USD").await?;
```

### Check Account Balance

```rust
let balance = client.account.get_balance().await?;
println!("Balance: ${}", balance.usdc_balance);
println!("Available: ${}", balance.available_balance);
println!("Margin used: ${}", balance.used_margin);
```

### WebSocket Streams

```rust
use futures::StreamExt;

// Subscribe to orderbook updates
let mut stream = client.stream.subscribe_orderbook("BTC-USD", 10).await?;
while let Some(orderbook) = stream.next().await {
    if let Some(best_bid) = orderbook.best_bid() {
        println!("Best bid: ${:.2}", best_bid);
    }
}

// Subscribe to trades
let mut trades = client.stream.subscribe_trades("BTC-USD").await?;
while let Some(trade) = trades.next().await {
    println!("{} {} @ ${}", trade.side, trade.size, trade.price);
}

// Subscribe to mark price updates
let mut prices = client.stream.subscribe_mark_price("BTC-USD").await?;
while let Some(price) = prices.next().await {
    println!("Mark price: ${}", price.mark_price);
}
```

## 🧪 Running Examples

The SDK includes 17 comprehensive examples:

```bash
# Basic examples
cargo run --example 01_quickstart        # Client initialization
cargo run --example 02_trading           # Place orders
cargo run --example 03_account           # Check balance

# Order management
cargo run --example 09_cancel_orders     # Cancel operations
cargo run --example 10_modify_order      # Modify via cancel-replace
cargo run --example 14_advanced_order_types  # Order type showcase

# Position management
cargo run --example 06_close_position    # Close single position
cargo run --example 07_close_all_positions   # Close all positions

# Market data
cargo run --example 11_websocket_streams # Real-time data
cargo run --example 15_market_data       # Market info queries
cargo run --example 16_websocket_complete # Full WebSocket demo

# Advanced
cargo run --example 05_twap_order        # TWAP execution
cargo run --example 17_builder_id_example # Custom builder routing
```

## 📦 Dependencies

Key dependencies (see `Cargo.toml`):
- `tokio` - Async runtime
- `reqwest` - HTTP client
- `rust_decimal` - Precise decimal arithmetic
- `serde` / `serde_json` - Serialization
- `starknet-crypto` - StarkNet signature generation
- `futures` - Stream processing

## ⚠️ Important Notes

### Order Signing
All orders are automatically signed using StarkNet cryptography. The SDK handles:
- Asset ID resolution from market names
- Proper amount quantization to StarkNet units
- Nonce generation and salt randomization
- Settlement signature creation (r, s components)

### Reduce-Only Orders
Use `place_reduce_only()` to ensure orders only reduce existing positions:
- **Close long**: `Order::sell().place_reduce_only()`
- **Close short**: `Order::buy().place_reduce_only()`
- Will fail if no position exists on that market

### Market Orders
Market orders require a limit price to prevent excessive slippage:
```rust
Order::buy("BTC-USD")
    .quantity(Quantity::new(qty))
    .at_market(Price::new(max_acceptable_price)) // Required
    .build()?
```

### Error Handling
The SDK returns typed errors via `ExtendedError`:
```rust
match client.orders.place(order).await {
    Ok(placed) => println!("Success: {}", placed.id),
    Err(ExtendedError::ApiError { code, message }) => {
        eprintln!("API error {}: {}", code, message);
    }
    Err(e) => eprintln!("Error: {}", e),
}
```

## 🔍 API Coverage

### Implemented ✅
- **Orders**: `place()`, `place_reduce_only()`, `place_with_external_id()`, `cancel_order()`, `cancel_all_orders()`, `cancel_all_orders_for_market()`, `mass_cancel()`
- **Account**: `get_balance()`
- **Markets**: `get_markets()`, `get_market()`, `get_market_stats()`, `get_trading_config()`
- **Streams**: `subscribe_orderbook()`, `subscribe_trades()`, `subscribe_mark_price()`

### Planned 🚧
- Account positions API (`get_positions()`)
- Leverage management (`get_market_leverage()`, `update_leverage()`)
- Deposit/withdrawal operations
- Order history queries
- Trade history

## 🐛 Troubleshooting

### "Invalid API key" error
- Verify `.env` file exists in project root
- Confirm `EXTENDED_API_KEY` matches your account
- Check `EXTENDED_NETWORK` setting (mainnet vs testnet keys differ)

### "New order cost exceeds available balance"
- Check available balance: `client.account.get_balance().await?`
- Reduce order quantity or add more collateral
- Account for fees (~0.05% taker fee)

### "Position is missing for reduce-only order"
- Reduce-only orders require an existing position
- Verify you have an open position on that market
- Order side must be opposite to position (sell to close long, buy to close short)

### "Order quantity less than min trade size"
- Each market has minimum order sizes (typically 0.001 BTC, 0.01 ETH)
- Check market config via `client.markets.get_trading_config("BTC-USD")`

### WebSocket connection issues
- Ensure stable internet connection
- WebSocket streams auto-reconnect on disconnect
- Use `timeout()` wrapper for demos to prevent infinite hangs

## 📖 Additional Resources

- [Extended Exchange Docs](https://docs.extended.exchange)
- [API Reference](https://api.extended.exchange/docs)
- [Discord Community](https://discord.gg/extended)
- [GitHub Issues](https://github.com/extended/rust-sdk/issues)

## 🚢 Production Deployment

1. **Build release binary**:
   ```bash
   cargo build --release
   ```

2. **Set environment variables** (don't use `.env` in prod):
   ```bash
   export EXTENDED_API_KEY="your_key"
   export EXTENDED_PRIVATE_KEY="0x..."
   # ... etc
   ```

3. **Run with proper logging**:
   ```bash
   RUST_LOG=info ./target/release/your-bot
   ```

4. **Monitor and handle errors**:
   - Implement retry logic for transient network errors
   - Log all order placements and cancellations
   - Set up alerting for API errors
   - Track margin usage to prevent liquidations

## 📝 License

See `LICENSE` file for details.

## 🤝 Contributing

Contributions welcome! Please:
1. Fork the repository
2. Create a feature branch
3. Add tests for new functionality
4. Submit a pull request

---

**Ready to trade?** Start with `cargo run --example 01_quickstart` and explore the examples! 🚀
