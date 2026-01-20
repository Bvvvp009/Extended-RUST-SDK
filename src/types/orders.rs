/// Order types and builders
///
/// Provides fluent API for creating orders with sensible defaults
use crate::types::{
    amounts::*,
    ids::{BuilderId, OrderId},
    Market, OrderSide, OrderType,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Placed order with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlacedOrder {
    pub id: OrderId,
    pub market: Market,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub price: Option<Price>,
    pub quantity: Quantity,
    pub filled: Quantity,
    pub created_at: DateTime<Utc>,
    pub status: String,
}

/// Order builder for fluent API
#[derive(Debug, Clone)]
pub struct OrderBuilder {
    market: Market,
    side: OrderSide,
    quantity: Option<Quantity>,
    price: Option<Price>,
    order_type: OrderType,
    stop_loss: Option<Price>,
    take_profit: Option<Price>,
    builder_id: BuilderId,
}

impl OrderBuilder {
    /// Buy order builder
    pub fn buy(market: impl Into<Market>) -> Self {
        Self {
            market: market.into(),
            side: OrderSide::Buy,
            quantity: None,
            price: None,
            order_type: OrderType::Limit,
            stop_loss: None,
            take_profit: None,
            builder_id: BuilderId::default(),
        }
    }

    /// Sell order builder
    pub fn sell(market: impl Into<Market>) -> Self {
        Self {
            market: market.into(),
            side: OrderSide::Sell,
            quantity: None,
            price: None,
            order_type: OrderType::Limit,
            stop_loss: None,
            take_profit: None,
            builder_id: BuilderId::default(),
        }
    }

    pub fn quantity(mut self, q: Quantity) -> Self {
        self.quantity = Some(q);
        self
    }

    pub fn at_price(mut self, price: Price) -> Self {
        self.price = Some(price);
        self.order_type = OrderType::Limit;
        self
    }

    /// Create a market order with a limit price (max price for buy, min price for sell)
    /// Market orders on Extended Exchange still require a price to prevent excessive slippage
    pub fn at_market(mut self, limit_price: Price) -> Self {
        self.price = Some(limit_price);
        self.order_type = OrderType::Market;
        self
    }

    pub fn with_stop_loss(mut self, price: Price) -> Self {
        self.stop_loss = Some(price);
        self
    }

    pub fn with_take_profit(mut self, price: Price) -> Self {
        self.take_profit = Some(price);
        self
    }

    /// Set custom builder ID (numeric format)
    pub fn with_builder(mut self, id: u32) -> Self {
        self.builder_id = BuilderId::new(id);
        self
    }

    /// Use custom BuilderId
    pub fn with_builder_id(mut self, builder_id: BuilderId) -> Self {
        self.builder_id = builder_id;
        self
    }

    pub fn build(self) -> Result<Order, String> {
        let quantity = self.quantity.ok_or("Quantity is required")?;

        if self.order_type == OrderType::Limit && self.price.is_none() {
            return Err("Price is required for limit orders".to_string());
        }

        Ok(Order {
            market: self.market,
            side: self.side,
            quantity,
            price: self.price,
            order_type: self.order_type,
            stop_loss: self.stop_loss,
            take_profit: self.take_profit,
            builder_id: self.builder_id,
        })
    }
}

/// Order for placement
#[derive(Debug, Clone)]
pub struct Order {
    pub market: Market,
    pub side: OrderSide,
    pub quantity: Quantity,
    pub price: Option<Price>,
    pub order_type: OrderType,
    pub stop_loss: Option<Price>,
    pub take_profit: Option<Price>,
    pub builder_id: BuilderId,
}

impl Order {
    /// Fluent buy order builder
    pub fn buy(market: impl Into<Market>) -> OrderBuilder {
        OrderBuilder::buy(market)
    }

    /// Fluent sell order builder
    pub fn sell(market: impl Into<Market>) -> OrderBuilder {
        OrderBuilder::sell(market)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;

    #[test]
    fn test_order_builder_limit_buy() {
        let order = Order::buy("BTC-USD")
            .quantity(Quantity::new(Decimal::new(1, 0)))
            .at_price(Price::new(Decimal::new(50000, 0)))
            .build()
            .unwrap();

        assert_eq!(order.side, OrderSide::Buy);
        assert_eq!(order.order_type, OrderType::Limit);
        assert!(order.price.is_some());
    }

    #[test]
    fn test_order_builder_market_sell() {
        let order = Order::sell("ETH-USD")
            .quantity(Quantity::new(Decimal::new(10, 0)))
            .at_market(Price::new(Decimal::new(1500, 0)))
            .with_stop_loss(Price::new(Decimal::new(1500, 0)))
            .build()
            .unwrap();

        assert_eq!(order.side, OrderSide::Sell);
        assert_eq!(order.order_type, OrderType::Market);
        assert!(order.stop_loss.is_some());
    }

    #[test]
    fn test_order_builder_validation() {
        let result = Order::buy("BTC-USD")
            .quantity(Quantity::new(Decimal::new(1, 0)))
            .at_price(Price::new(Decimal::new(50000, 0)))
            .build();

        assert!(result.is_ok());

        let result = Order::buy("BTC-USD")
            .quantity(Quantity::new(Decimal::new(1, 0)))
            .build();

        assert!(result.is_err()); // Missing price for limit order
    }
}
