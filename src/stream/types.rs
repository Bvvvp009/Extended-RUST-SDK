/// WebSocket stream types and data structures
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Orderbook update from stream
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderbookUpdate {
    /// Market name
    pub market: String,
    /// Timestamp of the update
    pub timestamp: DateTime<Utc>,
    /// Bid levels (price, size)
    pub bids: Vec<OrderbookLevel>,
    /// Ask levels (price, size)
    pub asks: Vec<OrderbookLevel>,
    /// Sequence number for ordering
    pub sequence: u64,
}

/// Single orderbook level
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderbookLevel {
    /// Price level
    pub price: Decimal,
    /// Total size at this level
    pub size: Decimal,
}

impl OrderbookUpdate {
    /// Get best bid price
    pub fn best_bid(&self) -> Option<Decimal> {
        self.bids.first().map(|level| level.price)
    }

    /// Get best ask price
    pub fn best_ask(&self) -> Option<Decimal> {
        self.asks.first().map(|level| level.price)
    }

    /// Calculate mid price
    pub fn mid_price(&self) -> Option<Decimal> {
        match (self.best_bid(), self.best_ask()) {
            (Some(bid), Some(ask)) => Some((bid + ask) / Decimal::new(2, 0)),
            _ => None,
        }
    }

    /// Calculate spread
    pub fn spread(&self) -> Option<Decimal> {
        match (self.best_bid(), self.best_ask()) {
            (Some(bid), Some(ask)) => Some(ask - bid),
            _ => None,
        }
    }
}

/// Public trade update
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeUpdate {
    /// Trade ID
    pub id: String,
    /// Market name
    pub market: String,
    /// Trade price
    pub price: Decimal,
    /// Trade size
    pub size: Decimal,
    /// Trade side ("BUY" or "SELL")
    pub side: String,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
}

/// Mark price update
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkPriceUpdate {
    /// Market name
    pub market: String,
    /// Mark price
    pub mark_price: Decimal,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
}

/// Index price update
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexPriceUpdate {
    /// Market name
    pub market: String,
    /// Index price
    pub index_price: Decimal,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
}

/// Funding rate update
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FundingRateUpdate {
    /// Market name
    pub market: String,
    /// Current funding rate
    pub funding_rate: Decimal,
    /// Predicted funding rate
    pub predicted_funding_rate: Option<Decimal>,
    /// Next funding time
    pub next_funding_time: DateTime<Utc>,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
}

/// Candle/OHLCV update
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandleUpdate {
    /// Market name
    pub market: String,
    /// Candle interval (e.g., "1m", "5m", "1h")
    pub interval: String,
    /// Candle open price
    pub open: Decimal,
    /// Candle high price
    pub high: Decimal,
    /// Candle low price
    pub low: Decimal,
    /// Candle close price
    pub close: Decimal,
    /// Volume
    pub volume: Decimal,
    /// Quote volume
    pub quote_volume: Decimal,
    /// Number of trades
    pub trades: u64,
    /// Candle start time
    pub start_time: DateTime<Utc>,
    /// Candle end time
    pub end_time: DateTime<Utc>,
    /// Is candle closed/finalized
    pub closed: bool,
}

/// User order update (private stream)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserOrderUpdate {
    /// Order ID
    pub id: String,
    /// External order ID
    pub external_id: Option<String>,
    /// Market name
    pub market: String,
    /// Order type
    pub order_type: String,
    /// Order side
    pub side: String,
    /// Order price
    pub price: Option<Decimal>,
    /// Order quantity
    pub quantity: Decimal,
    /// Filled quantity
    pub filled_quantity: Decimal,
    /// Order status
    pub status: String,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
}

/// User fill update (private stream)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserFillUpdate {
    /// Fill ID
    pub id: String,
    /// Order ID
    pub order_id: String,
    /// Market name
    pub market: String,
    /// Fill price
    pub price: Decimal,
    /// Fill size
    pub size: Decimal,
    /// Side
    pub side: String,
    /// Fee
    pub fee: Decimal,
    /// Fee asset
    pub fee_asset: String,
    /// Liquidity type ("maker" or "taker")
    pub liquidity: String,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
}

/// Account update (private stream)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountUpdate {
    /// Account balance
    pub balance: Decimal,
    /// Available balance
    pub available_balance: Decimal,
    /// Margin used
    pub margin_used: Decimal,
    /// Unrealized P&L
    pub unrealized_pnl: Decimal,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
}

/// Position update (private stream)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionUpdate {
    /// Market name
    pub market: String,
    /// Position size (positive = long, negative = short)
    pub size: Decimal,
    /// Entry price
    pub entry_price: Decimal,
    /// Mark price
    pub mark_price: Decimal,
    /// Liquidation price
    pub liquidation_price: Option<Decimal>,
    /// Unrealized P&L
    pub unrealized_pnl: Decimal,
    /// Leverage
    pub leverage: Decimal,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
}

/// Generic stream response wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamResponse<T> {
    /// Response data
    pub data: T,
    /// Channel/topic
    pub channel: Option<String>,
    /// Sequence number
    pub sequence: Option<u64>,
}

/// Stream subscription message
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscribeMessage {
    /// Action type
    pub action: String,
    /// Channels to subscribe to
    pub channels: Vec<String>,
}

/// Stream unsubscription message
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnsubscribeMessage {
    /// Action type
    pub action: String,
    /// Channels to unsubscribe from
    pub channels: Vec<String>,
}

/// Stream error message
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamError {
    /// Error code
    pub code: String,
    /// Error message
    pub message: String,
}
