use std::{
    fmt,
    sync::Arc,
    time::{Duration, Instant},
};

use reqwest::{
    StatusCode,
    header::{ACCEPT, RETRY_AFTER},
};
use serde::{Deserialize, de::DeserializeOwned};
use tokio::sync::Mutex;

use crate::{Error, error::error_message};

const API_URL: &str = "https://api.igdb.com/v4";
const TOKEN_URL: &str = "https://id.twitch.tv/oauth2/token";
const TIMEOUT: Duration = Duration::from_secs(30);
const EXPIRY_MARGIN: Duration = Duration::from_secs(60);

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    api_url: String,
    token_url: String,
    client_id: String,
    client_secret: String,
    timeout: Duration,
    token: Arc<Mutex<Option<Token>>>,
}

#[derive(Clone)]
struct Token {
    value: String,
    expires_at: Instant,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: u64,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("api_url", &self.api_url)
            .field("token_url", &self.token_url)
            .field("client_id", &self.client_id)
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

impl Client {
    pub fn new(client_id: impl Into<String>, client_secret: impl Into<String>) -> Self {
        Self::with_base_urls(client_id, client_secret, API_URL, TOKEN_URL)
    }

    pub fn with_base_urls(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        api_url: impl Into<String>,
        token_url: impl Into<String>,
    ) -> Self {
        Self {
            http: reqwest::Client::new(),
            api_url: api_url.into(),
            token_url: token_url.into(),
            client_id: client_id.into(),
            client_secret: client_secret.into(),
            timeout: TIMEOUT,
            token: Arc::new(Mutex::new(None)),
        }
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Sends the requests with this client instead of a default one, for its proxy or its connection
    /// settings for example. [`Client::timeout`] still applies to each request.
    pub fn http_client(mut self, http: reqwest::Client) -> Self {
        self.http = http;
        self
    }

    pub(crate) async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        body: String,
    ) -> Result<T, Error> {
        let token = self.access_token(None).await?;
        let mut response = self.send(path, &body, &token).await?;
        if response.status() == StatusCode::UNAUTHORIZED {
            let token = self.access_token(Some(&token)).await?;
            response = self.send(path, &body, &token).await?;
        }
        let status = response.status();

        if status == StatusCode::TOO_MANY_REQUESTS {
            let retry_after = response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse().ok())
                .map(Duration::from_secs);
            return Err(Error::RateLimited { retry_after });
        }

        let body = response.bytes().await?;

        if !status.is_success() {
            return Err(Error::Api {
                status: status.as_u16(),
                message: error_message(&body),
            });
        }

        serde_json::from_slice(&body).map_err(Error::Decode)
    }

    async fn send(&self, path: &str, body: &str, token: &str) -> Result<reqwest::Response, Error> {
        Ok(self
            .http
            .post(format!("{}/{path}", self.api_url))
            .timeout(self.timeout)
            .header("Client-ID", &self.client_id)
            .header(ACCEPT, "application/json")
            .bearer_auth(token)
            .body(body.to_string())
            .send()
            .await?)
    }

    async fn access_token(&self, rejected: Option<&str>) -> Result<String, Error> {
        let mut token = self.token.lock().await;
        if let Some(current) = token.as_ref()
            && current.expires_at > Instant::now()
            && rejected != Some(current.value.as_str())
        {
            return Ok(current.value.clone());
        }
        let fresh = self.request_token().await?;
        let value = fresh.value.clone();
        *token = Some(fresh);
        Ok(value)
    }

    async fn request_token(&self) -> Result<Token, Error> {
        let response = self
            .http
            .post(&self.token_url)
            .timeout(self.timeout)
            .form(&[
                ("client_id", self.client_id.as_str()),
                ("client_secret", self.client_secret.as_str()),
                ("grant_type", "client_credentials"),
            ])
            .send()
            .await?;
        let status = response.status();
        let body = response.bytes().await?;

        if !status.is_success() {
            return Err(Error::Auth {
                status: status.as_u16(),
                message: error_message(&body),
            });
        }

        let token: TokenResponse = serde_json::from_slice(&body).map_err(Error::Decode)?;
        let lifetime = Duration::from_secs(token.expires_in).saturating_sub(EXPIRY_MARGIN);
        Ok(Token {
            value: token.access_token,
            expires_at: Instant::now() + lifetime,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_targets_igdb_and_twitch() {
        let client = Client::new("id", "secret");

        assert_eq!(client.api_url, API_URL);
        assert_eq!(client.token_url, TOKEN_URL);
        assert_eq!(client.timeout, TIMEOUT);
    }

    #[test]
    fn debug_hides_the_secret() {
        let client = Client::new("id", "very-secret");

        let debug = format!("{client:?}");

        assert!(debug.contains("\"id\""));
        assert!(!debug.contains("very-secret"));
    }
}
