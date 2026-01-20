# Extended Rust SDK

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

⚠️ Comunity built Rust SDK for [Extended Exchange](https://app.extended.exchange) - High-performance perpetual futures trading with native StarkNet L2 integration.

## ⚡ Quick Start

```bash
# Clone and setup
git clone https://github.com/extended/rust-sdk
cd extended-sdk
cp .env.example .env

# Add your API credentials to .env
# Get them from: https://app.extended.exchange/settings

# Run quickstart example
cargo run --example 01_quickstart
```

## 📦 Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
extended-sdk = { git = "https://github.com/extended/rust-sdk", version = "0.1.0" }
tokio = { version = "1", features = ["full"] }
rust_decimal = "1.33"
```

## 🎯 Basic Usage

```rust
use extended_sdk::prelude::*;
use rust_decimal::Decimal;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize client
    dotenvy::dotenv().ok();
    let api_key = std::env::var("EXTENDED_API_KEY")?;
    let config = ExtendedClient::new(api_key).mainnet().build();
    let client = ExtendedClient::from_config(config).await?;

    // Place a limit order
    let order = Order::buy("BTC-USD")
        .quantity(Quantity::new(Decimal::new(1, 3))) // 0.001 BTC
        .at_price(Price::new(Decimal::new(95000, 0))) // $95,000
        .build()?;

    let placed = client.orders.place(order).await?;
    println!("Order placed: {}", placed.id);
    
    Ok(())
}
```
| Feature | Status | Description |
|---------|--------|-------------|
| 🛒 Order Placement | ✅ | Limit, market, reduce-only orders |
| ❌ Order Cancellation | ✅ | Individual, bulk, and mass cancel |
| 💰 Account Management | ✅ | Balance queries, margin tracking |
| 📊 Market Data | ✅ | Market info, stats, configurations |
| 🌊 WebSocket Streams | ✅ | Orderbook, trades, mark prices |
| 🔐 StarkNet Signing | ✅ | Native L2 settlement signatures |
| 📝 Order Modification | ✅ | Cancel-replace pattern |
| 🎯 Builder Routing | ✅ | Custom builder ID support |
| 🛡️ Type Safety | ✅ | Newtype wrappers prevent ID mixing |
| 🔄 Connection Pooling | ✅ | Efficient HTTP/WebSocket management |
| 🔁 Automatic Retries | ✅ | Exponential backoff with jitter |
| 🚫 Zero Unsafe Code | ✅ | 100% safe Rust |

## 📚 Documentation

- **[SDK Quick Start Guide](SDK_GUIDE.md)** - Complete setup and usage guide with examples
- **[Examples Directory](examples/)** - 17 comprehensive examples covering all features
- **[API Reference](https://docs.rs/extended-sdk)** - Full API documentation

## 🧪 Examples

Run any example with `cargo run --example <name>`:

```bash
# Trading
cargo run --example 02_trading          # Place limit & market orders
cargo run --example 09_cancel_orders    # Cancel operations
cargo run --example 10_modify_order     # Modify orders via cancel-replace

# Position Management  
cargo run --example 06_close_position   # Close single position (reduce-only)
cargo run --example 07_close_all_positions  # Close all positions template

# Market Data
cargo run --example 11_websocket_streams    # Real-time orderbook/trades
cargo run --example 15_market_data      # Market information queries
cargo run --example 16_websocket_complete   # Full WebSocket demo

# Advanced Features
cargo run --example 17_builder_id_example   # Custom builder ID routing
cargo run --example 04_market_order     # Market orders with TP/SL
cargo run --example 05_twap_order       # TWAP order execution
cargo run --example 12_leverage_management  # Leverage settings
cargo run --example 13_deposits_withdrawals # Fund management
cargo run --example 14_advanced_order_types # IOC, FOK, Post-Only

