use lago_client::{
    Config, Credentials, Region, RetryConfig, RetryMode,
    v2::{Client, Error, Optional, Query, models},
};
use mockito::Matcher;
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

fn configuration(url: &str) -> Config {
    Config::builder()
        .credentials(Credentials::new("test-key"))
        .region(Region::Custom(url.into()))
        .build()
}
fn sample(name: &str) -> String {
    let samples: Value = serde_json::from_str(include_str!("v2/schema_samples.json")).unwrap();
    samples[name].to_string()
}

#[test]
fn v2_configuration_keeps_v1_regions_and_supports_custom_prefixes() {
    assert_eq!(Region::Us.endpoint(), "https://api.getlago.com/api/v1");
    assert_eq!(
        Client::new(Config::builder().region(Region::Us).build())
            .base_url()
            .unwrap()
            .as_str(),
        "https://api.getlago.com/api/v2/"
    );
    assert_eq!(
        Client::new(Config::builder().region(Region::Eu).build())
            .base_url()
            .unwrap()
            .as_str(),
        "https://api.eu.getlago.com/api/v2/"
    );
    for suffix in ["/proxy", "/proxy/", "/proxy/api/v1", "/proxy/api/v2"] {
        assert_eq!(
            Client::new(configuration(&format!("https://lago.example{suffix}")))
                .base_url()
                .unwrap()
                .as_str(),
            "https://lago.example/proxy/api/v2/"
        );
    }
}

#[tokio::test]
async fn nested_identifiers_and_selectors_are_encoded_separately() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock(
            "PATCH",
            "/api/v2/contracts/acme%2Fus/applied_rate_cards/card%2Eone/rate_phases/phase%201",
        )
        .match_query(Matcher::UrlEncoded(
            "contract_code".into(),
            "annual + default".into(),
        ))
        .match_body(Matcher::Json(json!({"rate_phase":{"name":null}})))
        .with_body(sample("ContractRatePhase"))
        .create_async()
        .await;
    let input = models::RatePhaseUpdate {
        name: Optional::Null,
        ..Default::default()
    };
    let options = Query::from([("contract_code".into(), json!("annual + default"))]);
    Client::new(configuration(&server.url()))
        .contract_rate_phases("acme/us", "card.one")
        .patch(&input, "phase 1", Some(&options))
        .await
        .unwrap();
    mock.assert_async().await;
}

#[tokio::test]
async fn query_filters_preserve_arrays_false_empty_strings_and_opaque_cursors() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/api/v2/customers")
        .match_query("after=%2B%2F%3D&currencies%5B%5D=EUR&currencies%5B%5D=USD&include_total_count=false&metadata%5Breference%5D=&metadata%5Bteam%5D=a%26b")
        .with_body(sample("CustomersPaginated"))
        .create_async()
        .await;
    let options: Query = serde_json::from_value(json!({"currencies":["EUR","USD"], "include_total_count":false, "after":"+/=", "metadata":{"reference":"","team":"a&b"}, "search_term":null})).unwrap();
    Client::new(configuration(&server.url()))
        .customers()
        .get_all(Some(&options))
        .await
        .unwrap();
    mock.assert_async().await;
}

#[tokio::test]
async fn structured_errors_keep_status_headers_body_and_details() {
    for status in [400, 401, 403, 404, 422, 429, 500] {
        let mut server = mockito::Server::new_async().await;
        let body = json!({"code":"validation_errors","details":[{"code":"value_is_mandatory","field":"code","meta":{}}]}).to_string();
        let mock = server
            .mock("GET", "/api/v2/taxes/vat")
            .with_status(status)
            .with_header("x-ratelimit-reset", "0")
            .with_body(&body)
            .expect(1)
            .create_async()
            .await;
        let error = Client::new(configuration(&server.url()))
            .taxes()
            .get("vat", None)
            .await
            .unwrap_err();
        let response = match error {
            Error::Api(response) if status != 429 => response,
            Error::RateLimit(response) if status == 429 => response,
            other => panic!("unexpected error: {other}"),
        };
        assert_eq!(response.status, status as u16);
        assert_eq!(response.body, body);
        assert_eq!(response.headers["x-ratelimit-reset"], "0");
        assert!(response.url.ends_with("/api/v2/taxes/vat"));
        let error = response.error.unwrap();
        assert_eq!(error.code, "validation_errors");
        assert_eq!(error.details[0].field, "code");
        mock.assert_async().await;
    }
}

#[tokio::test]
async fn non_json_errors_and_invalid_success_json_remain_distinguishable() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/api/v2/taxes/vat")
        .with_status(502)
        .with_body("upstream failed")
        .create_async()
        .await;
    let client = Client::new(configuration(&server.url()));
    let Error::Api(response) = client.taxes().get("vat", None).await.unwrap_err() else {
        panic!("expected API error")
    };
    assert_eq!(response.body, "upstream failed");
    assert!(response.error.is_none());
    mock.assert_async().await;
    mock.remove_async().await;
    let mock = server
        .mock("GET", "/api/v2/taxes/vat")
        .with_body("not JSON")
        .create_async()
        .await;
    assert!(matches!(
        client.taxes().get("vat", None).await.unwrap_err(),
        Error::ResponseDecode { .. }
    ));
    mock.assert_async().await;
}

