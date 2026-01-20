/// Signature caching for performance

/// Signature cache for repeated operations
pub struct SignerCache {
    // Will be populated with actual caching implementation
}

impl SignerCache {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for SignerCache {
    fn default() -> Self {
        Self::new()
    }
}
