//! Smoke tests that open real HTTPS connections to the Lago API.
//!
//! The other tests use a mock server over plain HTTP, so they never exercise TLS.
//! These tests need network access and are ignored by default. Run them with:
//! `cargo test -p lago-client --test https_smoke -- --ignored`
//!
//! They send an invalid API key: a 401 proves that the TLS connection worked.

use std::time::Duration;

use lago_client::{Config, Credentials, LagoClient, Region};
use lago_types::{error::LagoError, requests::invoice::ListInvoicesRequest};

const INVALID_API_KEY: &str = "invalid-test-key";

#[tokio::test]
#[ignore = "requires network access"]
async fn client_connects_to_the_lago_api_over_https() {
    for region in [Region::Us, Region::Eu] {
        let client = LagoClient::new(
            Config::builder()
                .region(region.clone())
                .credentials(Credentials::new(INVALID_API_KEY))
                .build(),
        );

        let result = client
            .list_invoices(Some(ListInvoicesRequest::default()))
            .await;

        assert!(
            matches!(result, Err(LagoError::Unauthorized)),
            "{region:?}: expected Unauthorized, got {:?}",
            result.err()
        );
    }
}

/// `reqwest` uses the system TLS library by default, so `rustls` is selected
/// explicitly here to cover its upgrades.
#[tokio::test]
#[ignore = "requires network access"]
async fn rustls_connects_to_the_lago_api_over_https() {
    let http_client = reqwest::Client::builder()
        .use_rustls_tls()
        .timeout(Duration::from_secs(30))
        .build()
        .unwrap();

    for region in [Region::Us, Region::Eu] {
        let response = http_client
            .get(format!("{}/invoices", region.endpoint()))
            .bearer_auth(INVALID_API_KEY)
            .send()
            .await
            .unwrap_or_else(|error| panic!("{region:?}: {error:?}"));

        assert_eq!(
            response.status(),
            reqwest::StatusCode::UNAUTHORIZED,
            "{region:?}"
        );
    }
}
