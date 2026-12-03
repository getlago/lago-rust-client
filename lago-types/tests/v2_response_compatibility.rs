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
fn wallet_selectors_preserve_unknown_objects() {
    let selectors = vec![
        json!({"type": "future_selector", "code": "api", "options": {"enabled": true}}),
        json!({"type": "fee_type", "code": "future_fee"}),
    ];
    for value in &selectors {
        let parsed: models::CatalogWalletSelectorObject =
            serde_json::from_value(value.clone()).unwrap();
        assert!(matches!(
            &parsed,
            models::CatalogWalletSelectorObject::Unknown(raw) if raw == value
        ));
        assert_eq!(serde_json::to_value(parsed).unwrap(), *value);
    }

    let samples: serde_json::Value =
        serde_json::from_str(include_str!("v2/schema_samples.json")).unwrap();
    let mut plan_wallet = samples["PlanWalletObject"].clone();
    plan_wallet["applies_to"]["include"] = json!(selectors);
    let parsed: models::PlanWalletObject = serde_json::from_value(plan_wallet.clone()).unwrap();
    assert_eq!(serde_json::to_value(parsed).unwrap(), plan_wallet);

    let mut contract_wallet = samples["ContractWalletObject"].clone();
    contract_wallet["applies_to"]["include"] = json!(selectors);
    let parsed: models::ContractWalletObject =
        serde_json::from_value(contract_wallet.clone()).unwrap();
    assert_eq!(serde_json::to_value(parsed).unwrap(), contract_wallet);
}

#[test]
fn contract_alert_scopes_preserve_unknown_objects() {
    let value = json!({
        "type": "future_scope", "product_code": "api",
        "options": {"product_filter_codes": ["eu"]}
    });
    let parsed: models::ContractAlertScopeObject = serde_json::from_value(value.clone()).unwrap();
    assert!(matches!(
        &parsed,
        models::ContractAlertScopeObject::Unknown(raw) if raw == &value
    ));
    assert_eq!(serde_json::to_value(parsed).unwrap(), value);

    let samples: serde_json::Value =
        serde_json::from_str(include_str!("v2/schema_samples.json")).unwrap();
    let mut alert = samples["ContractAlertObject"].clone();
    alert["scope"] = json!([value]);
    let parsed: models::ContractAlertObject = serde_json::from_value(alert.clone()).unwrap();
    assert_eq!(serde_json::to_value(parsed).unwrap(), alert);
}

#[test]
fn selector_and_scope_inputs_reject_unknown_types() {
    assert!(
        serde_json::from_value::<models::CatalogWalletSelectorInput>(
            json!({"type": "future_selector", "code": "api"})
        )
        .is_err()
    );
    assert!(
        serde_json::from_value::<models::ContractAlertScopeInput>(
            json!({"type": "future_scope", "product_code": "api"})
        )
        .is_err()
    );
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
