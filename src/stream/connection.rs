/// WebSocket connection management
use crate::error::{ExtendedError, Result};
use futures::{
    stream::{SplitSink, SplitStream},
    SinkExt, StreamExt,
};
use serde::de::DeserializeOwned;
use std::sync::Arc;
use tokio::net::TcpStream;
use tokio::sync::{broadcast, mpsc, Mutex};
use tokio::time::{interval, Duration};
use tokio_tungstenite::{
    connect_async, tungstenite::protocol::Message, MaybeTlsStream, WebSocketStream,
};
use tracing::{debug, error, info, warn};

type WsStream = WebSocketStream<MaybeTlsStream<TcpStream>>;
type WsSink = SplitSink<WsStream, Message>;
type WsStreamHalf = SplitStream<WsStream>;

/// WebSocket connection with automatic reconnection
pub struct WebSocketConnection {
    url: String,
    api_key: Option<String>,
    sender: Arc<Mutex<Option<WsSink>>>,
    receiver_tx: broadcast::Sender<Message>,
    connected: Arc<Mutex<bool>>,
    message_count: Arc<Mutex<u64>>,
}

impl WebSocketConnection {
    /// Create a new WebSocket connection
    pub fn new(url: impl Into<String>, api_key: Option<String>) -> Self {
        let (receiver_tx, _) = broadcast::channel(1000); // Buffer up to 1000 messages

        Self {
            url: url.into(),
            api_key,
            sender: Arc::new(Mutex::new(None)),
            receiver_tx,
            connected: Arc::new(Mutex::new(false)),
            message_count: Arc::new(Mutex::new(0)),
        }
    }

    /// Connect to WebSocket server
    pub async fn connect(&self) -> Result<()> {
        info!("Connecting to WebSocket: {}", self.url);

        // Connect to WebSocket
        let (ws_stream, response) = connect_async(&self.url)
            .await
            .map_err(|e| ExtendedError::WebSocketError(format!("Connection failed: {}", e)))?;

        info!("WebSocket connected: {:?}", response.status());

        // Split into sender and receiver
        let (write, read) = ws_stream.split();

        // Store sender
        *self.sender.lock().await = Some(write);
        *self.connected.lock().await = true;

        // Start reading messages
        self.start_receiver(read).await;

        // Start heartbeat
        self.start_heartbeat().await;

        Ok(())
    }

    /// Send a message
    pub async fn send<T: serde::Serialize>(&self, message: &T) -> Result<()> {
        let json =
            serde_json::to_string(message).map_err(|e| ExtendedError::SerializationError(e))?;

        let mut sender = self.sender.lock().await;
        if let Some(ref mut ws) = *sender {
            ws.send(Message::Text(json))
                .await
                .map_err(|e| ExtendedError::WebSocketError(format!("Send failed: {}", e)))?;
            Ok(())
        } else {
            Err(ExtendedError::WebSocketError("Not connected".to_string()))
        }
    }

    /// Send ping
    pub async fn ping(&self) -> Result<()> {
        let mut sender = self.sender.lock().await;
        if let Some(ref mut ws) = *sender {
            ws.send(Message::Ping(vec![]))
                .await
                .map_err(|e| ExtendedError::WebSocketError(format!("Ping failed: {}", e)))?;
            debug!("Sent ping");
            Ok(())
        } else {
            Err(ExtendedError::WebSocketError("Not connected".to_string()))
        }
    }

    /// Close connection
    pub async fn close(&self) -> Result<()> {
        info!("Closing WebSocket connection");

        let mut sender = self.sender.lock().await;
        if let Some(ref mut ws) = *sender {
            ws.send(Message::Close(None))
                .await
                .map_err(|e| ExtendedError::WebSocketError(format!("Close failed: {}", e)))?;
        }

        *self.connected.lock().await = false;
        Ok(())
    }

    /// Check if connected
    pub async fn is_connected(&self) -> bool {
        *self.connected.lock().await
    }

    /// Get message count
    pub async fn message_count(&self) -> u64 {
        *self.message_count.lock().await
    }

    /// Start receiving messages in background
    async fn start_receiver(&self, mut read: WsStreamHalf) {
        let receiver_tx = self.receiver_tx.clone();
        let connected = self.connected.clone();
        let message_count = self.message_count.clone();

        tokio::spawn(async move {
            while let Some(message) = read.next().await {
                match message {
                    Ok(msg) => {
                        match msg {
                            Message::Text(text) => {
                                debug!("Received text: {}", &text[..text.len().min(100)]);
                                *message_count.lock().await += 1;
                                let _ = receiver_tx.send(Message::Text(text));
                            }
                            Message::Binary(data) => {
                                debug!("Received binary: {} bytes", data.len());
                                *message_count.lock().await += 1;
                                let _ = receiver_tx.send(Message::Binary(data));
                            }
                            Message::Ping(data) => {
                                debug!("Received ping");
                                // Pong is automatically sent by tungstenite
                            }
                            Message::Pong(_) => {
                                debug!("Received pong");
                            }
                            Message::Close(frame) => {
                                info!("WebSocket closed: {:?}", frame);
                                *connected.lock().await = false;
                                break;
                            }
                            Message::Frame(_) => {}
                        }
                    }
                    Err(e) => {
                        error!("WebSocket error: {}", e);
                        *connected.lock().await = false;
                        break;
                    }
                }
            }
            info!("WebSocket receiver stopped");
        });
    }

    /// Start heartbeat to keep connection alive
    async fn start_heartbeat(&self) {
        let sender = self.sender.clone();
        let connected = self.connected.clone();

        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(30));

            loop {
                ticker.tick().await;

                if !*connected.lock().await {
                    break;
                }

                let mut sender_guard = sender.lock().await;
                if let Some(ref mut ws) = *sender_guard {
                    if let Err(e) = ws.send(Message::Ping(vec![])).await {
                        error!("Heartbeat ping failed: {}", e);
                        break;
                    }
                    debug!("Heartbeat ping sent");
                }
            }
            info!("Heartbeat stopped");
        });
    }

    /// Create a stream receiver for a specific data type
    pub fn stream<T>(&self) -> MessageStream<T>
    where
        T: DeserializeOwned + Send + 'static,
    {
        let (tx, rx) = mpsc::unbounded_channel();

        // Subscribe to broadcast channel
        let mut main_receiver = self.receiver_tx.subscribe();

        // Forward and parse messages
        tokio::spawn(async move {
            loop {
                match main_receiver.recv().await {
                    Ok(msg) => {
                        if let Message::Text(text) = msg {
                            match serde_json::from_str::<T>(&text) {
                                Ok(parsed) => {
                                    if tx.send(parsed).is_err() {
                                        break; // Receiver dropped
                                    }
                                }
                                Err(e) => {
                                    warn!("Failed to parse message: {}", e);
                                }
                            }
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(skipped)) => {
                        warn!("Stream lagged, skipped {} messages", skipped);
                    }
                    Err(broadcast::error::RecvError::Closed) => {
                        break;
                    }
                }
            }
        });

        MessageStream { receiver: rx }
    }
}

/// Stream of parsed messages
pub struct MessageStream<T> {
    receiver: mpsc::UnboundedReceiver<T>,
}

impl<T> MessageStream<T> {
    /// Receive next message
    pub async fn next(&mut self) -> Option<T> {
        self.receiver.recv().await
    }

    /// Try to receive without blocking
    pub fn try_next(&mut self) -> Option<T> {
        self.receiver.try_recv().ok()
    }
}

impl<T> futures::Stream for MessageStream<T>
where
    T: Unpin,
{
    type Item = T;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        self.receiver.poll_recv(cx)
    }
}
