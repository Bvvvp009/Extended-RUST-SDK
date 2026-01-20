/// Network configuration (testnet, mainnet, custom)
use serde::{Deserialize, Serialize};
use std::fmt;

/// Network environment
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Network {
    Testnet,
    Mainnet,
    Custom(String),
}

impl Network {
    pub fn api_url(&self) -> &str {
        match self {
            Network::Testnet => "https://api.starknet.sepolia.extended.exchange/api/v1",
            Network::Mainnet => "https://api.starknet.extended.exchange/api/v1",
            Network::Custom(url) => url,
        }
    }

    pub fn ws_url(&self) -> &str {
        match self {
            Network::Testnet => "wss://api.starknet.sepolia.extended.exchange/api/v1",
            Network::Mainnet => "wss://api.starknet.extended.exchange/api/v1",
            Network::Custom(_) => "", // Custom network should provide their own WS URL
        }
    }
}

impl fmt::Display for Network {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Network::Testnet => write!(f, "Testnet"),
            Network::Mainnet => write!(f, "Mainnet"),
            Network::Custom(url) => write!(f, "Custom({})", url),
        }
    }
}

impl Default for Network {
    fn default() -> Self {
        Network::Testnet
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_network_urls() {
        let testnet = Network::Testnet;
        assert_eq!(
            testnet.api_url(),
            "https://api.starknet.sepolia.extended.exchange/api/v1"
        );
        assert_eq!(
            testnet.ws_url(),
            "wss://api.starknet.sepolia.extended.exchange/api/v1"
        );

        let mainnet = Network::Mainnet;
        assert_eq!(
            mainnet.api_url(),
            "https://api.starknet.extended.exchange/api/v1"
        );
        assert_eq!(
            mainnet.ws_url(),
            "wss://api.starknet.extended.exchange/api/v1"
        );
    }

    #[test]
    fn test_network_display() {
        assert_eq!(format!("{}", Network::Testnet), "Testnet");
        assert_eq!(format!("{}", Network::Mainnet), "Mainnet");
    }
}
