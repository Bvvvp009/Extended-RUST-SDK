/// Unit tests for core types
use extended_sdk::prelude::*;
use rust_decimal::Decimal;

#[test]
fn test_order_id_newtype() {
    let id = OrderId::new(999);
    assert_eq!(id.0, 999);
    assert_eq!(format!("{}", id), "999");
}

#[test]
fn test_position_id_newtype() {
    let id = PositionId::new(123);
    assert_eq!(id.0, 123);
}

#[test]
fn test_vault_id_newtype() {
    let id = VaultId::new(456);
    assert_eq!(id.0, 456);
}

#[test]
fn test_asset_id_newtype() {
    let id = AssetId::new("BTC");
    assert_eq!(id.0, "BTC");
}

#[test]
fn test_price_arithmetic() {
    let p1 = Price::new(Decimal::new(100, 0));
    let p2 = Price::new(Decimal::new(50, 0));

    // Addition
    let sum = p1 + p2;
    assert_eq!(sum.value(), Decimal::new(150, 0));

    // Subtraction
    let diff = p1 - p2;
    assert_eq!(diff.value(), Decimal::new(50, 0));

    // Multiplication
    let double = p1 * Decimal::new(2, 0);
    assert_eq!(double.value(), Decimal::new(200, 0));
}

#[test]
fn test_quantity_arithmetic() {
    let q1 = Quantity::new(Decimal::new(10, 0));
    let q2 = Quantity::new(Decimal::new(5, 0));

    let sum = q1 + q2;
    assert_eq!(sum.value(), Decimal::new(15, 0));

    let diff = q1 - q2;
    assert_eq!(diff.value(), Decimal::new(5, 0));
}

#[test]
fn test_quantity_sign_checks() {
    let positive = Quantity::new(Decimal::new(10, 0));
    assert!(positive.is_positive());
    assert!(!positive.is_negative());

    let negative = Quantity::new(Decimal::new(-5, 0));
    assert!(!negative.is_positive());
    assert!(negative.is_negative());

    let zero = Quantity::new(Decimal::ZERO);
    assert!(!zero.is_positive());
    assert!(!zero.is_negative());
}

#[test]
fn test_balance_operations() {
    let balance = Balance::new(Decimal::new(1000, 0));
    assert_eq!(balance.value(), Decimal::new(1000, 0));
    assert!(balance.is_positive());

    let zero_balance = Balance::new(Decimal::ZERO);
    assert!(!zero_balance.is_positive());
}

#[test]
fn test_market_type() {
    let market = Market::from("BTC-USD");
    assert_eq!(market.base_asset(), "BTC");
    assert_eq!(market.quote_asset(), "USD");

    let market2: Market = "ETH-USDC".into();
    assert_eq!(format!("{}", market2), "ETH-USDC");
}

#[test]
fn test_order_side_enum() {
    assert_eq!(format!("{}", OrderSide::Buy), "BUY");
    assert_eq!(format!("{}", OrderSide::Sell), "SELL");

    assert_eq!(OrderSide::Buy.opposite(), OrderSide::Sell);
    assert_eq!(OrderSide::Sell.opposite(), OrderSide::Buy);
}

#[test]
fn test_order_type_enum() {
    assert_eq!(format!("{}", OrderType::Limit), "LIMIT");
    assert_eq!(format!("{}", OrderType::Market), "MARKET");
}

#[test]
fn test_order_status_enum() {
    assert_eq!(format!("{}", OrderStatus::Pending), "PENDING");
    assert_eq!(format!("{}", OrderStatus::Open), "OPEN");
    assert_eq!(format!("{}", OrderStatus::Filled), "FILLED");
    assert_eq!(format!("{}", OrderStatus::Cancelled), "CANCELLED");
}

#[test]
fn test_network_urls() {
    let testnet = Network::Testnet;
    assert_eq!(testnet.api_url(), "https://testnet-api.extended.exchange");
    assert_eq!(testnet.ws_url(), "wss://testnet-ws.extended.exchange");

    let mainnet = Network::Mainnet;
    assert_eq!(mainnet.api_url(), "https://api.extended.exchange");
    assert_eq!(mainnet.ws_url(), "wss://ws.extended.exchange");
}

#[test]
fn test_network_default() {
    let default = Network::default();
    assert_eq!(default, Network::Testnet);
}

#[test]
fn test_order_builder_buy() {
    let order = Order::buy("BTC-USD")
        .quantity(Quantity::new(Decimal::new(1, 0)))
        .at_price(Price::new(Decimal::new(60000, 0)))
        .build()
        .unwrap();

    assert_eq!(order.side, OrderSide::Buy);
    assert_eq!(order.order_type, OrderType::Limit);
    assert!(order.price.is_some());
    assert_eq!(order.price.unwrap().value(), Decimal::new(60000, 0));
}

#[test]
fn test_order_builder_sell_market() {
    let order = Order::sell("ETH-USD")
        .quantity(Quantity::new(Decimal::new(5, 0)))
        .at_market(Price::new(Decimal::new(3000, 0)))
        .build()
        .unwrap();

    assert_eq!(order.side, OrderSide::Sell);
    assert_eq!(order.order_type, OrderType::Market);
    assert!(order.price.is_none());
}

#[test]
fn test_order_builder_with_tpsl() {
    let order = Order::buy("SOL-USD")
        .quantity(Quantity::new(Decimal::new(100, 0)))
        .at_price(Price::new(Decimal::new(100, 0)))
        .with_stop_loss(Price::new(Decimal::new(95, 0)))
        .with_take_profit(Price::new(Decimal::new(110, 0)))
        .build()
        .unwrap();

    assert!(order.stop_loss.is_some());
    assert!(order.take_profit.is_some());
    assert_eq!(order.stop_loss.unwrap().value(), Decimal::new(95, 0));
    assert_eq!(order.take_profit.unwrap().value(), Decimal::new(110, 0));
}

#[test]
fn test_order_builder_missing_quantity() {
    let result = Order::buy("BTC-USD")
        .at_price(Price::new(Decimal::new(60000, 0)))
        .build();

    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Quantity is required"));
}

#[test]
fn test_order_builder_limit_missing_price() {
    let result = Order::buy("BTC-USD")
        .quantity(Quantity::new(Decimal::new(1, 0)))
        .build();

    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Price is required"));
}

#[test]
fn test_order_builder_market_no_price() {
    let result = Order::buy("BTC-USD")
        .quantity(Quantity::new(Decimal::new(1, 0)))
        .at_market(Price::new(Decimal::new(60000, 0)))
        .build();

    assert!(result.is_ok());
    let order = result.unwrap();
    assert!(order.price.is_none());
}
