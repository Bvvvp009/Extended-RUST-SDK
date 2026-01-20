#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

//! # Extended SDK
//!
//! A superior Rust SDK for Extended Exchange - optimized for ease of use, speed, and reliability.
//!
//! ## Quick Start
//!
//! ```no_run
//! use extended_sdk::prelude::*;
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let client = ExtendedClient::new("your-api-key")
//!         .testnet()
//!         .build();
//!
//!     // Your code here
//!     Ok(())
//! }
//! ```

pub mod api;
pub mod client;
pub mod error;
pub mod prelude;
pub mod signer;
pub mod stream;
pub mod types;
pub mod utils;

pub use client::Config;
pub use error::{ExtendedError, Result};

use client::{ConfigBuilder, Transport};
use std::sync::Arc;
use tracing::info;

/// Main Extended SDK client
///
/// This is the entry point for all SDK operations. Create it with `ExtendedClient::new()`
/// and use the builder pattern to configure it.
///
/// # Example
///
/// ```no_run
/// use extended_sdk::ExtendedClient;
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let client = ExtendedClient::new("api-key")
///         .testnet()
///         .build();
///
///     Ok(())
/// }
/// ```
pub struct ExtendedClient {
    config: Arc<Config>,
    transport: Arc<Transport>,
    pub account: Arc<api::AccountApi>,
    pub orders: Arc<api::OrdersApi>,
    pub markets: Arc<api::MarketsApi>,
    pub stream: stream::StreamClient,
}

impl ExtendedClient {
    /// Create a new client builder with the given API key
    pub fn new(api_key: impl Into<String>) -> ConfigBuilder {
        Config::builder(api_key)
    }

    /// Build the client from a configuration
    pub async fn from_config(config: Config) -> Result<Self> {
        if config.enable_logging {
            utils::setup_logging();
        }

        let config_arc = Arc::new(config);
        let transport = Transport::new((*config_arc).clone())?;
        let transport_arc = Arc::new(transport);

        info!(
            network = %config_arc.network,
            timeout_ms = config_arc.timeout.as_millis(),
            max_retries = config_arc.max_retries,
            "Initializing Extended SDK client"
        );

        // Create stream client with appropriate URL
        let stream_url = match &config_arc.network {
            crate::types::Network::Testnet => "wss://testnet-api.extended.exchange/stream",
            crate::types::Network::Mainnet => "wss://api.extended.exchange/stream",
            crate::types::Network::Custom(url) => url.as_str(),
        };

        let stream_client =
            stream::StreamClient::with_api_key(stream_url, config_arc.api_key.clone());

        Ok(Self {
            config: Arc::clone(&config_arc),
            transport: Arc::clone(&transport_arc),
            account: Arc::new(api::AccountApi::new(Arc::clone(&transport_arc))),
            orders: Arc::new(api::OrdersApi::new(Arc::clone(&transport_arc))),
            markets: Arc::new(api::MarketsApi::new((*transport_arc).clone())),
            stream: stream_client,
        })
    }

    /// Get the current configuration
    pub fn config(&self) -> Arc<Config> {
        Arc::clone(&self.config)
    }

    /// Get the HTTP transport
    pub fn transport(&self) -> Arc<Transport> {
        Arc::clone(&self.transport)
    }
}

// Implement From<Config> for convenience
impl ExtendedClient {
    /// Create and build client from configuration (synchronous wrapper)
    pub fn build_sync(config: Config) -> Result<Self> {
        // For sync context, use a basic runtime if needed
        let rt =
            tokio::runtime::Runtime::new().map_err(|e| ExtendedError::Internal(e.to_string()))?;
        rt.block_on(Self::from_config(config))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_builder() {
        let _builder = ExtendedClient::new("test-key");
        // Builder is created successfully
    }
}
