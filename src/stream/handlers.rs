/// Stream handlers for real-time data
use serde::{Deserialize, Serialize};

/// Base trait for stream event handlers
pub trait StreamHandler: Send + Sync {
    fn handle_event(&self, data: &str);
}

/// Common stream message types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamMessage {
    pub id: String,
    pub data: serde_json::Value,
}
