/// WebSocket Stream Client for real-time market data
use crate::error::Result;
use crate::stream::connection::{MessageStream, WebSocketConnection};
use crate::stream::types::*;
use std::sync::Arc;

/// Stream client for subscribing to real-time market data
pub struct StreamClient {
    stream_url: String,
    api_key: Option<String>,
}

impl StreamClient {
    /// Create a new stream client
    pub fn new(stream_url: impl Into<String>) -> Self {
        Self {
            stream_url: stream_url.into(),
            api_key: None,
        }
    }

    /// Create a new stream client with API key for private streams
    pub fn with_api_key(stream_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            stream_url: stream_url.into(),
            api_key: Some(api_key.into()),
        }
    }

    /// Subscribe to orderbook updates for a specific market
    ///
    /// # Arguments
    /// * `market` - Market name (e.g., "BTC-USD")
    /// * `depth` - Orderbook depth (number of levels per side)
    ///
    /// # Example
    /// ```no_run
    /// # use extended_sdk::stream::StreamClient;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = StreamClient::new("wss://api.extended.exchange/stream");
    /// let mut stream = client.subscribe_orderbook("BTC-USD", 10).await?;
    ///
    /// while let Some(update) = stream.next().await {
    ///     println!("Orderbook: {:?}", update);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn subscribe_orderbook(
        &self,
        market: impl AsRef<str>,
        depth: u32,
    ) -> Result<MessageStream<OrderbookUpdate>> {
        let url = format!(
            "{}/orderbooks/{}?depth={}",
            self.stream_url,
            market.as_ref(),
            depth
        );

        let connection = Arc::new(WebSocketConnection::new(url, self.api_key.clone()));
        connection.connect().await?;

        Ok(connection.stream::<OrderbookUpdate>())
    }

    /// Subscribe to all orderbooks
    pub async fn subscribe_all_orderbooks(
        &self,
        depth: u32,
    ) -> Result<MessageStream<OrderbookUpdate>> {
        let url = format!("{}/orderbooks?depth={}", self.stream_url, depth);

        let connection = Arc::new(WebSocketConnection::new(url, self.api_key.clone()));
        connection.connect().await?;

        Ok(connection.stream::<OrderbookUpdate>())
    }

    /// Subscribe to public trades for a specific market
    ///
    /// # Example
    /// ```no_run
    /// # use extended_sdk::stream::StreamClient;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = StreamClient::new("wss://api.extended.exchange/stream");
    /// let mut stream = client.subscribe_trades("BTC-USD").await?;
    ///
    /// while let Some(trade) = stream.next().await {
    ///     println!("Trade: {} {} @ ${}", trade.side, trade.size, trade.price);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn subscribe_trades(
        &self,
        market: impl AsRef<str>,
    ) -> Result<MessageStream<TradeUpdate>> {
        let url = format!("{}/publicTrades/{}", self.stream_url, market.as_ref());

        let connection = Arc::new(WebSocketConnection::new(url, self.api_key.clone()));
        connection.connect().await?;

        Ok(connection.stream::<TradeUpdate>())
    }

    /// Subscribe to all public trades
    pub async fn subscribe_all_trades(&self) -> Result<MessageStream<TradeUpdate>> {
        let url = format!("{}/publicTrades", self.stream_url);

        let connection = Arc::new(WebSocketConnection::new(url, self.api_key.clone()));
        connection.connect().await?;

        Ok(connection.stream::<TradeUpdate>())
    }

    /// Subscribe to mark price updates for a specific market
    ///
    /// # Example
    /// ```no_run
    /// # use extended_sdk::stream::StreamClient;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = StreamClient::new("wss://api.extended.exchange/stream");
    /// let mut stream = client.subscribe_mark_price("BTC-USD").await?;
    ///
    /// while let Some(price) = stream.next().await {
    ///     println!("Mark Price: ${}", price.mark_price);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn subscribe_mark_price(
        &self,
        market: impl AsRef<str>,
    ) -> Result<MessageStream<MarkPriceUpdate>> {
        let url = format!("{}/prices/mark/{}", self.stream_url, market.as_ref());

        let connection = Arc::new(WebSocketConnection::new(url, self.api_key.clone()));
        connection.connect().await?;

        Ok(connection.stream::<MarkPriceUpdate>())
    }

    /// Subscribe to all mark prices
    pub async fn subscribe_all_mark_prices(&self) -> Result<MessageStream<MarkPriceUpdate>> {
        let url = format!("{}/prices/mark", self.stream_url);

        let connection = Arc::new(WebSocketConnection::new(url, self.api_key.clone()));
        connection.connect().await?;

        Ok(connection.stream::<MarkPriceUpdate>())
    }

    /// Subscribe to index price updates for a specific market
    pub async fn subscribe_index_price(
        &self,
        market: impl AsRef<str>,
    ) -> Result<MessageStream<IndexPriceUpdate>> {
        let url = format!("{}/prices/index/{}", self.stream_url, market.as_ref());

        let connection = Arc::new(WebSocketConnection::new(url, self.api_key.clone()));
        connection.connect().await?;

        Ok(connection.stream::<IndexPriceUpdate>())
    }

    /// Subscribe to all index prices
    pub async fn subscribe_all_index_prices(&self) -> Result<MessageStream<IndexPriceUpdate>> {
        let url = format!("{}/prices/index", self.stream_url);

        let connection = Arc::new(WebSocketConnection::new(url, self.api_key.clone()));
        connection.connect().await?;

        Ok(connection.stream::<IndexPriceUpdate>())
    }

    /// Subscribe to funding rate updates for a specific market
    ///
    /// # Example
    /// ```no_run
    /// # use extended_sdk::stream::StreamClient;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = StreamClient::new("wss://api.extended.exchange/stream");
    /// let mut stream = client.subscribe_funding_rate("BTC-USD").await?;
    ///
    /// while let Some(funding) = stream.next().await {
    ///     println!("Funding Rate: {:.4}%", funding.funding_rate);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn subscribe_funding_rate(
        &self,
        market: impl AsRef<str>,
    ) -> Result<MessageStream<FundingRateUpdate>> {
        let url = format!("{}/funding/{}", self.stream_url, market.as_ref());

        let connection = Arc::new(WebSocketConnection::new(url, self.api_key.clone()));
        connection.connect().await?;

        Ok(connection.stream::<FundingRateUpdate>())
    }

    /// Subscribe to all funding rates
    pub async fn subscribe_all_funding_rates(&self) -> Result<MessageStream<FundingRateUpdate>> {
        let url = format!("{}/funding", self.stream_url);

        let connection = Arc::new(WebSocketConnection::new(url, self.api_key.clone()));
        connection.connect().await?;

        Ok(connection.stream::<FundingRateUpdate>())
    }

    /// Subscribe to candle/OHLCV updates
    ///
    /// # Arguments
    /// * `market` - Market name (e.g., "BTC-USD")
    /// * `candle_type` - Candle type (e.g., "mark", "index", "last")
    /// * `interval` - Time interval (e.g., "1m", "5m", "1h", "1d")
    ///
    /// # Example
    /// ```no_run
    /// # use extended_sdk::stream::StreamClient;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = StreamClient::new("wss://api.extended.exchange/stream");
    /// let mut stream = client.subscribe_candles("BTC-USD", "mark", "1h").await?;
    ///
    /// while let Some(candle) = stream.next().await {
    ///     println!("Candle: O:{} H:{} L:{} C:{}",
    ///              candle.open, candle.high, candle.low, candle.close);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn subscribe_candles(
        &self,
        market: impl AsRef<str>,
        candle_type: impl AsRef<str>,
        interval: impl AsRef<str>,
    ) -> Result<MessageStream<CandleUpdate>> {
        let url = format!(
            "{}/candles/{}/{}?interval={}",
            self.stream_url,
            market.as_ref(),
            candle_type.as_ref(),
            interval.as_ref()
        );

        let connection = Arc::new(WebSocketConnection::new(url, self.api_key.clone()));
        connection.connect().await?;

        Ok(connection.stream::<CandleUpdate>())
    }

    /// Subscribe to user order updates (requires API key)
    ///
    /// # Example
    /// ```no_run
    /// # use extended_sdk::stream::StreamClient;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = StreamClient::with_api_key(
    ///     "wss://api.extended.exchange/stream",
    ///     "your-api-key"
    /// );
    /// let mut stream = client.subscribe_user_orders().await?;
    ///
    /// while let Some(order) = stream.next().await {
    ///     println!("Order Update: {} - {}", order.id, order.status);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn subscribe_user_orders(&self) -> Result<MessageStream<UserOrderUpdate>> {
        let api_key = self.api_key.as_ref().ok_or_else(|| {
            crate::error::ExtendedError::AuthenticationError(
                "API key required for private streams".to_string(),
            )
        })?;

        let url = format!("{}/account/orders", self.stream_url);

        let connection = Arc::new(WebSocketConnection::new(url, Some(api_key.clone())));
        connection.connect().await?;

        Ok(connection.stream::<UserOrderUpdate>())
    }

    /// Subscribe to user fill updates (requires API key)
    pub async fn subscribe_user_fills(&self) -> Result<MessageStream<UserFillUpdate>> {
        let api_key = self.api_key.as_ref().ok_or_else(|| {
            crate::error::ExtendedError::AuthenticationError(
                "API key required for private streams".to_string(),
            )
        })?;

        let url = format!("{}/account/fills", self.stream_url);

        let connection = Arc::new(WebSocketConnection::new(url, Some(api_key.clone())));
        connection.connect().await?;

        Ok(connection.stream::<UserFillUpdate>())
    }

    /// Subscribe to account updates (requires API key)
    pub async fn subscribe_account_updates(&self) -> Result<MessageStream<AccountUpdate>> {
        let api_key = self.api_key.as_ref().ok_or_else(|| {
            crate::error::ExtendedError::AuthenticationError(
                "API key required for private streams".to_string(),
            )
        })?;

        let url = format!("{}/account", self.stream_url);

        let connection = Arc::new(WebSocketConnection::new(url, Some(api_key.clone())));
        connection.connect().await?;

        Ok(connection.stream::<AccountUpdate>())
    }

    /// Subscribe to position updates (requires API key)
    pub async fn subscribe_position_updates(&self) -> Result<MessageStream<PositionUpdate>> {
        let api_key = self.api_key.as_ref().ok_or_else(|| {
            crate::error::ExtendedError::AuthenticationError(
                "API key required for private streams".to_string(),
            )
        })?;

        let url = format!("{}/account/positions", self.stream_url);

        let connection = Arc::new(WebSocketConnection::new(url, Some(api_key.clone())));
        connection.connect().await?;

        Ok(connection.stream::<PositionUpdate>())
    }
}
