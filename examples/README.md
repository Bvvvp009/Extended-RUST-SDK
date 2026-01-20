# Extended Rust SDK Examples

Comprehensive examples demonstrating all features of the Extended Rust SDK for perpetual futures trading.

## 📚 Table of Contents

### Getting Started
- [01_quickstart.rs](#01-quickstart) - Minimal setup example
- [02_trading.rs](#02-trading) - Basic order placement
- [03_account.rs](#03-account) - Account management
- [08_account_setup.rs](#08-account-setup) - Complete onboarding guide

### Order Management
- [04_market_order.rs](#04-market-order) - Market orders with TP/SL
- [05_twap_order.rs](#05-twap-order) - Time-weighted average price execution
- [09_cancel_orders.rs](#09-cancel-orders) - Cancel individual or all orders
- [10_modify_order.rs](#10-modify-order) - Modify existing orders
- [14_advanced_order_types.rs](#14-advanced-order-types) - IOC, FOK, Post-Only, etc.
- [17_builder_id_example.rs](#17-builder-id) - Custom builder ID routing

### Position Management
- [06_close_position.rs](#06-close-position) - Close a single position
- [07_close_all_positions.rs](#07-close-all-positions) - Close all open positions
- [12_leverage_management.rs](#12-leverage-management) - Manage leverage settings

### Market Data & Streaming
- [11_websocket_streams.rs](#11-websocket-streams) - Real-time market data
- [15_market_data.rs](#15-market-data) - Market info and analytics
- [16_websocket_complete.rs](#16-websocket-complete) - Full WebSocket demo

### Deposits & Withdrawals
- [13_deposits_withdrawals.rs](#13-deposits-withdrawals) - Fund management

> **Note**: The file `place_limit_order.rs` is a legacy example superseded by `02_trading.rs` and `04_market_order.rs`. It demonstrates low-level order signing but is not recommended for new integrations. Use the numbered examples (01-17) for production code.

## 🚀 Quick Start

### Prerequisites

1. **Install Rust** (if not already installed):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Clone the repository**:
   ```bash
   git clone <repository-url>
   cd extended-sdk
   ```

3. **Set up environment variables**:
   Create a `.env` file in the project root:
   ```env
   EXTENDED_API_KEY=your-api-key-here
   USE_TESTNET=true
   ```

### Running Examples

Run any example using Cargo:

```bash
# Run the quickstart example
cargo run --example 01_quickstart

# Run with release optimizations
cargo run --example 01_quickstart --release

# Run other examples
cargo run --example 04_market_order
cargo run --example 06_close_position
```

## 📖 Example Descriptions

### 01. Quickstart
**File**: `01_quickstart.rs`

Minimal 10-line example showing basic client initialization.

```rust
let config = ExtendedClient::new(api_key).testnet().build();
let client = ExtendedClient::from_config(config).await?;
```

**Topics**: Client setup, configuration, network selection

---

### 02. Trading
**File**: `02_trading.rs`

Basic order placement using the fluent API.

```rust
let order = Order::buy("BTC-USD")
    .quantity(Quantity::new(Decimal::new(1, 3)))
    .at_price(Price::new(Decimal::new(63000, 0)))
    .with_stop_loss(Price::new(Decimal::new(60000, 0)))
    .build()?;
```

**Topics**: Limit orders, market orders, TP/SL, order builder

---

### 03. Account
**File**: `03_account.rs`

Account management and balance checking.

```rust
let balance = client.account.get_balance().await?;
let positions = client.account.get_positions().await?;
```

**Topics**: Balance, positions, account info

---

### 04. Market Order
**File**: `04_market_order.rs`

Market orders with take-profit and stop-loss.

```rust
let order = Order::buy("BTC-USD")
    .quantity(Quantity::new(quantity))
    .at_market()
    .with_take_profit(Price::new(take_profit))
    .with_stop_loss(Price::new(stop_loss))
    .build()?;
```

**Topics**: Market orders, TP/SL, immediate execution

---

### 05. TWAP Order
**File**: `05_twap_order.rs`

Split large orders into smaller slices executed over time.

```rust
for slice_num in 1..=num_slices {
    let slice_order = Order::buy(market_name)
        .quantity(Quantity::new(slice_quantity))
        .build()?;
    
    client.orders.place(slice_order).await?;
    sleep(delay).await;
}
```

**Topics**: TWAP strategy, order slicing, time-based execution

---

### 06. Close Position
**File**: `06_close_position.rs`

Close a specific position using reduce-only orders.

```rust
let close_order = if is_long {
    Order::sell(market_name)
} else {
    Order::buy(market_name)
}
.quantity(Quantity::new(position_size))
.at_market()
.build()?;
```

**Topics**: Position closing, reduce-only orders, risk management

---

### 07. Close All Positions
**File**: `07_close_all_positions.rs`

Close all open positions across all markets.

```rust
for position in positions {
    let close_order = create_close_order(position);
    client.orders.place_reduce_only(close_order).await?;
}
```

**Topics**: Bulk position closing, emergency shutdown, portfolio management

---

### 08. Account Setup
**File**: `08_account_setup.rs`

Complete account setup and onboarding guide.

**Topics**: Environment setup, network selection, account initialization, API testing

---

### 09. Cancel Orders
**File**: `09_cancel_orders.rs`

Cancel individual orders or all orders at once.

```rust
// Cancel by ID
client.orders.cancel_order(order_id).await?;

// Cancel by external ID
client.orders.cancel_order_by_external_id(&external_id).await?;

// Cancel all
client.orders.cancel_all_orders().await?;
```

**Topics**: Order cancellation, mass cancel, order management

---

### 10. Modify Order
**File**: `10_modify_order.rs`

Modify existing orders using cancel-and-replace pattern.

```rust
// Cancel original
client.orders.cancel_order(order_id).await?;

// Place replacement
let new_order = Order::buy(market)
    .quantity(new_qty)
    .at_price(new_price)
    .build()?;
client.orders.place(new_order).await?;
```

**Topics**: Order modification, cancel-replace, atomic updates

---

### 11. WebSocket Streams
**File**: `11_websocket_streams.rs`

Real-time streaming of market data.

```rust
let mut orderbook_stream = client.stream
    .subscribe_orderbook(market_name, depth).await?;

while let Some(update) = orderbook_stream.next().await {
    println!("Orderbook: {:?}", update);
}
```

**Topics**: WebSocket, orderbook, trades, mark price, funding rates

---

### 12. Leverage Management
**File**: `12_leverage_management.rs`

Check and update leverage for different markets.

```rust
// Check current leverage
let leverage = client.account.get_market_leverage(market).await?;

// Update leverage
client.account.update_leverage(market, new_leverage).await?;
```

**Topics**: Leverage, margin, liquidation, risk calculation

---

### 13. Deposits & Withdrawals
**File**: `13_deposits_withdrawals.rs`

Deposit USDC to and withdraw from the exchange.

**Topics**: Bridge contracts, deposits, withdrawals, multi-chain support

**Supported Networks**:
- Ethereum (USDC)
- Arbitrum (USDC)
- Polygon (USDC)
- Avalanche (USDC)
- Base (USDC)
- BNB Chain (USDT)

---

### 14. Advanced Order Types
**File**: `14_advanced_order_types.rs`

IOC, FOK, Post-Only, GTC, GTT, and conditional orders.

```rust
// IOC (Immediate-Or-Cancel)
Order::buy(market).time_in_force(TimeInForce::IOC).build()?;

// Post-Only (Maker-only)
Order::buy(market).post_only(true).build()?;

// Iceberg order
Order::buy(market).iceberg(visible_qty).build()?;
```

**Topics**: Order types, time in force, execution strategies

---

### 15. Market Data
**File**: `15_market_data.rs`

Comprehensive market data and analytics.

```rust
// Get all markets
let markets = client.markets.get_all().await?;

// Get orderbook
let orderbook = client.markets.get_orderbook(market, depth).await?;

// Get recent trades
let trades = client.markets.get_recent_trades(market, 100).await?;

// Get candles
let candles = client.markets.get_candles(market, "1h", 100).await?;
```

**Topics**: Market info, orderbook, trades, candles, funding, analytics

---

### 16. WebSocket Complete Demo
**File**: `16_websocket_complete.rs`

Complete demonstration of all WebSocket streaming features.

```rust
// Subscribe to multiple streams
let mut orderbook = client.stream.subscribe_orderbook(market, 5).await?;
let mut trades = client.stream.subscribe_trades(market).await?;
let mut marks = client.stream.subscribe_mark_price(market).await?;

// Process orderbook updates
while let Some(orderbook) = orderbook_stream.next().await {
    println!("Best bid: {:?}", orderbook.best_bid());
    println!("Best ask: {:?}", orderbook.best_ask());
    println!("Spread: {:?}", orderbook.spread());
}
```

**Topics**: WebSocket multiplexing, orderbook streaming, trade feed, mark prices, real-time data

**Key Features**:
- Real-time orderbook depth updates with bid/ask spread
- Live trade feed with size, price, and timestamp
- Mark price stream for fair price tracking
- Timeout handling and connection management
- Proper cleanup and reconnection patterns

---

### 17. Builder ID Configuration
**File**: `17_builder_id_example.rs`

Configure custom builder IDs for order routing and rebate collection.

```rust
// Default - uses owner's builder code automatically
let order = Order::buy("ETH-USD")
    .quantity(Quantity::new(Decimal::new(1, 2)))
    .at_price(Price::new(Decimal::new(3300, 0)))
    .build()?;

// Custom builder ID for specific routing
let order = Order::buy("ETH-USD")
    .quantity(Quantity::new(Decimal::new(1, 2)))
    .at_price(Price::new(Decimal::new(3300, 0)))
    .with_builder(127955)  // Extended Exchange builder ID
    .build()?;
```

**Topics**: Builder ID configuration, order routing, rebate programs, custom identifiers

**Use Cases**:
- Routing orders through specific liquidity providers
- Collecting builder rebates on order flow
- Tracking orders by integration partner
- Separating order sources for analytics

---

## 🎯 Common Use Cases

### Start a Trading Bot
```rust
// 1. Initialize client
let client = ExtendedClient::from_config(config).await?;

// 2. Subscribe to market data
let mut stream = client.stream.subscribe_orderbook("BTC-USD", 10).await?;

// 3. React to market updates
while let Some(orderbook) = stream.next().await {
    let signal = analyze_market(orderbook);
    if signal.should_trade() {
        let order = create_order(signal);
        client.orders.place(order).await?;
    }
}
```

### Risk Management
```rust
// Check all positions
let positions = client.account.get_positions().await?;

// Close positions exceeding risk limits
for position in positions {
    if position.unrealized_pnl < stop_loss_threshold {
        close_position(&client, position).await?;
    }
}
```

### Market Making
```rust
// Get current orderbook
let orderbook = client.markets.get_orderbook("BTC-USD", 5).await?;

// Place orders around mid price
let mid_price = orderbook.mid_price();
let buy_order = Order::buy("BTC-USD")
    .at_price(mid_price * 0.999)
    .post_only(true)
    .build()?;
let sell_order = Order::sell("BTC-USD")
    .at_price(mid_price * 1.001)
    .post_only(true)
    .build()?;
```

## ⚠️ Important Notes

### Testnet vs Mainnet

**Always start with testnet**:
```rust
let config = ExtendedClient::new(api_key)
    .testnet()  // Use testnet for testing
    .build();
```

Switch to mainnet only after thorough testing:
```rust
let config = ExtendedClient::new(api_key)
    .mainnet()  // Use mainnet for real trading
    .build();
```

### API Keys

**Never commit API keys to version control!**

Use environment variables:
```bash
# .env file (add to .gitignore)
EXTENDED_API_KEY=your-api-key
USE_TESTNET=true
```

### Error Handling

Always handle errors properly:
```rust
match client.orders.place(order).await {
    Ok(placed) => println!("Order placed: {}", placed.id),
    Err(e) => eprintln!("Failed to place order: {}", e),
}
```

### Rate Limits

Be mindful of API rate limits:
- REST API: 100 requests per second
- WebSocket: 10 subscriptions per connection
- Order placement: 50 orders per second

### Builder ID (Order Routing)

The SDK includes a default builder ID (127955 - Extended Exchange) that's automatically applied to all orders. You can override this per-order if needed:

```rust
// Default - automatically uses Extended Exchange (127955)
let order = Order::buy("ETH-USD")
    .quantity(Quantity::new(Decimal::new(1, 3)))
    .at_price(Price::new(Decimal::new(3300, 0)))
    .build()?;

// Custom builder ID
let order = Order::buy("ETH-USD")
    .quantity(Quantity::new(Decimal::new(1, 3)))
    .at_price(Price::new(Decimal::new(3300, 0)))
    .with_builder(999888)  // Your custom builder ID
    .build()?;

// Using BuilderId type with hex conversion
let builder = BuilderId::new(555444);
println!("Builder hex: {}", builder.to_hex()); // 0x879fc
```

See [17_builder_id_example.rs](#17-builder-id) for complete demonstration.

## 🔗 Resources

- **SDK Documentation**: [docs.rs/extended-sdk](https://docs.rs/extended-sdk)
- **API Reference**: [Extended API Docs](https://docs.extended.exchange)
- **Discord Community**: [Join Discord](https://discord.gg/extended)
- **GitHub Issues**: [Report Issues](https://github.com/extended/rust-sdk/issues)

## 📝 License

See [LICENSE](../LICENSE) file for details.

## 🤝 Contributing

Contributions are welcome! Please read our contributing guidelines before submitting PRs.

---

**Happy Trading! 🚀**
