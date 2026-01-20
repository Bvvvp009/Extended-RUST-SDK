/// Prelude module for convenient imports
///
/// Use `use extended_sdk::prelude::*;` to import all commonly used types
pub use crate::error::{ExtendedError, Result};
pub use crate::stream::{
    AccountUpdate, CandleUpdate, FundingRateUpdate, IndexPriceUpdate, MarkPriceUpdate,
    MessageStream, OrderbookUpdate, PositionUpdate, StreamClient, TradeUpdate, UserFillUpdate,
    UserOrderUpdate, WebSocketConnection,
};
pub use crate::types::{
    account::*, amounts::*, ids::*, market::*, network::*, orders::*, positions::*,
};
pub use crate::ExtendedClient;
