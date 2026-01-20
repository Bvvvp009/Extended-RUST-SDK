use extended_sdk::client::Config;
/// Integration tests for Extended SDK
/// Run with: cargo test --test integration
use extended_sdk::prelude::*;
use extended_sdk::signer::{DefaultSigner, Domain, Signer};
use rust_decimal::Decimal;

#[test]
fn test_config_from_env() {
    dotenvy::dotenv().ok();

    // Test API key loading
    if let Ok(api_key) = std::env::var("EXTENDED_API_KEY") {
        let config = Config::builder(api_key.clone()).testnet().build();

        assert_eq!(config.api_key, api_key);
        assert_eq!(config.network, Network::Testnet);
        assert_eq!(config.max_retries, 3);
    }
}

#[test]
fn test_network_configuration() {
    let testnet = Network::Testnet;
    let mainnet = Network::Mainnet;

    assert_eq!(testnet.api_url(), "https://testnet-api.extended.exchange");
    assert_eq!(mainnet.api_url(), "https://api.extended.exchange");
    assert_eq!(testnet.ws_url(), "wss://testnet-ws.extended.exchange");
}

#[test]
fn test_config_builder() {
    let config = Config::builder("test-key")
        .testnet()
        .timeout(std::time::Duration::from_secs(60))
        .max_retries(5)
        .enable_logging(false)
        .build();

    assert_eq!(config.api_key, "test-key");
    assert_eq!(config.network, Network::Testnet);
    assert_eq!(config.timeout.as_secs(), 60);
    assert_eq!(config.max_retries, 5);
    assert!(!config.enable_logging);
}

#[test]
fn test_newtype_wrappers() {
    // Test OrderId
    let order_id = OrderId::new(12345);
    assert_eq!(order_id.0, 12345);
    assert_eq!(format!("{}", order_id), "12345");

    // Test PositionId
    let position_id = PositionId::new(67890);
    assert_eq!(position_id.0, 67890);

    // Test VaultId
    let vault_id = VaultId::new(42);
    assert_eq!(vault_id.0, 42);

    // Test Price
    let price = Price::new(Decimal::new(50000, 0));
    assert_eq!(price.value(), Decimal::new(50000, 0));

    // Test Quantity
    let qty = Quantity::new(Decimal::new(10, 0));
    assert!(qty.is_positive());
    assert!(!qty.is_negative());
}

#[test]
fn test_order_builder() {
    // Test buy limit order
    let order = Order::buy("BTC-USD")
        .quantity(Quantity::new(Decimal::new(1, 0)))
        .at_price(Price::new(Decimal::new(50000, 0)))
        .with_stop_loss(Price::new(Decimal::new(48000, 0)))
        .build();

    assert!(order.is_ok());
    let order = order.unwrap();
    assert_eq!(order.side, OrderSide::Buy);
    assert_eq!(order.order_type, OrderType::Limit);
    assert!(order.price.is_some());
    assert!(order.stop_loss.is_some());

    // Test sell market order
    let order = Order::sell("ETH-USD")
        .quantity(Quantity::new(Decimal::new(10, 0)))
        .at_market(Price::new(Decimal::new(3000, 0)))
        .build();

    assert!(order.is_ok());
    let order = order.unwrap();
    assert_eq!(order.side, OrderSide::Sell);
    assert_eq!(order.order_type, OrderType::Market);
    assert!(order.price.is_none());
}

#[test]
fn test_order_builder_validation() {
    // Missing quantity
    let result = Order::buy("BTC-USD")
        .at_price(Price::new(Decimal::new(50000, 0)))
        .build();
    assert!(result.is_err());

    // Missing price for limit order
    let result = Order::buy("BTC-USD")
        .quantity(Quantity::new(Decimal::new(1, 0)))
        .build();
    assert!(result.is_err());
}

#[test]
fn test_market_parsing() {
    let market = Market::new("BTC-USD");
    assert_eq!(market.base_asset(), "BTC");
    assert_eq!(market.quote_asset(), "USD");

    let market = Market::new("ETH-USDC");
    assert_eq!(market.base_asset(), "ETH");
    assert_eq!(market.quote_asset(), "USDC");
}

#[test]
fn test_order_side() {
    assert_eq!(OrderSide::Buy.opposite(), OrderSide::Sell);
    assert_eq!(OrderSide::Sell.opposite(), OrderSide::Buy);
}

#[test]
fn test_price_operations() {
    let p1 = Price::new(Decimal::new(100, 0));
    let p2 = Price::new(Decimal::new(50, 0));

    let sum = p1 + p2;
    assert_eq!(sum.value(), Decimal::new(150, 0));

    let diff = p1 - p2;
    assert_eq!(diff.value(), Decimal::new(50, 0));

    let scaled = p1 * Decimal::new(2, 0);
    assert_eq!(scaled.value(), Decimal::new(200, 0));
}

#[test]
fn test_quantity_operations() {
    let q1 = Quantity::new(Decimal::new(100, 0));
    let q2 = Quantity::new(Decimal::new(50, 0));

    let sum = q1 + q2;
    assert_eq!(sum.value(), Decimal::new(150, 0));

    assert!(q1.is_positive());
    let negative = Quantity::new(Decimal::new(-10, 0));
    assert!(negative.is_negative());
}

#[test]
fn test_notional_calculation() {
    let price = Price::new(Decimal::new(50000, 0));
    let quantity = Quantity::new(Decimal::new(2, 0));
    let notional = Notional::new(price, quantity);

    assert_eq!(notional.value(), Decimal::new(100000, 0));
}

