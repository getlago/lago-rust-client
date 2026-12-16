use lago_types::v2::{Optional, models::*};
use serde_json::{Value, json};

#[test]
fn inputs_distinguish_omitted_null_false_zero_and_empty_values() {
    let update = CustomerUpdate {
        city: Optional::Null,
        sync: Optional::Value(false),
        invoice_grace_period: Optional::Value(0),
        name: Optional::Value(String::new()),
        metadata: Optional::Value(vec![]),
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(update).unwrap(),
        json!({
            "city": null, "sync": false, "invoice_grace_period": 0, "name": "", "metadata": []
        })
    );
    let update: CustomerUpdate = serde_json::from_value(json!({"city": null})).unwrap();
    assert_eq!(update.city, Optional::Null);
    assert_eq!(update.name, Optional::Unset);
}

#[test]
fn contract_creation_requires_a_code_but_updates_do_not() {
    for code in [None, Some(Value::Null)] {
        let mut input = json!({"external_id": "contract-1", "external_customer_id": "customer-1"});
        if let Some(code) = code {
            input["code"] = code;
        }
        assert!(serde_json::from_value::<ContractCreate>(input).is_err());
    }
    let input: ContractCreate = serde_json::from_value(json!({
        "external_id": "contract-1", "external_customer_id": "customer-1", "code": "initial"
    }))
    .unwrap();
    assert_eq!(input.code, "initial");
    let update: ContractUpdate = serde_json::from_value(json!({"name": "Updated"})).unwrap();
    assert_eq!(
        serde_json::to_value(update).unwrap(),
        json!({"name": "Updated"})
    );
}

#[test]
fn contract_responses_require_a_nullable_code_key() {
    let samples: Value = serde_json::from_str(include_str!("v2/schema_samples.json")).unwrap();
    let mut sample = samples["ContractObject"].clone();
    sample["code"] = Value::Null;
    let contract: ContractObject = serde_json::from_value(sample.clone()).unwrap();
    assert_eq!(contract.code, None);
    assert_eq!(serde_json::to_value(contract).unwrap()["code"], Value::Null);
    sample.as_object_mut().unwrap().remove("code");
    assert!(serde_json::from_value::<ContractObject>(sample).is_err());
}

#[test]
fn decimals_and_timestamp_strings_keep_their_precision() {
    let input: RatePropertiesInput =
        serde_json::from_value(json!({"amount": "123.4567890123456789"})).unwrap();
    assert_eq!(
        serde_json::to_value(input).unwrap()["amount"],
        "123.4567890123456789"
    );
    let samples: Value = serde_json::from_str(include_str!("v2/schema_samples.json")).unwrap();
    let mut sample = samples["ContractObject"].clone();
    sample["created_at"] = json!("2026-12-02T10:00:00.123456Z");
    let contract: ContractObject = serde_json::from_value(sample).unwrap();
    assert_eq!(contract.created_at, "2026-12-02T10:00:00.123456Z");
}

#[test]
fn rate_properties_reject_removed_keys_and_preserve_custom_fields() {
    for value in [json!([]), json!(["region"]), Value::Null] {
        assert!(
            serde_json::from_value::<RatePropertiesInput>(json!({"pricing_group_keys": value}))
                .is_err()
        );
        assert!(
            serde_json::from_value::<RatePropertiesObject>(json!({"pricing_group_keys": value}))
                .is_err()
        );
    }
    let mut input = RatePropertiesInput::default();
    input
        .additional_properties
        .insert("pricing_group_keys".into(), Value::Null);
    assert!(serde_json::to_value(input).is_err());
    let sample = json!({"amount": "1.25", "custom": {"pricing_group_keys": ["region"]}});
    let input: RatePropertiesInput = serde_json::from_value(sample.clone()).unwrap();
    assert_eq!(serde_json::to_value(input).unwrap(), sample);
}

#[test]
fn integration_customers_accept_quickbooks() {
    let link = json!({"integration_type": "quickbooks", "integration_code": "qb_main"});
    let create: CustomerCreateIntegrationCustomersItem =
        serde_json::from_value(link.clone()).unwrap();
    assert_eq!(
        serde_json::to_value(create).unwrap()["integration_type"],
        "quickbooks"
    );
    let update: CustomerUpdateIntegrationCustomersItem =
        serde_json::from_value(link.clone()).unwrap();
    assert_eq!(
        serde_json::to_value(update).unwrap()["integration_type"],
        "quickbooks"
    );
    let base: CustomerBaseInputIntegrationCustomersItem = serde_json::from_value(link).unwrap();
    assert_eq!(
        serde_json::to_value(base).unwrap()["integration_type"],
        "quickbooks"
    );
    assert!(
        serde_json::from_value::<CustomerCreateIntegrationCustomersItem>(
            json!({"integration_type": "unknown_provider"})
        )
        .is_err()
    );
}
