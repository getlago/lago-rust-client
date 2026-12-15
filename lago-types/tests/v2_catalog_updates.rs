use lago_types::v2::models::{
    CatalogWalletSelectorObject, ContractAlertScopeObject, ContractAppliedRateCardUpdateInput,
    ContractObject, RateCardUsageSegmentObject, WebhookEndpointObject,
};
use serde_json::{Value, json};

fn sample(name: &str) -> Value {
    let samples: Value = serde_json::from_str(include_str!("v2/schema_samples.json")).unwrap();
    samples[name].clone()
}

#[test]
fn contract_responses_no_longer_require_billing_time() {
    let value = sample("ContractObject");
    assert!(value.get("billing_time").is_none());
    let parsed: ContractObject = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(serde_json::to_value(parsed).unwrap(), value);
}

#[test]
fn segment_prices_keep_decimal_and_timestamp_precision() {
    let value = json!({
        "rate_model":"standard", "rate_properties":{"amount":"100.000000000001"},
        "units":"1.25", "events_count":1, "amount_cents":125,
        "from_datetime":"2022-04-29T08:59:51.123456Z",
        "to_datetime":"2022-04-30T08:59:51.123456Z"
    });
    let parsed: RateCardUsageSegmentObject = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(serde_json::to_value(parsed).unwrap(), value);
}

#[test]
fn selector_variants_keep_their_distinct_fields() {
    for value in [
        json!({"type":"fee_type","code":"metered"}),
        json!({"type":"product_category","code":"compute"}),
        json!({"type":"product","code":"api_requests","with_product_filters":false}),
        json!({"type":"product_filters","code":"eu","product_code":"api_requests"}),
    ] {
        let parsed: CatalogWalletSelectorObject = serde_json::from_value(value.clone()).unwrap();
        assert!(!matches!(&parsed, CatalogWalletSelectorObject::Unknown(_)));
        assert_eq!(serde_json::to_value(parsed).unwrap(), value);
    }
}

#[test]
fn alert_scope_variants_keep_filters_and_false_values() {
    for value in [
        json!({"type":"contract","product_code":"api_requests","with_product_filters":false}),
        json!({"type":"contract","product_code":"api_requests","product_filter_codes":["eu"]}),
    ] {
        let parsed: ContractAlertScopeObject = serde_json::from_value(value.clone()).unwrap();
        assert!(!matches!(&parsed, ContractAlertScopeObject::Unknown(_)));
        assert_eq!(serde_json::to_value(parsed).unwrap(), value);
    }
}

#[test]
fn existing_webhook_algorithms_and_entitlement_events_are_readable() {
    for algorithm in ["jwt", "hmac", "standard_webhooks"] {
        let mut value = sample("WebhookEndpointObject");
        value["signature_algo"] = json!(algorithm);
        value["event_types"] = json!(["plan_entitlement.created", "contract_entitlement.deleted"]);
        let parsed: WebhookEndpointObject = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(parsed).unwrap(), value);
    }
}

#[test]
fn billing_scope_updates_preserve_omission() {
    for value in [
        json!({"applied_rate_card":{"units":"1.25"}}),
        json!({"applied_rate_card":{"billing_scope":"segment"}}),
    ] {
        let parsed: ContractAppliedRateCardUpdateInput =
            serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(parsed).unwrap(), value);
    }
}
