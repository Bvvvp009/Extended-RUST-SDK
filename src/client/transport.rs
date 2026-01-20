/// HTTP transport layer with connection pooling and resilience
use crate::client::Config;
use crate::error::{ExtendedError, Result};
use reqwest::{Client, StatusCode};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::sync::Arc;
use std::time::Duration;

/// Resilient HTTP transport wrapper
pub struct Transport {
    client: Arc<Client>,
    config: Config,
}

impl Transport {
    /// Create a new transport with connection pooling
    pub fn new(config: Config) -> Result<Self> {
        let client = Client::builder()
            .timeout(config.timeout)
            .http2_keep_alive_interval(Some(Duration::from_secs(30)))
            .http2_keep_alive_timeout(Duration::from_secs(60))
            .pool_max_idle_per_host(10)
            .build()
            .map_err(|e| crate::error::ExtendedError::HttpError(e))?;

        Ok(Self {
            client: Arc::new(client),
            config,
        })
    }

    pub fn client(&self) -> Arc<Client> {
        Arc::clone(&self.client)
    }

    /// Build full URL with base API URL
    pub fn build_url(&self, path: &str) -> String {
        let base_url = self.config.network.api_url();
        format!("{}{}", base_url, path)
    }

    /// Send GET request
    pub async fn get<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let response = self
            .client
            .get(url)
            .header("X-Api-Key", &self.config.api_key)
            .header("Accept", "application/json")
            .header("User-Agent", "extended-rust-sdk/0.1.0")
            .send()
            .await
            .map_err(|e| ExtendedError::HttpError(e))?;

        self.handle_response(response).await
    }

    /// Send POST request
    pub async fn post<T: DeserializeOwned>(
        &self,
        url: &str,
        body: Option<&impl Serialize>,
    ) -> Result<T> {
        let mut request = self
            .client
            .post(url)
            .header("X-Api-Key", &self.config.api_key)
            .header("Accept", "application/json")
            .header("Content-Type", "application/json")
            .header("User-Agent", "extended-rust-sdk/0.1.0");

        if let Some(body) = body {
            request = request.json(body);
        }

        let response = request
            .send()
            .await
            .map_err(|e| ExtendedError::HttpError(e))?;

        self.handle_response(response).await
    }

    /// Send PATCH request
    pub async fn patch<T: DeserializeOwned>(
        &self,
        url: &str,
        body: Option<&impl Serialize>,
    ) -> Result<T> {
        let mut request = self
            .client
            .patch(url)
            .header("X-Api-Key", &self.config.api_key)
            .header("Accept", "application/json")
            .header("Content-Type", "application/json")
            .header("User-Agent", "extended-rust-sdk/0.1.0");

        if let Some(body) = body {
            request = request.json(body);
        }

        let response = request
            .send()
            .await
            .map_err(|e| ExtendedError::HttpError(e))?;

        self.handle_response(response).await
    }

    /// Send DELETE request
    pub async fn delete<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let response = self
            .client
            .delete(url)
            .header("X-Api-Key", &self.config.api_key)
            .header("Accept", "application/json")
            .header("User-Agent", "extended-rust-sdk/0.1.0")
            .send()
            .await
            .map_err(|e| ExtendedError::HttpError(e))?;

        self.handle_response(response).await
    }

    /// Handle response and parse JSON
    async fn handle_response<T: DeserializeOwned>(&self, response: reqwest::Response) -> Result<T> {
        let status = response.status();
        let url = response.url().to_string();

        // Handle rate limiting
        if status == StatusCode::TOO_MANY_REQUESTS {
            let retry_after = response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(60);
            return Err(ExtendedError::RateLimited(retry_after));
        }

        // Get response body text
        let body = response
            .text()
            .await
            .map_err(|e| ExtendedError::HttpError(e))?;

        // Handle HTTP errors
        if !status.is_success() {
            return match status {
                StatusCode::UNAUTHORIZED => Err(ExtendedError::InvalidApiKey(
                    "Invalid or missing API key".to_string(),
                )),
                StatusCode::NOT_FOUND => Err(ExtendedError::ApiError {
                    code: 404,
                    message: format!("Resource not found: {}", url),
                }),
                StatusCode::SERVICE_UNAVAILABLE => Err(ExtendedError::ServiceUnavailable(
                    "API service temporarily unavailable".to_string(),
                )),
                StatusCode::BAD_REQUEST => Err(ExtendedError::ApiError {
                    code: 400,
                    message: format!("Bad request - Response: {}", body),
                }),
                _ => Err(ExtendedError::ApiError {
                    code: status.as_u16(),
                    message: format!("HTTP {} - {}", status.as_u16(), body),
                }),
            };
        }

        // Parse JSON response
        serde_json::from_str(&body).map_err(|e| {
            ExtendedError::InvalidDataFormat(format!(
                "Failed to parse response from {}: {} - Body: {}",
                url, e, body
            ))
        })
    }
}

impl Clone for Transport {
    fn clone(&self) -> Self {
        Self {
            client: Arc::clone(&self.client),
            config: self.config.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Network;

    #[test]
    fn test_transport_creation() {
        let config = Config {
            api_key: "test".to_string(),
            network: Network::Testnet,
            timeout: Duration::from_secs(30),
            max_retries: 3,
            enable_logging: false,
        };
        let transport = Transport::new(config);
        assert!(transport.is_ok());
    }
}
