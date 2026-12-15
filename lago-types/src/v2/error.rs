use super::models::ApiError;
use reqwest::header::HeaderMap;
use thiserror::Error;

/// The HTTP response returned for an unsuccessful v2 request.
#[derive(Debug)]
pub struct HttpError {
    pub status: u16,
    pub url: String,
    pub headers: HeaderMap,
    pub body: String,
    pub error: Option<ApiError>,
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "API v2 returned HTTP {}: {}",
            self.status, self.body
        )
    }
}

impl std::error::Error for HttpError {}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Could not decode API v2 response: {source}")]
    ResponseDecode {
        response: Box<HttpError>,
        #[source]
        source: serde_json::Error,
    },
    #[error("Invalid configuration: {0}")]
    Configuration(String),
    #[error(transparent)]
    Api(Box<HttpError>),
    #[error("Rate limit exceeded: {0}")]
    RateLimit(Box<HttpError>),
}

pub type Result<T> = std::result::Result<T, Error>;