# Account
cargo run --example 03_account          # Check balance and margin
cargo run --example 08_account_setup    # Account initialization
```

## ⚙️ Configuration

Required environment variables in `.env`:

```env
EXTENDED_API_KEY=your_api_key
EXTENDED_PUBLIC_KEY=0x...your_stark_public_key
EXTENDED_PRIVATE_KEY=0x...your_stark_private_key
EXTENDED_VAULT_ID=your_vault_id
EXTENDED_CLIENT_ID=your_builder_id
EXTENDED_NETWORK=mainnet
```

Get credentials from [Extended Exchange Settings](https://app.extended.exchange/settings).

## 🔍 Key APIs

### Orders
```rust
// Place orders
client.orders.place(order).await?;
client.orders.place_reduce_only(order).await?;
client.orders.place_with_external_id(order, "custom-id").await?;

// Cancel orders
client.orders.cancel_order(order_id).await?;
client.orders.cancel_all_orders().await?;
client.orders.cancel_all_orders_for_market("BTC-USD").await?;
```

### Account
```rust
let balance = client.account.get_balance().await?;
println!("Available: ${}", balance.available_balance);
println!("Margin used: ${}", balance.used_margin);
```

### Markets
```rust
let markets = client.markets.get_markets().await?;
let btc = client.markets.get_market("BTC-USD").await?;
let stats = client.markets.get_market_stats("BTC-USD").await?;
```

### Streams
```rust
use futures::StreamExt;

let mut stream = client.stream.subscribe_orderbook("BTC-USD", 10).await?;
while let Some(orderbook) = stream.next().await {
    println!("Best bid: {:?}", orderbook.best_bid());
    println!("Best ask: {:?}", orderbook.best_ask());
}
```

## 🚧 Roadmap

- [x] Leverage management endpoints (see `12_leverage_management.rs`)
- [x] Deposit/withdrawal operations (see `13_deposits_withdrawals.rs`)
- [x] Advanced order types - IOC, FOK, Post-Only (see `14_advanced_order_types.rs`)
- [ ] Position queries API integration
- [ ] Order history queries with pagination
- [ ] Trade history with filtering
- [ ] Advanced order types - OCO, trailing stops
- [ ] Multi-market order batching

## 🐛 Troubleshooting

**"Invalid API key"**
- Verify `.env` exists with correct credentials
- Ensure mainnet key for mainnet network (testnet key for testnet)

**"Order cost exceeds balance"**
- Check available balance: `client.account.get_balance().await?`
- Reduce order size or add collateral
- Account for fees (~0.05% taker fee)

**"Position missing for reduce-only"**
- Reduce-only requires existing position on market
- Use opposite side: sell to close long, buy to close short

See [SDK_GUIDE.md](SDK_GUIDE.md) for comprehensive troubleshooting.

## 📊 Performance

- **Order Placement**: ~200-500ms (includes signing)
- **Order Cancellation**: ~100-200ms
- **Balance Queries**: ~50-100ms
- **WebSocket Latency**: ~10-50ms

*Tested on mainnet from US East Coast*

## 🔐 Security

- ✅ All credentials in `.env` (never committed)
- ✅ Native StarkNet signature generation
- ✅ No private key transmission (sign locally)
- ✅ TLS for all API communications
- ✅ Rate limiting protection

## 🤝 Contributing

Contributions welcome! Please:
1. Fork the repo
2. Create feature branch (`git checkout -b feature/amazing-feature`)
3. Commit changes (`git commit -m 'Add amazing feature'`)
4. Push to branch (`git push origin feature/amazing-feature`)
5. Open Pull Request

## 📄 License

This project is licensed under the MIT License - see [LICENSE](LICENSE) file.

## 🔗 Links

- **Website**: https://extended.exchange
- **Documentation**: https://docs.extended.exchange
- **API Docs**: https://api.extended.exchange/docs
- **Discord**: https://discord.gg/extended
- **Twitter**: https://twitter.com/extended_exchange

---

Built with ❤️ by the Extended community | [Full Guide](SDK_GUIDE.md) | [Examples](examples/)

├─────────────────────────────────────┤
│  Type-Safe Domain Models            │
├─────────────────────────────────────┤
│  Cryptography (StarkNet)            │
└─────────────────────────────────────┘
```

## Documentation

- [API Reference](https://docs.extended.exchange/)
- [Examples](./examples/)
- [Design Document](../RUST_SDK_ANALYSIS.md)

## Development

```bash
# Run tests
cargo test

# Run examples
cargo run --example 01_quickstart

# Build docs
cargo doc --open
```

## License

Dual-licensed under MIT OR Apache-2.0
