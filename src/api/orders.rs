/// Order API operations
use crate::client::Transport;
use crate::error::{ExtendedError, Result};
use crate::types::OrderId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Order settlement signature for StarkNet (StarkNet signatures only have r and s)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettlementSignature {
    /// ECDSA signature r component
    pub r: String,
    /// ECDSA signature s component
    pub s: String,
}

/// StarkNet settlement data
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StarkSettlement {
    /// ECDSA signature (r, s)
    pub signature: SettlementSignature,
    /// StarkNet public key for verification
    pub stark_key: String,
    /// Vault ID / collateral position
    pub collateral_position: String,
}

/// Debugging amounts for order
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebuggingAmounts {
    /// Total collateral amount in quote asset
    pub collateral_amount: String,
    /// Fee amount
    pub fee_amount: String,
    /// Synthetic asset amount
    pub synthetic_amount: String,
}

/// TPSL trigger configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TpslTrigger {
    /// Trigger price for the TP/SL
    pub trigger_price: String,
    /// Type of trigger price (e.g., "MARK", "LAST")
    pub trigger_price_type: String,
    /// Price for order execution at trigger
    pub price: String,
    /// Type of price (e.g., "LIMIT", "MARKET")
    pub price_type: String,
    /// Settlement data for the TP/SL
    pub settlement: StarkSettlement,
    /// Debugging amounts
    pub debugging_amounts: DebuggingAmounts,
}

/// New order request payload
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewOrderRequest {
    /// External order ID
    pub id: String,
    /// Market pair (e.g., "BTC-USD")
    pub market: String,
    /// Order type (e.g., "LIMIT", "MARKET")
    #[serde(rename = "type")]
    pub order_type: String,
    /// Order side ("BUY" or "SELL")
    pub side: String,
    /// Order quantity
    pub qty: String,
    /// Order price (for limit orders)
    pub price: String,
    /// Post-only flag
    pub post_only: bool,
    /// Time in force (e.g., "GTT", "IOC", "FOK")
    pub time_in_force: String,
    /// Expiration time in epoch milliseconds
    pub expiry_epoch_millis: i64,
    /// Fee percentage
    pub fee: String,
    /// Self-trade protection level
    pub self_trade_protection_level: String,
    /// Unique nonce for this order
    pub nonce: String,
    /// StarkNet settlement signature and keys
    pub settlement: StarkSettlement,
    /// Debugging amounts
    pub debugging_amounts: DebuggingAmounts,
    /// Reduce-only flag
    pub reduce_only: bool,
    /// Order ID to cancel (for cancel-replace)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_id: Option<String>,
    /// Builder ID for order routing (e.g., 127955 for Extended Exchange)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub builder_id: Option<u32>,
    /// Builder fee (optional, added to taker fee)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub builder_fee: Option<String>,
    /// TP/SL type configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tp_sl_type: Option<String>,
    /// Take profit trigger
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take_profit: Option<TpslTrigger>,
    /// Stop loss trigger
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss: Option<TpslTrigger>,
}

/// Placed order response
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlacedOrder {
    /// Internal order ID
    pub id: u64,
    /// External order ID
    pub external_id: String,
    /// Market pair
    #[serde(default)]
    pub market: Option<String>,
    /// Order type
    #[serde(rename = "type", default)]
    pub order_type: Option<String>,
    /// Order side
    #[serde(default)]
    pub side: Option<String>,
    /// Order quantity
    #[serde(default)]
    pub qty: Option<String>,
    /// Order price
    #[serde(default)]
    pub price: Option<String>,
    /// Current order status
    #[serde(default)]
    pub status: Option<String>,
    /// Timestamp when order was created
    #[serde(default)]
    pub created_at: Option<DateTime<Utc>>,
    /// Timestamp when order was last updated
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
    /// Quantity that has been filled
    #[serde(default)]
    pub filled_qty: Option<String>,
    /// Average fill price
    #[serde(default)]
    pub avg_fill_price: Option<String>,
}

/// API response wrapper
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiResponse<T> {
    /// Response status ("OK" or "ERROR")
    pub status: String,
    /// Response data
    #[serde(default)]
    pub data: Option<T>,
    /// Error information if status is "ERROR"
    #[serde(default)]
    pub error: Option<ApiError>,
}

