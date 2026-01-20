/// Client configuration builder
use crate::error::Result;
use crate::types::Network;
use std::time::Duration;

/// SDK configuration
#[derive(Debug, Clone)]
pub struct Config {
    pub api_key: String,
    pub network: Network,
    pub timeout: Duration,
    pub max_retries: u32,
    pub enable_logging: bool,
}

impl Config {
    /// Create a new configuration builder
    pub fn builder(api_key: impl Into<String>) -> ConfigBuilder {
        ConfigBuilder {
            api_key: api_key.into(),
            network: Network::Testnet,
            timeout: Duration::from_secs(30),
            max_retries: 3,
            enable_logging: true,
        }
    }

    /// Load API key from environment variable
    pub fn from_env() -> Result<String> {
        std::env::var("EXTENDED_API_KEY").map_err(|_| {
            crate::error::ExtendedError::MissingConfig(
                "EXTENDED_API_KEY environment variable not set".to_string(),
            )
        })
    }
}

/// Configuration builder for fluent API
#[derive(Debug, Clone)]
pub struct ConfigBuilder {
    api_key: String,
    network: Network,
    timeout: Duration,
    max_retries: u32,
    enable_logging: bool,
}

impl ConfigBuilder {
    pub fn network(mut self, network: Network) -> Self {
        self.network = network;
        self
    }

    pub fn testnet(mut self) -> Self {
        self.network = Network::Testnet;
        self
    }

    pub fn mainnet(mut self) -> Self {
        self.network = Network::Mainnet;
        self
    }

    pub fn timeout(mut self, duration: Duration) -> Self {
        self.timeout = duration;
        self
    }

    pub fn max_retries(mut self, retries: u32) -> Self {
        self.max_retries = retries;
        self
    }

    pub fn enable_logging(mut self, enabled: bool) -> Self {
        self.enable_logging = enabled;
        self
    }

    pub fn build(self) -> Config {
        Config {
            api_key: self.api_key,
            network: self.network,
            timeout: self.timeout,
            max_retries: self.max_retries,
            enable_logging: self.enable_logging,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_builder() {
        let config = Config::builder("test-key")
            .testnet()
            .timeout(Duration::from_secs(60))
            .max_retries(5)
            .build();

        assert_eq!(config.api_key, "test-key");
        assert_eq!(config.network, Network::Testnet);
        assert_eq!(config.timeout, Duration::from_secs(60));
        assert_eq!(config.max_retries, 5);
    }
}
