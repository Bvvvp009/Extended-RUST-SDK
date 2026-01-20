/// Position types and related structures
use crate::types::{amounts::*, ids::*};
use serde::{Deserialize, Serialize};

/// Trading position (long or short)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub id: PositionId,
    pub market: String,
    pub size: Quantity,
    pub entry_price: Price,
    pub current_price: Price,
    pub unrealized_pnl: Decimal,
    pub leverage: Decimal,
}

impl Position {
    pub fn is_profitable(&self) -> bool {
        self.unrealized_pnl > rust_decimal::Decimal::ZERO
    }

    pub fn pnl_percentage(&self) -> Decimal {
        if self.entry_price.value() == rust_decimal::Decimal::ZERO {
            rust_decimal::Decimal::ZERO
        } else {
            (self.unrealized_pnl / (self.entry_price.value() * self.size.value()))
                * Decimal::new(100, 0)
        }
    }
}

use rust_decimal::Decimal;

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;

    #[test]
    fn test_position_profitability() {
        let position = Position {
            id: PositionId::new(1),
            market: "BTC-USD".to_string(),
            size: Quantity::new(Decimal::new(1, 0)),
            entry_price: Price::new(Decimal::new(50000, 0)),
            current_price: Price::new(Decimal::new(51000, 0)),
            unrealized_pnl: Decimal::new(1000, 0),
            leverage: Decimal::new(1, 0),
        };

        assert!(position.is_profitable());
    }
}
