/// Numeric types for precision and type safety
///
/// Price and Quantity are wrapped Decimals to prevent mixing them up at compile time
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, Mul, Sub};

/// Price in the quote currency (e.g., USD)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Price(pub Decimal);

impl Price {
    pub fn new(value: Decimal) -> Self {
        Self(value)
    }

    pub fn from_f64(value: f64) -> Self {
        Self(Decimal::from_f64_retain(value).unwrap_or_default())
    }

    pub fn value(&self) -> Decimal {
        self.0
    }
}

impl fmt::Display for Price {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Add for Price {
    type Output = Price;
    fn add(self, rhs: Price) -> Price {
        Price(self.0 + rhs.0)
    }
}

impl Sub for Price {
    type Output = Price;
    fn sub(self, rhs: Price) -> Price {
        Price(self.0 - rhs.0)
    }
}

impl Mul<Decimal> for Price {
    type Output = Price;
    fn mul(self, rhs: Decimal) -> Price {
        Price(self.0 * rhs)
    }
}

/// Quantity of the base asset
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Quantity(pub Decimal);

impl Quantity {
    pub fn new(value: Decimal) -> Self {
        Self(value)
    }

    pub fn from_f64(value: f64) -> Self {
        Self(Decimal::from_f64_retain(value).unwrap_or_default())
    }

    pub fn value(&self) -> Decimal {
        self.0
    }

    pub fn is_positive(&self) -> bool {
        self.0 > Decimal::ZERO
    }

    pub fn is_negative(&self) -> bool {
        self.0 < Decimal::ZERO
    }
}

impl fmt::Display for Quantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Add for Quantity {
    type Output = Quantity;
    fn add(self, rhs: Quantity) -> Quantity {
        Quantity(self.0 + rhs.0)
    }
}

impl Sub for Quantity {
    type Output = Quantity;
    fn sub(self, rhs: Quantity) -> Quantity {
        Quantity(self.0 - rhs.0)
    }
}

impl Mul<Decimal> for Quantity {
    type Output = Quantity;
    fn mul(self, rhs: Decimal) -> Quantity {
        Quantity(self.0 * rhs)
    }
}

/// Total notional value (Price × Quantity)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Notional(pub Decimal);

impl Notional {
    pub fn new(price: Price, quantity: Quantity) -> Self {
        Self(price.0 * quantity.0)
    }

    pub fn value(&self) -> Decimal {
        self.0
    }
}

impl fmt::Display for Notional {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Balance/collateral amount
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Balance(pub Decimal);

impl Balance {
    pub fn new(value: Decimal) -> Self {
        Self(value)
    }

    pub fn value(&self) -> Decimal {
        self.0
    }

    pub fn is_positive(&self) -> bool {
        self.0 > Decimal::ZERO
    }
}

impl fmt::Display for Balance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_price_operations() {
        let p1 = Price::new(Decimal::new(100, 0));
        let p2 = Price::new(Decimal::new(50, 0));

        let sum = p1 + p2;
        assert_eq!(sum.value(), Decimal::new(150, 0));

        let diff = p1 - p2;
        assert_eq!(diff.value(), Decimal::new(50, 0));
    }

    #[test]
    fn test_quantity_operations() {
        let q1 = Quantity::new(Decimal::new(100, 0));
        let q2 = Quantity::new(Decimal::new(50, 0));

        let sum = q1 + q2;
        assert_eq!(sum.value(), Decimal::new(150, 0));

        assert!(q1.is_positive());
        assert!(!q1.is_negative());
    }

    #[test]
    fn test_notional_calculation() {
        let price = Price::new(Decimal::new(1000, 0));
        let quantity = Quantity::new(Decimal::new(5, 0));
        let notional = Notional::new(price, quantity);

        assert_eq!(notional.value(), Decimal::new(5000, 0));
    }
}