/// API error details
#[derive(Debug, Deserialize)]
pub struct ApiError {
    /// Error code
    pub code: u16,
    /// Error message
    pub message: String,
    /// Debug information
    #[serde(default)]
    pub debug_info: Option<String>,
}

/// Order operations
pub struct OrdersApi {
    transport: Arc<Transport>,
}

impl OrdersApi {
    /// Create new orders API instance
    pub fn new(transport: Arc<Transport>) -> Self {
        Self { transport }
    }

    /// Place a new order on the exchange
    ///
    /// # Example
    /// ```no_run
    /// use extended_sdk::api::orders::{NewOrderRequest, StarkSettlement, SettlementSignature, DebuggingAmounts};
    ///
    /// let order = NewOrderRequest {
    ///     id: "external-123".to_string(),
    ///     market: "BTC-USD".to_string(),
    ///     order_type: "LIMIT".to_string(),
    ///     side: "BUY".to_string(),
    ///     qty: "0.001".to_string(),
    ///     price: "95000".to_string(),
    ///     post_only: false,
    ///     time_in_force: "GTT".to_string(),
    ///     expiry_epoch_millis: 1704067200000,
    ///     fee: "0.05".to_string(),
    ///     self_trade_protection_level: "BASIC".to_string(),
    ///     nonce: "12345".to_string(),
    ///     settlement: StarkSettlement {
    ///         signature: SettlementSignature {
    ///             r: "0x123...".to_string(),
    ///             s: "0x456...".to_string(),
    ///         },
    ///         stark_key: "0x789...".to_string(),
    ///         collateral_position: "1000000000".to_string(),
    ///     },
    ///     debugging_amounts: DebuggingAmounts {
    ///         collateral_amount: "95000000".to_string(),
    ///         fee_amount: "47500".to_string(),
    ///         synthetic_amount: "1000000".to_string(),
    ///     },
    ///     reduce_only: false,
    ///     cancel_id: None,
    ///     tp_sl_type: None,
    ///     take_profit: None,
    ///     stop_loss: None,
    /// };
    /// ```
    pub async fn place_order(&self, request: NewOrderRequest) -> Result<PlacedOrder> {
        let url = self.transport.build_url("/user/order");
        let response = self
            .transport
            .post::<ApiResponse<PlacedOrder>>(&url, Some(&request))
            .await?;

        match response.status.as_str() {
            "OK" => response.data.ok_or_else(|| {
                ExtendedError::InvalidDataFormat(
                    "Response status OK but no data received".to_string(),
                )
            }),
            "ERROR" => {
                if let Some(error) = response.error {
                    Err(ExtendedError::ApiError {
                        code: error.code,
                        message: error.message,
                    })
                } else {
                    Err(ExtendedError::ApiError {
                        code: 500,
                        message: "Unknown API error".to_string(),
                    })
                }
            }
            _ => Err(ExtendedError::InvalidDataFormat(format!(
                "Unexpected response status: {}",
                response.status
            ))),
        }
    }

    /// Cancel order by ID
    ///
    /// # Arguments
    /// * `order_id` - The internal order ID returned from place_order
    pub async fn cancel_order(&self, order_id: OrderId) -> Result<()> {
        let url = self
            .transport
            .build_url(&format!("/user/order/{}", order_id.0));

        let response = self
            .transport
            .delete::<ApiResponse<serde_json::Value>>(&url)
            .await?;

        match response.status.as_str() {
            "OK" => Ok(()),
            "ERROR" => {
                if let Some(error) = response.error {
                    Err(ExtendedError::ApiError {
                        code: error.code,
                        message: error.message,
                    })
                } else {
                    Err(ExtendedError::OrderNotFound(order_id.0.to_string()))
                }
            }
            _ => Err(ExtendedError::InvalidDataFormat(format!(
                "Unexpected response status: {}",
                response.status
            ))),
        }
    }

