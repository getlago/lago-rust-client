use lago_types::v2::models;
use serde_json::json;

#[test]
fn response_enums_preserve_unknown_values_and_inputs_stay_strict() {
    let value: models::BillableMetricEndpointObjectAggregationType =
        serde_json::from_value(json!("custom_agg")).unwrap();
    assert_eq!(
        value,
        models::BillableMetricEndpointObjectAggregationType::Unknown("custom_agg".into())
    );
    assert_eq!(serde_json::to_value(value).unwrap(), json!("custom_agg"));
    let value: models::InvoiceObjectInvoiceType =
        serde_json::from_value(json!("future_invoice")).unwrap();
    assert_eq!(
        serde_json::to_value(value).unwrap(),
        json!("future_invoice")
    );
    let value: models::WebhookEndpointObjectEventType =
        serde_json::from_value(json!("future.event")).unwrap();
    assert_eq!(serde_json::to_value(value).unwrap(), json!("future.event"));
    assert!(
        serde_json::from_value::<models::BillableMetricCreateAggregationType>(json!("custom_agg"))
            .is_err()
    );
    assert!(serde_json::from_value::<models::WebhookEventTypeEnum>(json!("future.event")).is_err());
}

#[test]
fn signing_key_debug_output_is_redacted_but_serialization_is_unchanged() {
    let key = models::WebhookEndpointSigningKeyObject {
        secret_key: "whsec_fake_test_secret".into(),
        ..Default::default()
    };
    assert!(!format!("{key:?}").contains(&key.secret_key));
    assert_eq!(
        serde_json::to_value(&key).unwrap()["secret_key"],
        "whsec_fake_test_secret"
    );
}
