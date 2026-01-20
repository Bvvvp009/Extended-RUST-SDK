// Markets API - Fetch market configuration and asset IDs

use crate::client::transport::Transport;
use crate::error::ExtendedError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// L2 configuration for a market
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct L2Config {
    #[serde(rename = "type")]
    pub config_type: String,
    /// Collateral asset ID (typically USDC)
    #[serde(rename = "collateralId")]
    pub collateral_id: String,
    #[serde(rename = "collateralResolution")]
    pub collateral_resolution: i32,
    /// Synthetic asset ID (e.g., BTC, ETH)
    #[serde(rename = "syntheticId")]
    pub synthetic_id: String,
    #[serde(rename = "syntheticResolution")]
    pub synthetic_resolution: i32,
}

/// Market statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketStats {
    pub open_interest_amount: Option<f64>,
    pub max_open_interest_amount: Option<f64>,
    pub mark_price: Option<String>,
    pub index_price: Option<String>,
    pub predicted_funding: Option<String>,
    pub next_funding_time: Option<String>,
}

/// Trading configuration for a market
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingConfig {
    pub min_order_size: Option<f64>,
    pub min_leverage: Option<f64>,
    pub max_leverage: Option<f64>,
    pub price_precision: Option<i32>,
    pub quantity_precision: Option<i32>,
    pub cross_leverage_enabled: Option<bool>,
}

/// Complete market information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketInfo {
    pub name: String,
    #[serde(rename = "l2Config")]
    pub l2_config: L2Config,
    #[serde(rename = "marketStats")]
    pub market_stats: MarketStats,
    #[serde(rename = "tradingConfig")]
    pub trading_config: TradingConfig,
}

/// Markets API responses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketsResponse {
    pub data: Vec<MarketInfo>,
}

/// Markets API client
pub struct MarketsApi {
    transport: Transport,
}

impl MarketsApi {
    pub fn new(transport: Transport) -> Self {
        MarketsApi { transport }
    }

    /// Fetch all available markets
    pub async fn get_markets(&self) -> Result<Vec<MarketInfo>, ExtendedError> {
        let url = self.transport.build_url("/info/markets");
        let response: MarketsResponse = self.transport.get(&url).await?;
        Ok(response.data)
    }

    /// Fetch market info for a specific market name
    pub async fn get_market(&self, market_name: &str) -> Result<MarketInfo, ExtendedError> {
        let markets = self.get_markets().await?;
        markets
            .into_iter()
            .find(|m| m.name == market_name)
            .ok_or(ExtendedError::ApiError {
                code: 404,
                message: format!("Market {} not found", market_name),
            })
    }

    /// Fetch markets as a dictionary (market_name -> MarketInfo)
    pub async fn get_markets_dict(&self) -> Result<HashMap<String, MarketInfo>, ExtendedError> {
        let markets = self.get_markets().await?;
        Ok(markets.into_iter().map(|m| (m.name.clone(), m)).collect())
    }

    /// Get collateral ID for a market (typically USDC)
    pub async fn get_collateral_id(&self, market_name: &str) -> Result<String, ExtendedError> {
        let market = self.get_market(market_name).await?;
        Ok(market.l2_config.collateral_id)
    }

    /// Get synthetic asset ID for a market
    pub async fn get_synthetic_id(&self, market_name: &str) -> Result<String, ExtendedError> {
        let market = self.get_market(market_name).await?;
        Ok(market.l2_config.synthetic_id)
    }

    /// Get both asset IDs needed for order signing
    pub async fn get_asset_ids(
        &self,
        market_name: &str,
    ) -> Result<(String, String), ExtendedError> {
        let market = self.get_market(market_name).await?;
        Ok((
            market.l2_config.synthetic_id,
            market.l2_config.collateral_id,
        ))
    }

    /// Get market statistics (prices, funding, etc.)
    pub async fn get_market_stats(&self, market_name: &str) -> Result<MarketStats, ExtendedError> {
        let market = self.get_market(market_name).await?;
        Ok(market.market_stats)
    }

    /// Get trading configuration (min size, precision, leverage)
    pub async fn get_trading_config(
        &self,
        market_name: &str,
    ) -> Result<TradingConfig, ExtendedError> {
        let market = self.get_market(market_name).await?;
        Ok(market.trading_config)
    }
}