    /// Cancel order by external ID
    ///
    /// # Arguments
    /// * `external_id` - The external order ID you provided when placing the order
    pub async fn cancel_order_by_external_id(&self, external_id: &str) -> Result<()> {
        let url = self
            .transport
            .build_url(&format!("/user/order?externalId={}", external_id));

        let response = self
            .transport
            .delete::<ApiResponse<serde_json::Value>>(&url)
            .await?;

        match response.status.as_str() {
            "OK" => Ok(()),
            "ERROR" => {
                if let Some(error) = response.error {
                    Err(ExtendedError::ApiError {
                        code: error.code,
                        message: error.message,
                    })
                } else {
                    Err(ExtendedError::OrderNotFound(external_id.to_string()))
                }
            }
            _ => Err(ExtendedError::InvalidDataFormat(format!(
                "Unexpected response status: {}",
                response.status
            ))),
        }
    }

    /// Place a new order (simplified wrapper for Order type)
    ///
    /// This method fetches market info, calculates proper settlement amounts,
    /// signs the order, and places it on the exchange.
    ///
    /// Environment variables required:
    /// - X10_PRIVATE_KEY or EXTENDED_PRIVATE_KEY
    /// - X10_PUBLIC_KEY or EXTENDED_PUBLIC_KEY
    /// - X10_VAULT_ID
    pub async fn place(&self, order: crate::types::orders::Order) -> Result<PlacedOrder> {
        use crate::signer::{DefaultSigner, Domain, Signer};
        use rust_decimal::prelude::ToPrimitive;

        // Load environment variables
        let vault_id = std::env::var("X10_VAULT_ID")
            .or_else(|_| std::env::var("VAULT_ID"))
            .map_err(|_| ExtendedError::MissingConfig("X10_VAULT_ID not found".to_string()))?
            .parse::<u32>()
            .map_err(|_| ExtendedError::InvalidDataFormat("Invalid VAULT_ID".to_string()))?;

        let private_key = std::env::var("X10_PRIVATE_KEY")
            .or_else(|_| std::env::var("EXTENDED_PRIVATE_KEY"))
            .map_err(|_| ExtendedError::MissingConfig("X10_PRIVATE_KEY not found".to_string()))?;

        let public_key = std::env::var("X10_PUBLIC_KEY")
            .or_else(|_| std::env::var("EXTENDED_PUBLIC_KEY"))
            .map_err(|_| ExtendedError::MissingConfig("X10_PUBLIC_KEY not found".to_string()))?;

        // Create signer
        let signer = DefaultSigner::from_private_key_hex(&private_key, &public_key)?;
        let domain = Domain::perpetuals_mainnet();

        // Fetch market info to get proper asset IDs and resolutions
        let markets_url = self.transport.build_url("/info/markets");
        let markets_response: crate::api::markets::MarketsResponse =
            self.transport.get(&markets_url).await?;

        let market_info = markets_response
            .data
            .iter()
            .find(|m| m.name == order.market.0)
            .ok_or_else(|| {
                ExtendedError::InvalidMarket(format!("Market {} not found", order.market.0))
            })?;

        // Get asset IDs and resolutions from market config
        let collateral_asset_id = &market_info.l2_config.collateral_id;
        let synthetic_asset_id = &market_info.l2_config.synthetic_id;
        let collateral_resolution = market_info.l2_config.collateral_resolution as i64;
        let synthetic_resolution = market_info.l2_config.synthetic_resolution as i64;

        // Generate order parameters
        let salt = rand::random::<u64>();
        // Expiry for the order (1 hour from now) in milliseconds
        let expiry_epoch_millis = (Utc::now().timestamp() + 3600) * 1000;
        // Expiration for hash calculation includes 14-day buffer (in seconds)
        let hash_expiration = (Utc::now().timestamp() + 3600 + (14 * 24 * 3600)) as u64;

        // Calculate amounts with proper resolution
        let qty_float = order.quantity.0.to_f64().unwrap_or(0.01);
        let price_float = order
            .price
            .map(|p| p.0.to_f64().unwrap_or(0.0))
            .unwrap_or(0.0);

        // Calculate base and quote amounts in stark units
        let synthetic_amount_stark = (qty_float * synthetic_resolution as f64).round() as i64;
        let collateral_amount_stark =
            (qty_float * price_float * collateral_resolution as f64).round() as i64;

        // Calculate fee (0.05% = 0.0005) - this is the taker fee rate
        let fee_rate = 0.0005;
        let fee_amount_stark = (collateral_amount_stark.abs() as f64 * fee_rate).round() as u64;

        // Apply negation based on order side
        let is_buy = matches!(order.side, crate::types::market::OrderSide::Buy);

        let (final_synthetic_amount, final_collateral_amount) = if is_buy {
            // When buying: receive positive synthetic, pay negative collateral
            (synthetic_amount_stark, -collateral_amount_stark)
        } else {
            // When selling: pay negative synthetic, receive positive collateral
            (-synthetic_amount_stark, collateral_amount_stark)
        };

        // Compute order hash using StarkNet parameters
        // Note: expiration for hash includes 14-day buffer for settlement window
        let order_hash = signer.get_order_hash(
            vault_id,
            synthetic_asset_id,
            final_synthetic_amount,
            collateral_asset_id,
            final_collateral_amount,
            collateral_asset_id, // Fee paid in collateral asset
            fee_amount_stark,
            hash_expiration, // Use expiration with 14-day buffer for hash
            salt,
            &domain,
        )?;

        // Sign the hash
        let (r, s, _v) = signer.sign_hash(&order_hash)?;

        // Use order hash as external ID
        let external_id = order_hash.to_string();

        // Create the request with properly calculated amounts
        let request = NewOrderRequest {
            id: external_id.clone(),
            market: order.market.0.clone(),
            order_type: match order.order_type {
                crate::types::market::OrderType::Limit => "LIMIT".to_string(),
                crate::types::market::OrderType::Market => "MARKET".to_string(),
            },
            side: match order.side {
                crate::types::market::OrderSide::Buy => "BUY".to_string(),
                crate::types::market::OrderSide::Sell => "SELL".to_string(),
            },
            qty: {
                // Format quantity without unnecessary trailing zeros
                let qty_str = format!("{:.10}", qty_float); // Start with high precision
                qty_str
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_string()
            },
            price: {
                // Format price without unnecessary trailing zeros
                let price_str = format!("{:.10}", price_float); // Start with high precision
                price_str
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_string()
            },
            post_only: matches!(order.order_type, crate::types::market::OrderType::Limit), // Only post-only for limit orders
            time_in_force: match order.order_type {
                crate::types::market::OrderType::Market => "IOC".to_string(), // Immediate or Cancel for market orders
                crate::types::market::OrderType::Limit => "GTT".to_string(),  // Good Till Time for limit orders
            },
            expiry_epoch_millis,
            fee: fee_rate.to_string(),
            self_trade_protection_level: "ACCOUNT".to_string(),
            nonce: salt.to_string(),
            settlement: StarkSettlement {
                signature: SettlementSignature {
                    r: format!("{:#x}", r),
                    s: format!("{:#x}", s),
                },
                stark_key: public_key.clone(),
                collateral_position: vault_id.to_string(),
            },
            debugging_amounts: DebuggingAmounts {
                collateral_amount: final_collateral_amount.to_string(),
                fee_amount: fee_amount_stark.to_string(),
                synthetic_amount: final_synthetic_amount.to_string(),
            },
            reduce_only: false,
            cancel_id: None,
            builder_fee: None,
            builder_id: Some(order.builder_id.inner()),
            tp_sl_type: None,
            take_profit: None,
            stop_loss: None,
        };

        self.place_order(request).await
    }

