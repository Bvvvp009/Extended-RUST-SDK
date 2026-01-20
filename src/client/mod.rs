/// Client module containing configuration and HTTP layer
pub mod config;
pub mod resilience;
pub mod transport;

pub use config::{Config, ConfigBuilder};
pub use resilience::{CircuitBreaker, RetryConfig};
pub use transport::Transport;
