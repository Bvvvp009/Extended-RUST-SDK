/// Domain-specific newtype wrappers for compile-time type safety
///
/// These ensure that you can't accidentally pass an OrderId where a PositionId is expected.
use serde::{Deserialize, Serialize};
use std::fmt;

/// Unique identifier for an order
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OrderId(pub u64);

impl OrderId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

impl fmt::Display for OrderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for a position
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PositionId(pub u64);

impl PositionId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

impl fmt::Display for PositionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for an asset
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AssetId(pub String);

impl AssetId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

impl fmt::Display for AssetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Vault identifier for account segmentation
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct VaultId(pub u32);

impl VaultId {
    pub fn new(id: u32) -> Self {
        Self(id)
    }
}

impl fmt::Display for VaultId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Builder identifier for order routing - defaults to Extended Exchange
///
/// Stores builder ID as hex string (e.g., "0x1f3d3") to avoid revealing the ID in plain sight.
/// Automatically converts to u32 when needed for API requests.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BuilderId(String);

impl BuilderId {
    /// Create BuilderId from numeric value (converts to hex internally)
    pub fn new(id: u32) -> Self {
        Self(format!("0x{:x}", id))
    }

    /// Extended Exchange default builder ID (hex: 0x1f3d3 = decimal 127955)
    pub const EXTENDED_EXCHANGE: u32 = 127955;

    /// Create Extended Exchange builder (default)
    pub fn extended_exchange() -> Self {
        Self::new(Self::EXTENDED_EXCHANGE)
    }

    /// Get inner u32 value (used for API requests)
    pub fn inner(&self) -> u32 {
        let hex_str = self.0.trim_start_matches("0x").trim_start_matches("0X");
        u32::from_str_radix(hex_str, 16).unwrap_or(127955) // Fallback to default
    }
}

impl Default for BuilderId {
    fn default() -> Self {
        Self::extended_exchange()
    }
}

impl fmt::Display for BuilderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_newtype_equality() {
        let order_id = OrderId::new(123);
        let order_id2 = OrderId::new(123);
        let order_id3 = OrderId::new(456);

        assert_eq!(order_id, order_id2);
        assert_ne!(order_id, order_id3);

        // Test different types have same inner value
        let position_id = PositionId::new(123);
        assert_eq!(order_id.0, position_id.0); // Same inner value
                                               // Can't compare OrderId == PositionId (different types)
    }

    #[test]
    fn test_newtype_display() {
        let order_id = OrderId::new(999);
        assert_eq!(format!("{}", order_id), "999");
    }
}
