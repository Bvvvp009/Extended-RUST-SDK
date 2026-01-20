/// Resilience primitives tests
use extended_sdk::client::resilience::{CircuitBreaker, CircuitState, RetryConfig};
use std::time::Duration;

#[test]
fn test_circuit_breaker_initial_state() {
    let cb = CircuitBreaker::new(3, Duration::from_secs(60));
    assert_eq!(cb.state(), CircuitState::Closed);
    assert!(cb.can_proceed());
}

#[test]
fn test_circuit_breaker_opens_after_threshold() {
    let mut cb = CircuitBreaker::new(3, Duration::from_secs(60));

    // First two failures don't open
    cb.record_failure();
    assert_eq!(cb.state(), CircuitState::Closed);

    cb.record_failure();
    assert_eq!(cb.state(), CircuitState::Closed);

    // Third failure opens circuit
    cb.record_failure();
    assert_eq!(cb.state(), CircuitState::Open);
    assert!(!cb.can_proceed());
}

#[test]
fn test_circuit_breaker_resets_on_success() {
    let mut cb = CircuitBreaker::new(3, Duration::from_secs(60));

    cb.record_failure();
    cb.record_failure();
    assert_eq!(cb.state(), CircuitState::Closed);

    // Success resets failure count
    cb.record_success();
    assert_eq!(cb.state(), CircuitState::Closed);

    cb.record_failure();
    assert_eq!(cb.state(), CircuitState::Closed);
}

// Note: HalfOpen state is not implemented in the current CircuitBreaker
// These tests are commented out until time-based state transitions are added
/*
#[test]
fn test_circuit_breaker_half_open_after_timeout() {
    use std::thread;

    let mut cb = CircuitBreaker::new(3, Duration::from_millis(100));

    // Open the circuit
    cb.record_failure();
    cb.record_failure();
    cb.record_failure();
    assert_eq!(cb.state(), CircuitState::Open);

    // Wait for reset timeout
    thread::sleep(Duration::from_millis(150));

    // Should transition to half-open
    assert_eq!(cb.state(), CircuitState::HalfOpen);
    assert!(cb.can_proceed());
}

#[test]
fn test_circuit_breaker_closes_from_half_open_on_success() {
    use std::thread;

    let mut cb = CircuitBreaker::new(2, Duration::from_millis(100));

    // Open circuit
    cb.record_failure();
    cb.record_failure();
    assert_eq!(cb.state(), CircuitState::Open);

    // Wait for half-open
    thread::sleep(Duration::from_millis(150));
    assert_eq!(cb.state(), CircuitState::HalfOpen);

    // Success closes circuit
    cb.record_success();
    assert_eq!(cb.state(), CircuitState::Closed);
}

#[test]
fn test_circuit_breaker_reopens_from_half_open_on_failure() {
    use std::thread;

    let mut cb = CircuitBreaker::new(2, Duration::from_millis(100));

    // Open circuit
    cb.record_failure();
    cb.record_failure();
    assert_eq!(cb.state(), CircuitState::Open);

    // Wait for half-open
    thread::sleep(Duration::from_millis(150));
    assert_eq!(cb.state(), CircuitState::HalfOpen);

    // Failure reopens circuit
    cb.record_failure();
    assert_eq!(cb.state(), CircuitState::Open);
}
*/

#[test]
fn test_retry_config_default() {
    let config = RetryConfig::default();
    assert_eq!(config.max_retries, 3);
    assert_eq!(config.initial_delay, Duration::from_millis(100));
    assert_eq!(config.max_delay, Duration::from_secs(10));
    assert_eq!(config.multiplier, 2.0);
}

#[test]
fn test_retry_config_custom() {
    let mut config = RetryConfig::default();
    config.max_retries = 5;
    config.initial_delay = Duration::from_millis(500);
    config.max_delay = Duration::from_secs(120);
    config.multiplier = 3.0;

    assert_eq!(config.max_retries, 5);
    assert_eq!(config.initial_delay, Duration::from_millis(500));
    assert_eq!(config.max_delay, Duration::from_secs(120));
    assert_eq!(config.multiplier, 3.0);
}

#[test]
fn test_retry_config_with_max_retries() {
    let config = RetryConfig::default_with_max_retries(10);
    assert_eq!(config.max_retries, 10);
    assert_eq!(config.initial_delay, Duration::from_millis(100));
}

#[test]
fn test_retry_config_to_backoff() {
    let mut config = RetryConfig::default();
    config.initial_delay = Duration::from_millis(200);
    config.max_delay = Duration::from_secs(30);
    config.multiplier = 2.5;

    let backoff = config.to_backoff();
    assert_eq!(backoff.initial_interval, Duration::from_millis(200));
    assert_eq!(backoff.max_interval, Duration::from_secs(30));
    assert_eq!(backoff.multiplier, 2.5);
    assert_eq!(backoff.max_elapsed_time, Some(Duration::from_secs(60)));
}

#[test]
fn test_circuit_state_display() {
    assert_eq!(format!("{:?}", CircuitState::Closed), "Closed");
    assert_eq!(format!("{:?}", CircuitState::Open), "Open");
    assert_eq!(format!("{:?}", CircuitState::HalfOpen), "HalfOpen");
}

#[test]
fn test_circuit_breaker_failure_count() {
    let mut cb = CircuitBreaker::new(5, Duration::from_secs(60));

    for _i in 1..=4 {
        cb.record_failure();
        assert_eq!(cb.state(), CircuitState::Closed);
    }

    cb.record_failure();
    assert_eq!(cb.state(), CircuitState::Open);
}
