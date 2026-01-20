/// Stream module for WebSocket and real-time data
pub mod client;
pub mod connection;
pub mod handlers;
pub mod multiplexer;
pub mod types;

pub use client::StreamClient;
pub use connection::{MessageStream, WebSocketConnection};
pub use handlers::StreamHandler;
pub use multiplexer::Multiplexer;
pub use types::*;