#[tokio::test]
async fn empty_success_responses_return_unit() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("POST", "/api/v2/invoices/invoice-1/retry_payment")
        .match_body(Matcher::Json(json!({})))
        .with_status(204)
        .create_async()
        .await;
    Client::new(configuration(&server.url()))
        .invoices()
        .retry_payment(
            "invoice-1",
            &models::RetryInvoicePaymentInput::default(),
            None,
        )
        .await
        .unwrap();
    mock.assert_async().await;
}

#[tokio::test]
async fn invalid_identifiers_and_body_serialization_fail_before_sending() {
    let client = Client::new(configuration("http://127.0.0.1:0"));
    for identifier in ["", ".", ".."] {
        assert!(matches!(
            client.taxes().get(identifier, None).await.unwrap_err(),
            Error::Configuration(_)
        ));
    }
    let mut properties = models::RatePropertiesInput::default();
    properties
        .additional_properties
        .insert("pricing_group_keys".into(), Value::Null);
    let input = models::RateCardRateCreate {
        rate_properties: Optional::Value(Box::new(properties)),
        ..Default::default()
    };
    assert!(matches!(
        client
            .rate_card_rates("card")
            .create(&input, None)
            .await
            .unwrap_err(),
        Error::Serialization(_)
    ));
}

#[tokio::test]
async fn configured_retries_keep_the_body_and_stop_at_the_limit() {
    for status in [429, 500] {
        let mut server = mockito::Server::new_async().await;
        let mock = server
            .mock("PATCH", "/api/v2/taxes/vat")
            .match_body(Matcher::Json(json!({"tax":{"description":null}})))
            .with_status(status)
            .with_header("x-ratelimit-reset", "0")
            .expect(if status == 429 { 2 } else { 1 })
            .create_async()
            .await;
        let config = Config::builder()
            .credentials(Credentials::new("test-key"))
            .region(Region::Custom(server.url()))
            .retry_config(
                RetryConfig::builder()
                    .mode(RetryMode::Standard)
                    .max_attempts(1)
                    .initial_delay(Duration::ZERO)
                    .build(),
            )
            .build();
        let input = models::TaxUpdate {
            description: Optional::Null,
            ..Default::default()
        };
        assert!(
            Client::new(config)
                .taxes()
                .patch(&input, "vat", None)
                .await
                .is_err()
        );
        mock.assert_async().await;
    }
}

#[tokio::test]
async fn rate_limit_callbacks_receive_headers_and_cannot_break_requests() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/api/v2/taxes/vat")
        .with_header("x-ratelimit-limit", "100")
        .with_header("x-ratelimit-remaining", "25")
        .with_body(sample("Tax"))
        .expect(2)
        .create_async()
        .await;
    let seen = Arc::new(Mutex::new(Vec::new()));
    let captured = seen.clone();
    let config = Config::builder()
        .credentials(Credentials::new("test-key"))
        .region(Region::Custom(server.url()))
        .on_rate_limit_info(Arc::new(move |info| {
            captured.lock().unwrap().push(info.clone())
        }))
        .build();
    Client::new(config).taxes().get("vat", None).await.unwrap();
    assert_eq!(seen.lock().unwrap()[0].usage_pct(), Some(0.75));
    let config = Config::builder()
        .credentials(Credentials::new("test-key"))
        .region(Region::Custom(server.url()))
        .on_rate_limit_info(Arc::new(|_| panic!("observer failed")))
        .build();
    Client::new(config).taxes().get("vat", None).await.unwrap();
    mock.assert_async().await;
}

#[tokio::test]
async fn pending_downloads_return_none_and_completed_downloads_return_the_record() {
    let mut server = mockito::Server::new_async().await;
    let client = Client::new(configuration(&server.url()));
    for (resource, action) in [
        ("invoices", "download_pdf"),
        ("credit_notes", "download_pdf"),
        ("credit_notes", "download_xml"),
    ] {
        let mock = server
            .mock(
                "POST",
                format!("/api/v2/{resource}/record-1/{action}").as_str(),
            )
            .with_status(202)
            .create_async()
            .await;
        let empty = match (resource, action) {
            ("invoices", _) => client
                .invoices()
                .download_pdf("record-1", None)
                .await
                .unwrap()
                .is_none(),
            (_, "download_pdf") => client
                .credit_notes()
                .download_pdf("record-1", None)
                .await
                .unwrap()
                .is_none(),
            _ => client
                .credit_notes()
                .download_xml("record-1", None)
                .await
                .unwrap()
                .is_none(),
        };
        assert!(empty);
        mock.assert_async().await;
    }
    let mock = server
        .mock("POST", "/api/v2/invoices/record-1/download_pdf")
        .with_body(sample("Invoice"))
        .create_async()
        .await;
    assert!(
        client
            .invoices()
            .download_pdf("record-1", None)
            .await
            .unwrap()
            .is_some()
    );
    mock.assert_async().await;
}

