use super::Query;
use crate::{Config, RateLimitInfo, RetryMode};
use lago_types::v2::{
    error::{Error, HttpError, Result},
    models::ApiError,
};
use reqwest::{Client as HttpClient, Method, header::HeaderMap};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{panic::AssertUnwindSafe, time::Duration};

/// Client for native API v2 endpoints. Uses the existing client configuration.
#[derive(Clone)]
pub struct Client {
    config: Config,
    http: HttpClient,
}

impl Client {
    pub fn new(config: Config) -> Self {
        let http = HttpClient::builder()
            .timeout(config.timeout())
            .user_agent(config.user_agent())
            .build()
            .expect("Failed to create HTTP client");
        Self { config, http }
    }

    pub fn from_env() -> Self {
        Self::new(Config::default())
    }

    /// Returns the configured endpoint with the API v2 path.
    pub fn base_url(&self) -> Result<url::Url> {
        let region = self
            .config
            .region()
            .map_err(|error| Error::Configuration(error.to_string()))?;
        let mut url = url::Url::parse(region.endpoint())
            .map_err(|error| Error::Configuration(error.to_string()))?;
        let path = url
            .path()
            .trim_end_matches('/')
            .trim_end_matches("/api/v1")
            .trim_end_matches("/api/v2");
        url.set_path(&format!("{path}/api/v2/"));
        url.set_query(None);
        url.set_fragment(None);
        Ok(url)
    }

    pub(super) async fn request<T: DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        identifiers: &[(&str, &str)],
        options: Option<&Query>,
        body: Option<Value>,
    ) -> Result<T> {
        let mut path = path.to_owned();
        for (name, value) in identifiers {
            if value.is_empty() || matches!(*value, "." | "..") {
                return Err(Error::Configuration(
                    "Path identifiers must not be empty or dot segments".into(),
                ));
            }
            path = path.replace(
                &format!("{{{name}}}"),
                &urlencoding::encode(value).replace('.', "%2E"),
            );
        }
        let mut url = self
            .base_url()?
            .join(path.trim_start_matches('/'))
            .map_err(|error| Error::Configuration(error.to_string()))?;
        if let Some(options) = options {
            let mut pairs = Vec::new();
            for (key, value) in options {
                query_pairs(key, value, &mut pairs);
            }
            if !pairs.is_empty() {
                url.query_pairs_mut().extend_pairs(pairs);
            }
        }
        let method = Method::from_bytes(method.as_bytes())
            .map_err(|error| Error::Configuration(error.to_string()))?;
        let credentials = self
            .config
            .credentials()
            .map_err(|error| Error::Configuration(error.to_string()))?;
        let retry = self.config.retry_config();
        let mut attempt = 0;
        loop {
            let mut request = self
                .http
                .request(method.clone(), url.clone())
                .bearer_auth(credentials.api_key())
                .header("Content-Type", "application/json");
            if let Some(body) = &body {
                request = request.json(body);
            }
            let response = match request.send().await {
                Ok(response) => response,
                Err(_)
                    if method == Method::GET
                        && retry.mode() != &RetryMode::Off
                        && attempt < *retry.max_attempts() =>
                {
                    attempt += 1;
                    tokio::time::sleep(
                        retry
                            .delay_for_attempt(attempt)
                            .min(Duration::from_secs(20)),
                    )
                    .await;
                    continue;
                }
                Err(error) => return Err(Error::Http(error)),
            };
            let status = response.status();
            let headers = response.headers().clone();
            let text = response.text().await?;
            if status.is_success() {
                let result = serde_json::from_str(if text.trim().is_empty() {
                    "null"
                } else {
                    &text
                })
                .map_err(|source| Error::ResponseDecode {
                    response: Box::new(HttpError {
                        status: status.as_u16(),
                        url: url.to_string(),
                        headers: headers.clone(),
                        body: text.clone(),
                        error: None,
                    }),
                    source,
                })?;
                self.notify(&headers, method.as_str(), url.as_str());
                return Ok(result);
            }
            if retry.mode() != &RetryMode::Off
                && attempt < *retry.max_attempts()
                && (status.as_u16() == 429 || (method == Method::GET && status.is_server_error()))
            {
                attempt += 1;
                let delay = if status.as_u16() == 429 {
                    header_number(&headers, "x-ratelimit-reset").map(Duration::from_secs)
                } else {
                    None
                }
                .unwrap_or_else(|| retry.delay_for_attempt(attempt));
                tokio::time::sleep(delay.min(Duration::from_secs(20))).await;
                continue;
            }
            let error = Box::new(HttpError {
                status: status.as_u16(),
                url: url.to_string(),
                headers,
                error: serde_json::from_str::<ApiError>(&text).ok(),
                body: text,
            });
            return Err(if status.as_u16() == 429 {
                Error::RateLimit(error)
            } else {
                Error::Api(error)
            });
        }
    }

    fn notify(&self, headers: &HeaderMap, method: &str, url: &str) {
        let Some(callback) = self.config.on_rate_limit_info() else {
            return;
        };
        let info = RateLimitInfo {
            limit: header_number(headers, "x-ratelimit-limit")
                .and_then(|value| value.try_into().ok()),
            remaining: header_number(headers, "x-ratelimit-remaining")
                .and_then(|value| value.try_into().ok()),
            reset: header_number(headers, "x-ratelimit-reset"),
            method: method.into(),
            url: url.into(),
        };
        if info.limit.is_some() || info.remaining.is_some() || info.reset.is_some() {
            let _ = std::panic::catch_unwind(AssertUnwindSafe(|| callback(&info)));
        }
    }
}

fn header_number(headers: &HeaderMap, name: &str) -> Option<u64> {
    headers.get(name)?.to_str().ok()?.parse().ok()
}

fn query_pairs(name: &str, value: &Value, pairs: &mut Vec<(String, String)>) {
    match value {
        Value::Null => {}
        Value::Object(fields) => {
            for (key, value) in fields {
                query_pairs(&format!("{name}[{key}]"), value, pairs);
            }
        }
        Value::Array(values) => {
            let name = if name.ends_with("[]") {
                name.to_owned()
            } else {
                format!("{name}[]")
            };
            for value in values {
                query_pairs(&name, value, pairs);
            }
        }
        Value::String(value) => pairs.push((name.into(), value.clone())),
        value => pairs.push((name.into(), value.to_string())),
    }
}
