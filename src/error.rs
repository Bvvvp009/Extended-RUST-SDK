/// Comprehensive error types for the Extended SDK.
///
/// This module defines all possible errors that can occur when using the SDK,
/// with clear, actionable messages and context for debugging.
use thiserror::Error;

/// Primary result type for SDK operations
pub type Result<T> = std::result::Result<T, ExtendedError>;

/// Extended SDK error types
#[derive(Error, Debug)]
pub enum ExtendedError {
    // === Configuration Errors ===
    #[error("Invalid API key: {0}")]
    InvalidApiKey(String),

    #[error("Authentication failed: {0}")]
    AuthenticationError(String),

    #[error("Missing required configuration: {0}")]
    MissingConfig(String),

    #[error("Invalid network configuration: {0}")]
    InvalidNetwork(String),

    // === Network Errors ===
    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),

    #[error("WebSocket connection failed: {0}")]
    WebSocketError(String),

    #[error("WebSocket disconnected unexpectedly")]
    WebSocketDisconnected,

    #[error("Request timeout after {0}ms")]
    Timeout(u64),

    #[error("Rate limited: retry after {0}ms")]
    RateLimited(u64),

    #[error("Service temporarily unavailable: {0}")]
    ServiceUnavailable(String),

    // === API Errors ===
    #[error("API error {code}: {message}")]
    ApiError { code: u16, message: String },

    #[error("Invalid market: {0}")]
    InvalidMarket(String),

    #[error("Invalid order: {0}")]
    InvalidOrder(String),

    #[error("Order not found: {0}")]
    OrderNotFound(String),

    #[error("Insufficient balance: need {required}, have {available}")]
    InsufficientBalance { required: String, available: String },

    #[error("Position not found: {0}")]
    PositionNotFound(String),

    #[error("Cannot execute order: {0}")]
    OrderExecutionFailed(String),

    // === Serialization Errors ===
    #[error("JSON serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("Invalid data format: {0}")]
    InvalidDataFormat(String),

    // === Signing/Crypto Errors ===
    #[error("Signing failed: {0}")]
    SigningFailed(String),

    #[error("Invalid signature: {0}")]
    InvalidSignature(String),

    #[error("Key derivation failed: {0}")]
    KeyDerivationFailed(String),

    // === Stream Errors ===
    #[error("Stream subscription failed: {0}")]
    SubscriptionFailed(String),

    #[error("Stream closed unexpectedly")]
    StreamClosed,

    #[error("Invalid stream message: {0}")]
    InvalidStreamMessage(String),

    // === Circuit Breaker ===
    #[error("Service circuit breaker is open - too many recent failures")]
    CircuitBreakerOpen,

    // === Generic/Unknown ===
    #[error("Internal SDK error: {0}")]
    Internal(String),

    #[error("Unknown error: {0}")]
    Unknown(String),
}

impl ExtendedError {
    /// Check if this error is retryable
    pub fn is_retryable(&self) -> bool {
        match self {
            ExtendedError::Timeout(_)
            | ExtendedError::RateLimited(_)
            | ExtendedError::ServiceUnavailable(_)
            | ExtendedError::WebSocketDisconnected => true,
            ExtendedError::HttpError(e) => e.is_timeout() || e.is_request(),
            _ => false,
        }
    }

    /// Check if error suggests the service is temporarily unavailable
    pub fn is_transient(&self) -> bool {
        matches!(
            self,
            ExtendedError::ServiceUnavailable(_)
                | ExtendedError::WebSocketDisconnected
                | ExtendedError::Timeout(_)
                | ExtendedError::RateLimited(_)
        )
    }

    /// Check if error is permanent (shouldn't retry)
    pub fn is_permanent(&self) -> bool {
        matches!(
            self,
            ExtendedError::InvalidApiKey(_)
                | ExtendedError::InvalidMarket(_)
                | ExtendedError::InvalidOrder(_)
                | ExtendedError::InvalidSignature(_)
                | ExtendedError::CircuitBreakerOpen
        )
    }

    /// Get the suggested retry delay in milliseconds
    pub fn suggested_retry_ms(&self) -> Option<u64> {
        match self {
            ExtendedError::RateLimited(ms) => Some(*ms),
            ExtendedError::Timeout(_) => Some(100),
            ExtendedError::ServiceUnavailable(_) => Some(500),
            ExtendedError::WebSocketDisconnected => Some(200),
            _ => None,
        }
    }
}

/// Context for providing additional debugging information
pub struct ErrorContext {
    pub operation: String,
    pub details: Option<String>,
}

impl ErrorContext {
    pub fn new(operation: impl Into<String>) -> Self {
        Self {
            operation: operation.into(),
            details: None,
        }
    }

    pub fn with_details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }
}
