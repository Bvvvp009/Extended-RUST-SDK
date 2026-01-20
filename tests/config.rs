/// Client configuration tests
use extended_sdk::client::Config;
use extended_sdk::types::Network;
use std::time::Duration;

#[test]
fn test_config_builder_default() {
    let config = Config::builder("test-api-key").build();

    assert_eq!(config.api_key, "test-api-key");
    assert_eq!(config.network, Network::Testnet); // default
    assert_eq!(config.timeout, Duration::from_secs(30));
    assert_eq!(config.max_retries, 3);
    assert!(config.enable_logging);
}

#[test]
fn test_config_builder_testnet() {
    let config = Config::builder("key").testnet().build();
    assert_eq!(config.network, Network::Testnet);
}

#[test]
fn test_config_builder_mainnet() {
    let config = Config::builder("key").mainnet().build();
    assert_eq!(config.network, Network::Mainnet);
}

#[test]
fn test_config_builder_custom_network() {
    let config = Config::builder("key")
        .network(Network::Custom("https://custom.api".to_string()))
        .build();

    match config.network {
        Network::Custom(url) => assert_eq!(url, "https://custom.api"),
        _ => panic!("Expected custom network"),
    }
}

#[test]
fn test_config_builder_custom_timeout() {
    let config = Config::builder("key")
        .timeout(Duration::from_secs(60))
        .build();

    assert_eq!(config.timeout, Duration::from_secs(60));
}

#[test]
fn test_config_builder_max_retries() {
    let config = Config::builder("key").max_retries(10).build();
    assert_eq!(config.max_retries, 10);
}

#[test]
fn test_config_builder_logging_disabled() {
    let config = Config::builder("key").enable_logging(false).build();
    assert!(!config.enable_logging);
}

#[test]
fn test_config_builder_chaining() {
    let config = Config::builder("my-key")
        .mainnet()
        .timeout(Duration::from_secs(45))
        .max_retries(5)
        .enable_logging(false)
        .build();

    assert_eq!(config.api_key, "my-key");
    assert_eq!(config.network, Network::Mainnet);
    assert_eq!(config.timeout, Duration::from_secs(45));
    assert_eq!(config.max_retries, 5);
    assert!(!config.enable_logging);
}

#[test]
fn test_config_from_env() {
    dotenvy::dotenv().ok();

    if let Ok(api_key) = std::env::var("EXTENDED_API_KEY") {
        let config = Config::builder(api_key.clone()).testnet().build();

        assert_eq!(config.api_key, api_key);
    }
}