    /// Mass cancel orders
    ///
    /// # Arguments
    /// * `order_ids` - Optional list of order IDs to cancel
    /// * `markets` - Optional list of markets to cancel all orders in
    /// * `cancel_all` - If true, cancels all open orders
    pub async fn mass_cancel(
        &self,
        order_ids: Option<Vec<u64>>,
        markets: Option<Vec<String>>,
        cancel_all: bool,
    ) -> Result<()> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct MassCancelRequest {
            #[serde(skip_serializing_if = "Option::is_none")]
            order_ids: Option<Vec<u64>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            markets: Option<Vec<String>>,
            cancel_all: bool,
        }

        let url = self.transport.build_url("/user/order/massCancel");
        let request = MassCancelRequest {
            order_ids,
            markets,
            cancel_all,
        };

        let response = self
            .transport
            .post::<ApiResponse<serde_json::Value>>(&url, Some(&request))
            .await?;

        match response.status.as_str() {
            "OK" => Ok(()),
            "ERROR" => {
                if let Some(error) = response.error {
                    Err(ExtendedError::ApiError {
                        code: error.code,
                        message: error.message,
                    })
                } else {
                    Err(ExtendedError::Internal("Mass cancel failed".to_string()))
                }
            }
            _ => Err(ExtendedError::InvalidDataFormat(format!(
                "Unexpected response status: {}",
                response.status
            ))),
        }
    }
}

