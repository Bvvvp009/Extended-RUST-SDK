/// Tracing/logging setup
use tracing_subscriber;

/// Initialize structured logging with tracing
pub fn setup_logging() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_target(true)
        .with_thread_ids(true)
        .init();
}