#[test]
fn test_account_margin_ratio() {
    use extended_sdk::types::Balance;

    let account = AccountInfo {
        vault_id: 123,
        usdc_balance: Balance::new(Decimal::new(10000, 0)),
        available_balance: Balance::new(Decimal::new(7000, 0)),
        total_balance: Balance::new(Decimal::new(10000, 0)),
        used_margin: Balance::new(Decimal::new(3000, 0)),
        free_margin: Balance::new(Decimal::new(7000, 0)),
        leverage: 5.0,
    };

    let margin_ratio = account.margin_ratio();
    assert!(margin_ratio > 0.29 && margin_ratio < 0.31); // ~0.3

    assert!(!account.is_liquidation_risk()); // < 0.8
}

#[test]
fn test_position_profitability() {
    use extended_sdk::types::Position;

    let profitable = Position {
        id: PositionId::new(1),
        market: "BTC-USD".to_string(),
        size: Quantity::new(Decimal::new(1, 0)),
        entry_price: Price::new(Decimal::new(50000, 0)),
        current_price: Price::new(Decimal::new(51000, 0)),
        unrealized_pnl: Decimal::new(1000, 0),
        leverage: Decimal::new(1, 0),
    };

    assert!(profitable.is_profitable());

    let unprofitable = Position {
        id: PositionId::new(2),
        market: "ETH-USD".to_string(),
        size: Quantity::new(Decimal::new(10, 0)),
        entry_price: Price::new(Decimal::new(3000, 0)),
        current_price: Price::new(Decimal::new(2900, 0)),
        unrealized_pnl: Decimal::new(-1000, 0),
        leverage: Decimal::new(1, 0),
    };

    assert!(!unprofitable.is_profitable());
}

#[test]
fn test_error_retryability() {
    use extended_sdk::error::ExtendedError;

    // Retryable errors
    assert!(ExtendedError::Timeout(1000).is_retryable());
    assert!(ExtendedError::RateLimited(500).is_retryable());
    assert!(ExtendedError::ServiceUnavailable("test".to_string()).is_retryable());

    // Non-retryable errors
    assert!(!ExtendedError::InvalidApiKey("test".to_string()).is_retryable());
    assert!(!ExtendedError::InvalidMarket("test".to_string()).is_retryable());
}

#[test]
fn test_circuit_breaker() {
    use extended_sdk::client::resilience::{CircuitBreaker, CircuitState};
    use std::time::Duration;

    let mut cb = CircuitBreaker::new(3, Duration::from_secs(60));

    // Initial state is closed
    assert_eq!(cb.state(), CircuitState::Closed);
    assert!(cb.can_proceed());

    // Record failures
    cb.record_failure();
    cb.record_failure();
    assert_eq!(cb.state(), CircuitState::Closed);

    cb.record_failure();
    assert_eq!(cb.state(), CircuitState::Open);
    assert!(!cb.can_proceed());

    // Success resets
    cb.record_success();
    assert_eq!(cb.state(), CircuitState::Closed);
}

#[test]
fn test_retry_config() {
    use extended_sdk::client::resilience::RetryConfig;

    let config = RetryConfig::default_with_max_retries(5);
    assert_eq!(config.max_retries, 5);
    assert_eq!(config.multiplier, 2.0);

    let backoff = config.to_backoff();
    assert_eq!(backoff.initial_interval, config.initial_delay);
}

#[cfg(test)]
mod signer_tests {
    use super::*;

    #[test]
    fn test_signer_creation() {
        dotenvy::dotenv().ok();

        if let (Ok(private_key), Ok(public_key)) = (
            std::env::var("EXTENDED_PRIVATE_KEY"),
            std::env::var("EXTENDED_PUBLIC_KEY"),
        ) {
            let signer = DefaultSigner::from_private_key_hex(&private_key, &public_key);
            assert!(signer.is_ok());

            let signer = signer.unwrap();
            assert_eq!(signer.public_key_hex(), public_key);
        }
    }

    #[test]
    fn test_domain_creation() {
        let domain = Domain::perpetuals_testnet();
        assert_eq!(domain.name, "Perpetuals");
        assert_eq!(domain.version, "v0");
        assert_eq!(domain.chain_id, "SN_SEPOLIA");
        assert_eq!(domain.revision, 1);
    }

    #[test]
    fn test_order_hashing() {
        dotenvy::dotenv().ok();

        if let (Ok(private_key), Ok(public_key)) = (
            std::env::var("EXTENDED_PRIVATE_KEY"),
            std::env::var("EXTENDED_PUBLIC_KEY"),
        ) {
            let signer = DefaultSigner::from_private_key_hex(&private_key, &public_key).unwrap();
            let domain = Domain::perpetuals_testnet();

            // Test order hash generation
            let result = signer.get_order_hash(
                1,          // position_id
                "0x1",      // base_asset_id
                100,        // base_amount
                "0x2",      // quote_asset_id
                5000,       // quote_amount
                "0x3",      // fee_asset_id
                10,         // fee_amount
                1234567890, // expiration
                42,         // salt
                &domain,
            );

            assert!(result.is_ok());
            let hash = result.unwrap();
            println!("Order hash: {:#x}", hash);
        }
    }

    #[test]
    fn test_signing() {
        dotenvy::dotenv().ok();

        if let (Ok(private_key), Ok(public_key)) = (
            std::env::var("EXTENDED_PRIVATE_KEY"),
            std::env::var("EXTENDED_PUBLIC_KEY"),
        ) {
            let signer = DefaultSigner::from_private_key_hex(&private_key, &public_key).unwrap();

            // Create a test hash to sign
            use starknet::core::types::Felt;
            let test_hash = Felt::from_hex("0x123456789abcdef").unwrap();

            let result = signer.sign_hash(&test_hash);
            assert!(result.is_ok());

            let (r, s, v) = result.unwrap();
            println!("Signature: r={:#x}, s={:#x}, v={:#x}", r, s, v);
        }
    }
}