#[tokio::test]
async fn decoding_errors_keep_http_context() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("POST", "/api/v2/taxes")
        .with_body("not JSON")
        .with_header("x-request-id", "request-1")
        .expect(1)
        .create_async()
        .await;
    let error = Client::new(configuration(&server.url()))
        .taxes()
        .create(&models::TaxCreate::default(), None)
        .await
        .unwrap_err();
    let Error::ResponseDecode { response, source } = error else {
        panic!("expected decoding error")
    };
    assert_eq!(response.status, 200);
    assert_eq!(response.body, "not JSON");
    assert_eq!(response.headers["x-request-id"], "request-1");
    assert!(source.is_syntax());
    mock.assert_async().await;
}

#[tokio::test]
async fn get_requests_still_retry_transient_server_errors() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/api/v2/taxes/vat")
        .with_status(500)
        .expect(2)
        .create_async()
        .await;
    let config = Config::builder()
        .credentials(Credentials::new("test-key"))
        .region(Region::Custom(server.url()))
        .retry_config(
            RetryConfig::builder()
                .mode(RetryMode::Standard)
                .max_attempts(1)
                .initial_delay(Duration::ZERO)
                .build(),
        )
        .build();
    assert!(matches!(
        Client::new(config).taxes().get("vat", None).await,
        Err(Error::Api(_))
    ));
    mock.assert_async().await;
}

#[tokio::test]
async fn entitlement_lists_send_cursor_parameters_and_decode_the_page() {
    let mut server = mockito::Server::new_async().await;
    let query: Query = serde_json::from_value(json!({
        "limit": "1",
        "after": "cursor-1",
        "include_total_count": "true"
    }))
    .unwrap();
    let plan_mock = server
        .mock("GET", "/api/v2/plans/standard/entitlements")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("limit".into(), "1".into()),
            Matcher::UrlEncoded("after".into(), "cursor-1".into()),
            Matcher::UrlEncoded("include_total_count".into(), "true".into()),
        ]))
        .with_status(200)
        .with_body(
            json!({
                "plan_entitlements": [],
                "meta": {"next_cursor": "cursor-2", "prev_cursor": "cursor-0", "total_count": 3}
            })
            .to_string(),
        )
        .create_async()
        .await;
    let contract_mock = server
        .mock("GET", "/api/v2/contracts/contract-1/entitlements")
        .match_query(Matcher::UrlEncoded("before".into(), "cursor-2".into()))
        .with_status(200)
        .with_body(include_str!("v2/responses/contract_entitlements.json"))
        .create_async()
        .await;
    let client = Client::new(configuration(&server.url()));

    let plan_page = client
        .plan_entitlements("standard")
        .get_all(Some(&query))
        .await
        .unwrap();
    let meta = plan_page.meta.unwrap();
    assert_eq!(meta.next_cursor.as_deref(), Some("cursor-2"));
    assert_eq!(meta.prev_cursor.as_deref(), Some("cursor-0"));
    assert_eq!(meta.total_count, Optional::Value(3));

    let before: Query = serde_json::from_value(json!({"before": "cursor-2"})).unwrap();
    let contract_page = client
        .contract_entitlements("contract-1")
        .get_all(Some(&before))
        .await
        .unwrap();
    assert_eq!(contract_page.entitlements.len(), 1);
    assert_eq!(contract_page.entitlements[0].feature_code, "analytics");
    assert_eq!(
        contract_page.meta.unwrap().next_cursor.as_deref(),
        Some("cursor-next")
    );
    plan_mock.assert_async().await;
    contract_mock.assert_async().await;
}

#[tokio::test]
async fn entitlement_lists_return_pagination_errors() {
    let mut server = mockito::Server::new_async().await;
    let body = json!({
        "code": "invalid_pagination_parameter",
        "details": [{"code": "not_a_boolean", "field": "include_total_count", "meta": {}}]
    })
    .to_string();
    let mock = server
        .mock("GET", "/api/v2/contracts/contract-1/entitlements")
        .match_query(Matcher::Any)
        .with_status(400)
        .with_body(&body)
        .create_async()
        .await;
    let query: Query = serde_json::from_value(json!({"include_total_count": "yes"})).unwrap();
    let error = Client::new(configuration(&server.url()))
        .contract_entitlements("contract-1")
        .get_all(Some(&query))
        .await
        .unwrap_err();
    let Error::Api(response) = error else {
        panic!("expected API error")
    };
    assert_eq!(response.status, 400);
    let error = response.error.unwrap();
    assert_eq!(error.code, "invalid_pagination_parameter");
    assert_eq!(error.details[0].field, "include_total_count");
    mock.assert_async().await;
}
