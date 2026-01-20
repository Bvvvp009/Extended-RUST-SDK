/// Error handling tests
use extended_sdk::error::ExtendedError;

#[test]
fn test_error_retryability() {
    // Retryable errors
    assert!(ExtendedError::Timeout(1000).is_retryable());
    assert!(ExtendedError::RateLimited(500).is_retryable());
    assert!(ExtendedError::ServiceUnavailable("test".to_string()).is_retryable());

    // Non-retryable errors
    assert!(!ExtendedError::InvalidApiKey("bad key".to_string()).is_retryable());
    assert!(!ExtendedError::InvalidMarket("unknown".to_string()).is_retryable());
    assert!(!ExtendedError::InvalidOrder("bad order".to_string()).is_retryable());
}

#[test]
fn test_error_transience() {
    // Transient errors
    assert!(ExtendedError::Timeout(1000).is_transient());
    assert!(ExtendedError::RateLimited(500).is_transient());
    assert!(ExtendedError::ServiceUnavailable("test".to_string()).is_transient());

    // Non-transient errors
    assert!(!ExtendedError::InvalidApiKey("bad key".to_string()).is_transient());
    assert!(!ExtendedError::InvalidMarket("unknown".to_string()).is_transient());
}

#[test]
fn test_error_suggested_retry() {
    // Timeout suggests 100ms retry
    assert_eq!(ExtendedError::Timeout(1000).suggested_retry_ms(), Some(100));

    // Rate limit provides explicit retry time
    assert_eq!(
        ExtendedError::RateLimited(2500).suggested_retry_ms(),
        Some(2500)
    );

    // Service unavailable suggests 500ms retry
    assert_eq!(
        ExtendedError::ServiceUnavailable("test".to_string()).suggested_retry_ms(),
        Some(500)
    );

    // Non-retryable errors have no suggestion
    assert_eq!(
        ExtendedError::InvalidApiKey("test".to_string()).suggested_retry_ms(),
        None
    );
}

#[test]
fn test_error_display() {
    let error = ExtendedError::InvalidApiKey("test-key".to_string());
    assert_eq!(format!("{}", error), "Invalid API key: test-key");

    let error = ExtendedError::RateLimited(1000);
    assert_eq!(format!("{}", error), "Rate limited: retry after 1000ms");

    let error = ExtendedError::Timeout(5000);
    assert_eq!(format!("{}", error), "Request timeout after 5000ms");
}

#[tokio::test]
async fn test_error_from_reqwest() {
    use std::time::Duration;

    // Test timeout error conversion
    let result = reqwest::Client::builder()
        .timeout(Duration::from_millis(1))
        .build()
        .unwrap()
        .get("https://httpbin.org/delay/10")
        .send()
        .await;

    // This should timeout or fail
    if let Err(e) = result {
        let extended_error: ExtendedError = e.into();
        match extended_error {
            ExtendedError::Timeout(_) | ExtendedError::HttpError(_) => {
                // Expected
            }
            _ => panic!("Expected timeout or HTTP error"),
        }
    }
}

#[test]
fn test_error_chain() {
    let error = ExtendedError::Internal("test error".to_string());

    assert!(!error.is_retryable());
    assert!(!error.is_transient());
}
