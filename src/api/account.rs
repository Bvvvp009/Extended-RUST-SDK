/// Account API operations
use crate::client::Transport;
use crate::error::{ExtendedError, Result};
use crate::types::{account::ApiAccountInfo, AccountInfo};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Serialize, Deserialize)]
struct ApiResponse<T> {
    status: String,
    data: Option<T>,
    error: Option<ApiError>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ApiError {
    code: u16,
    message: String,
}

/// Account operations
pub struct AccountApi {
    transport: Arc<Transport>,
}

impl AccountApi {
    pub fn new(transport: Arc<Transport>) -> Self {
        Self { transport }
    }

    pub async fn get_balance(&self) -> Result<AccountInfo> {
        let url = self.transport.build_url("/user/balance");

        let response = self
            .transport
            .get::<ApiResponse<ApiAccountInfo>>(&url)
            .await?;

        match response.status.as_str() {
            "OK" => {
                let api_info = response.data.ok_or_else(|| {
                    ExtendedError::InvalidDataFormat(
                        "Response status OK but no data received".to_string(),
                    )
                })?;
                Ok(AccountInfo::from(api_info))
            }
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
}

impl Default for AccountApi {
    fn default() -> Self {
        let config = crate::client::Config {
            api_key: String::new(),
            network: crate::types::Network::Testnet,
            timeout: std::time::Duration::from_secs(30),
            max_retries: 3,
            enable_logging: false,
        };
        let transport = crate::client::Transport::new(config).unwrap();
        Self::new(Arc::new(transport))
    }
}