impl OrdersApi {
    /// Convenience: cancel all open orders
    pub async fn cancel_all_orders(&self) -> Result<()> {
        self.mass_cancel(None, None, true).await
    }

    /// Convenience: cancel all orders for a specific market
    pub async fn cancel_all_orders_for_market(&self, market: &str) -> Result<()> {
        self.mass_cancel(None, Some(vec![market.to_string()]), false).await
    }

    /// Convenience: place an order with a provided external ID
    /// Mirrors `place()` but uses `external_id` for request.id
    pub async fn place_with_external_id(
        &self,
        order: crate::types::orders::Order,
        external_id: &str,
    ) -> Result<PlacedOrder> {
        use crate::signer::{DefaultSigner, Domain, Signer};
        use rust_decimal::prelude::ToPrimitive;

        let vault_id = std::env::var("X10_VAULT_ID")
            .or_else(|_| std::env::var("VAULT_ID"))
            .map_err(|_| ExtendedError::MissingConfig("X10_VAULT_ID not found".to_string()))?
            .parse::<u32>()
            .map_err(|_| ExtendedError::InvalidDataFormat("Invalid VAULT_ID".to_string()))?;

        let private_key = std::env::var("X10_PRIVATE_KEY")
            .or_else(|_| std::env::var("EXTENDED_PRIVATE_KEY"))
            .map_err(|_| ExtendedError::MissingConfig("X10_PRIVATE_KEY not found".to_string()))?;

        let public_key = std::env::var("X10_PUBLIC_KEY")
            .or_else(|_| std::env::var("EXTENDED_PUBLIC_KEY"))
            .map_err(|_| ExtendedError::MissingConfig("X10_PUBLIC_KEY not found".to_string()))?;

        let signer = DefaultSigner::from_private_key_hex(&private_key, &public_key)?;
        let domain = Domain::perpetuals_mainnet();

        // Fetch market info
        let markets_url = self.transport.build_url("/info/markets");
        let markets_response: crate::api::markets::MarketsResponse =
            self.transport.get(&markets_url).await?;

        let market_info = markets_response
            .data
            .iter()
            .find(|m| m.name == order.market.0)
            .ok_or_else(|| {
                ExtendedError::InvalidMarket(format!("Market {} not found", order.market.0))
            })?;

        let collateral_asset_id = &market_info.l2_config.collateral_id;
        let synthetic_asset_id = &market_info.l2_config.synthetic_id;
        let collateral_resolution = market_info.l2_config.collateral_resolution as i64;
        let synthetic_resolution = market_info.l2_config.synthetic_resolution as i64;

        // Params
        let salt = rand::random::<u64>();
        let expiry_epoch_millis = (chrono::Utc::now().timestamp() + 3600) * 1000;
        let hash_expiration = (chrono::Utc::now().timestamp() + 3600 + (14 * 24 * 3600)) as u64;

        let qty_float = order.quantity.0.to_f64().unwrap_or(0.01);
        let price_float = order
            .price
            .map(|p| p.0.to_f64().unwrap_or(0.0))
            .unwrap_or(0.0);

        let synthetic_amount_stark = (qty_float * synthetic_resolution as f64).round() as i64;
        let collateral_amount_stark =
            (qty_float * price_float * collateral_resolution as f64).round() as i64;

        let fee_rate = 0.0005;
        let fee_amount_stark = (collateral_amount_stark.abs() as f64 * fee_rate).round() as u64;

        let is_buy = matches!(order.side, crate::types::market::OrderSide::Buy);
        let (final_synthetic_amount, final_collateral_amount) = if is_buy {
            (synthetic_amount_stark, -collateral_amount_stark)
        } else {
            (-synthetic_amount_stark, collateral_amount_stark)
        };

        let order_hash = signer.get_order_hash(
            vault_id,
            synthetic_asset_id,
            final_synthetic_amount,
            collateral_asset_id,
            final_collateral_amount,
            collateral_asset_id,
            fee_amount_stark,
            hash_expiration,
            salt,
            &domain,
        )?;

        let (r, s, _v) = signer.sign_hash(&order_hash)?;

        let request = NewOrderRequest {
            id: external_id.to_string(),
            market: order.market.0.clone(),
            order_type: match order.order_type {
                crate::types::market::OrderType::Limit => "LIMIT".to_string(),
                crate::types::market::OrderType::Market => "MARKET".to_string(),
            },
            side: match order.side {
                crate::types::market::OrderSide::Buy => "BUY".to_string(),
                crate::types::market::OrderSide::Sell => "SELL".to_string(),
            },
            qty: {
                let qty_str = format!("{:.10}", qty_float);
                qty_str.trim_end_matches('0').trim_end_matches('.').to_string()
            },
            price: {
                let price_str = format!("{:.10}", price_float);
                price_str.trim_end_matches('0').trim_end_matches('.').to_string()
            },
            post_only: matches!(order.order_type, crate::types::market::OrderType::Limit),
            time_in_force: match order.order_type {
                crate::types::market::OrderType::Market => "IOC".to_string(),
                crate::types::market::OrderType::Limit => "GTT".to_string(),
            },
            expiry_epoch_millis,
            fee: fee_rate.to_string(),
            self_trade_protection_level: "ACCOUNT".to_string(),
            nonce: salt.to_string(),
            settlement: StarkSettlement {
                signature: SettlementSignature {
                    r: format!("{:#x}", r),
                    s: format!("{:#x}", s),
                },
                stark_key: public_key.clone(),
                collateral_position: vault_id.to_string(),
            },
            debugging_amounts: DebuggingAmounts {
                collateral_amount: final_collateral_amount.to_string(),
                fee_amount: fee_amount_stark.to_string(),
                synthetic_amount: final_synthetic_amount.to_string(),
            },
            reduce_only: false,
            cancel_id: None,
            builder_fee: None,
            builder_id: Some(order.builder_id.inner()),
            tp_sl_type: None,
            take_profit: None,
            stop_loss: None,
        };

        self.place_order(request).await
    }

