/// Account types and metadata
use crate::types::amounts::Balance;
use rust_decimal::prelude::{FromStr, ToPrimitive};
use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer, Serialize};

/// API response structure for account balance
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiAccountInfo {
    pub collateral_name: String,
    #[serde(deserialize_with = "string_to_decimal")]
    pub balance: Decimal,
    pub status: String,
    #[serde(deserialize_with = "string_to_decimal")]
    pub equity: Decimal,
    #[serde(deserialize_with = "string_to_decimal")]
    pub available_for_trade: Decimal,
    #[serde(deserialize_with = "string_to_decimal")]
    pub available_for_withdrawal: Decimal,
    #[serde(deserialize_with = "string_to_decimal")]
    pub unrealised_pnl: Decimal,
    #[serde(deserialize_with = "string_to_decimal")]
    pub initial_margin: Decimal,
    #[serde(deserialize_with = "string_to_decimal")]
    pub margin_ratio: Decimal,
    #[serde(deserialize_with = "string_to_decimal")]
    pub leverage: Decimal,
    pub updated_time: u64,
}

fn string_to_decimal<'de, D>(deserializer: D) -> Result<Decimal, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    Decimal::from_str(&s).map_err(serde::de::Error::custom)
}

/// Account information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountInfo {
    pub vault_id: u32,
    pub usdc_balance: Balance,
    pub available_balance: Balance,
    pub total_balance: Balance,
    pub used_margin: Balance,
    pub free_margin: Balance,
    pub leverage: f64,
}

impl From<ApiAccountInfo> for AccountInfo {
    fn from(api_info: ApiAccountInfo) -> Self {
        Self {
            vault_id: 0, // Will be set from URL or separate call
            usdc_balance: Balance::new(api_info.balance),
            available_balance: Balance::new(api_info.available_for_trade),
            total_balance: Balance::new(api_info.equity),
            used_margin: Balance::new(api_info.initial_margin),
            free_margin: Balance::new(api_info.available_for_withdrawal),
            leverage: api_info.leverage.to_f64().unwrap_or(0.0),
        }
    }
}

impl AccountInfo {
    pub fn margin_ratio(&self) -> f64 {
        if self.total_balance.value() == rust_decimal::Decimal::ZERO {
            0.0
        } else {
            (self.used_margin.value() / self.total_balance.value())
                .to_f64()
                .unwrap_or(0.0)
        }
    }

    pub fn is_liquidation_risk(&self) -> bool {
        self.margin_ratio() > 0.8
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;

    #[test]
    fn test_margin_ratio() {
        let account = AccountInfo {
            vault_id: 1,
            usdc_balance: Balance::new(Decimal::new(10000, 0)),
            available_balance: Balance::new(Decimal::new(8000, 0)),
            total_balance: Balance::new(Decimal::new(10000, 0)),
            used_margin: Balance::new(Decimal::new(5000, 0)),
            free_margin: Balance::new(Decimal::new(5000, 0)),
            leverage: 1.0,
        };

        let ratio = account.margin_ratio();
        assert!(ratio > 0.4 && ratio < 0.6);
    }
}