    /// Place a reduce-only order (for closing positions)
    /// This is identical to place() but sets the reduce_only flag to true
    pub async fn place_reduce_only(&self, order: crate::types::orders::Order) -> Result<PlacedOrder> {
        use crate::signer::{DefaultSigner, Domain, Signer};
        use rust_decimal::prelude::ToPrimitive;

        let vault_id = std::env::var("X10_VAULT_ID")
            .or_else(|_| std::env::var("VAULT_ID"))
            .map_err(|_| ExtendedError::MissingConfig("X10_VAULT_ID not found".to_string()))?
            .parse::<u32>()
            .map_err(|_| ExtendedError::InvalidDataFormat("Invalid VAULT_ID".to_string()))?;

        let private_key = std::env::var("X10_PRIVATE_KEY")
            .or_else(|_| std::env::var("EXTENDED_PRIVATE_KEY"))
            .map_err(|_| ExtendedError::MissingConfig("X10_PRIVATE_KEY not found".to_string()))?;

        let public_key = std::env::var("X10_PUBLIC_KEY")
            .or_else(|_| std::env::var("EXTENDED_PUBLIC_KEY"))
            .map_err(|_| ExtendedError::MissingConfig("X10_PUBLIC_KEY not found".to_string()))?;

        let signer = DefaultSigner::from_private_key_hex(&private_key, &public_key)?;
        let domain = Domain::perpetuals_mainnet();

        let markets_url = self.transport.build_url("/info/markets");
        let markets_response: crate::api::markets::MarketsResponse =
            self.transport.get(&markets_url).await?;

        let market_info = markets_response
            .data
            .iter()
            .find(|m| m.name == order.market.0)
            .ok_or_else(|| {
                ExtendedError::InvalidMarket(format!("Market {} not found", order.market.0))
            })?;

        let collateral_asset_id = &market_info.l2_config.collateral_id;
        let synthetic_asset_id = &market_info.l2_config.synthetic_id;
        let collateral_resolution = market_info.l2_config.collateral_resolution as i64;
        let synthetic_resolution = market_info.l2_config.synthetic_resolution as i64;

        let salt = rand::random::<u64>();
        let expiry_epoch_millis = (chrono::Utc::now().timestamp() + 3600) * 1000;
        let hash_expiration = (chrono::Utc::now().timestamp() + 3600 + (14 * 24 * 3600)) as u64;

        let qty_float = order.quantity.0.to_f64().unwrap_or(0.01);
        let price_float = order
            .price
            .map(|p| p.0.to_f64().unwrap_or(0.0))
            .unwrap_or(0.0);

        let synthetic_amount_stark = (qty_float * synthetic_resolution as f64).round() as i64;
        let collateral_amount_stark =
            (qty_float * price_float * collateral_resolution as f64).round() as i64;

        let fee_rate = 0.0005;
        let fee_amount_stark = (collateral_amount_stark.abs() as f64 * fee_rate).round() as u64;

        let is_buy = matches!(order.side, crate::types::market::OrderSide::Buy);
        let (final_synthetic_amount, final_collateral_amount) = if is_buy {
            (synthetic_amount_stark, -collateral_amount_stark)
        } else {
            (-synthetic_amount_stark, collateral_amount_stark)
        };

        let order_hash = signer.get_order_hash(
            vault_id,
            synthetic_asset_id,
            final_synthetic_amount,
            collateral_asset_id,
            final_collateral_amount,
            collateral_asset_id,
            fee_amount_stark,
            hash_expiration,
            salt,
            &domain,
        )?;

        let (r, s, _v) = signer.sign_hash(&order_hash)?;

        let request = NewOrderRequest {
            id: order_hash.to_string(),
            market: order.market.0.clone(),
            order_type: match order.order_type {
                crate::types::market::OrderType::Limit => "LIMIT".to_string(),
                crate::types::market::OrderType::Market => "MARKET".to_string(),
            },
            side: match order.side {
                crate::types::market::OrderSide::Buy => "BUY".to_string(),
                crate::types::market::OrderSide::Sell => "SELL".to_string(),
            },
            qty: {
                let qty_str = format!("{:.10}", qty_float);
                qty_str.trim_end_matches('0').trim_end_matches('.').to_string()
            },
            price: {
                let price_str = format!("{:.10}", price_float);
                price_str.trim_end_matches('0').trim_end_matches('.').to_string()
            },
            post_only: matches!(order.order_type, crate::types::market::OrderType::Limit),
            time_in_force: match order.order_type {
                crate::types::market::OrderType::Market => "IOC".to_string(),
                crate::types::market::OrderType::Limit => "GTT".to_string(),
            },
            expiry_epoch_millis,
            fee: fee_rate.to_string(),
            self_trade_protection_level: "ACCOUNT".to_string(),
            nonce: salt.to_string(),
            settlement: StarkSettlement {
                signature: SettlementSignature {
                    r: format!("{:#x}", r),
                    s: format!("{:#x}", s),
                },
                stark_key: public_key.clone(),
                collateral_position: vault_id.to_string(),
            },
            debugging_amounts: DebuggingAmounts {
                collateral_amount: final_collateral_amount.to_string(),
                fee_amount: fee_amount_stark.to_string(),
                synthetic_amount: final_synthetic_amount.to_string(),
            },
            reduce_only: true, // KEY DIFFERENCE: set reduce_only flag
            cancel_id: None,
            builder_fee: None,
            builder_id: Some(order.builder_id.inner()),
            tp_sl_type: None,
            take_profit: None,
            stop_loss: None,
        };

        self.place_order(request).await
    }
}
