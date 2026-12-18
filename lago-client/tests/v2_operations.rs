use lago_client::{
    Config, Credentials, Region,
    v2::{Client, OPENAPI_REVISION, Query, models},
};
use mockito::Matcher;
use serde_json::{Value, json};

fn client(url: &str) -> Client {
    Client::new(
        Config::builder()
            .credentials(Credentials::new("test-key"))
            .region(Region::Custom(url.into()))
            .build(),
    )
}

#[tokio::test]
async fn all_documented_operations_send_and_decode_the_http_contract() {
    let contracts: Value = serde_json::from_str(include_str!("v2/operations.json")).unwrap();
    let samples: Value = serde_json::from_str(include_str!("v2/schema_samples.json")).unwrap();
    assert_eq!(contracts["openapi_revision"], OPENAPI_REVISION);
    let operations = contracts["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 214);
    for operation in operations {
        let id = operation["operation_id"].as_str().unwrap();
        let mut path = operation["path"].as_str().unwrap().to_string();
        for key in operation["parents"]
            .as_array()
            .unwrap()
            .iter()
            .chain(operation["ids"].as_array().unwrap())
        {
            let key = key.as_str().unwrap();
            path = path.replace(&format!("{{{key}}}"), &format!("{key}-123"));
        }
        let mut server = mockito::Server::new_async().await;
        let client = client(&server.url());
        let mut expected_body = operation["request_schema"]
            .as_str()
            .map(|name| samples[name].clone());
        let input = match operation["request_root"].as_str() {
            Some(root) => {
                let expected = expected_body.as_mut().unwrap();
                if expected.get(root).is_none() {
                    expected[root] = json!({});
                }
                expected[root].clone()
            }
            None => expected_body.clone().unwrap_or(Value::Null),
        };
        let response = operation["response_schema"]
            .as_str()
            .map(|name| samples[name].clone())
            .unwrap_or(Value::Null);
        let mut mock = server
            .mock(
                operation["http"].as_str().unwrap(),
                format!("/api/v2{path}").as_str(),
            )
            .match_header("authorization", "Bearer test-key")
            .match_header("content-type", "application/json")
            .with_status(200);
        if let Some(body) = expected_body {
            mock = mock.match_request(move |request| {
                let actual: Value = serde_json::from_slice(request.body().unwrap()).unwrap();
                assert_eq!(normalize(actual), normalize(body.clone()));
                true
            });
        } else {
            mock = mock.match_body("");
        }
        let query: Query = serde_json::from_value(operation["query"].clone()).unwrap();
        let pairs: Vec<_> = query
            .iter()
            .flat_map(|(key, value)| match value {
                Value::Array(values) => values
                    .iter()
                    .map(|value| (key.as_str(), value.as_str().unwrap()))
                    .collect::<Vec<_>>(),
                Value::String(value) => vec![(key.as_str(), value.as_str())],
                _ => panic!("unsupported test query"),
            })
            .collect();
        if !pairs.is_empty() {
            let expected_query = url::form_urlencoded::Serializer::new(String::new())
                .extend_pairs(pairs)
                .finish();
            mock = mock.match_query(Matcher::Exact(expected_query));
        }
        if operation["response_schema"].is_null() {
            mock = mock.with_body("");
        } else {
            mock = mock.with_body(response.to_string());
        }
        let mock = mock.create_async().await;
        let actual: Value = match id {
            "findAllTaxes" => {
                serde_json::to_value(client.taxes().get_all(Some(&query)).await.unwrap()).unwrap()
            }
            "createTax" => {
                let input: models::TaxCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(client.taxes().create(&input, Some(&query)).await.unwrap())
                    .unwrap()
            }
            "findTax" => {
                serde_json::to_value(client.taxes().get("code-123", Some(&query)).await.unwrap())
                    .unwrap()
            }
            "updateTax" => {
                let input: models::TaxUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .taxes()
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchTax" => {
                let input: models::TaxUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .taxes()
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyTax" => serde_json::to_value(
                client
                    .taxes()
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllProductCategories" => serde_json::to_value(
                client
                    .product_categories()
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createProductCategory" => {
                let input: models::ProductCategoryCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .product_categories()
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findProductCategory" => serde_json::to_value(
                client
                    .product_categories()
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateProductCategory" => {
                let input: models::ProductCategoryUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .product_categories()
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchProductCategory" => {
                let input: models::ProductCategoryUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .product_categories()
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyProductCategory" => serde_json::to_value(
                client
                    .product_categories()
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllProducts" => {
                serde_json::to_value(client.products().get_all(Some(&query)).await.unwrap())
                    .unwrap()
            }
            "createProduct" => {
                let input: models::ProductCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .products()
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findProduct" => serde_json::to_value(
                client
                    .products()
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateProduct" => {
                let input: models::ProductUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .products()
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchProduct" => {
                let input: models::ProductUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .products()
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyProduct" => serde_json::to_value(
                client
                    .products()
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllProductFilters" => serde_json::to_value(
                client
                    .product_filters("product_code-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createProductFilter" => {
                let input: models::ProductFilterCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .product_filters("product_code-123")
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findProductFilter" => serde_json::to_value(
                client
                    .product_filters("product_code-123")
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateProductFilter" => {
                let input: models::ProductFilterUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .product_filters("product_code-123")
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchProductFilter" => {
                let input: models::ProductFilterUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .product_filters("product_code-123")
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyProductFilter" => serde_json::to_value(
                client
                    .product_filters("product_code-123")
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllRateCards" => {
                serde_json::to_value(client.rate_cards().get_all(Some(&query)).await.unwrap())
                    .unwrap()
            }
            "createRateCard" => {
                let input: models::RateCardCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .rate_cards()
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findRateCard" => serde_json::to_value(
                client
                    .rate_cards()
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateRateCard" => {
                let input: models::RateCardUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .rate_cards()
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchRateCard" => {
                let input: models::RateCardUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .rate_cards()
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyRateCard" => serde_json::to_value(
                client
                    .rate_cards()
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllRateCardRates" => serde_json::to_value(
                client
                    .rate_card_rates("rate_card_code-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createRateCardRate" => {
                let input: models::RateCardRateCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .rate_card_rates("rate_card_code-123")
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findRateCardRate" => serde_json::to_value(
                client
                    .rate_card_rates("rate_card_code-123")
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateRateCardRate" => {
                let input: models::RateCardRateUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .rate_card_rates("rate_card_code-123")
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchRateCardRate" => {
                let input: models::RateCardRateUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .rate_card_rates("rate_card_code-123")
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyRateCardRate" => serde_json::to_value(
                client
                    .rate_card_rates("rate_card_code-123")
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllCatalogPlans" => {
                serde_json::to_value(client.plans().get_all(Some(&query)).await.unwrap()).unwrap()
            }
            "createCatalogPlan" => {
                let input: models::CatalogPlanCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(client.plans().create(&input, Some(&query)).await.unwrap())
                    .unwrap()
            }
            "findCatalogPlan" => {
                serde_json::to_value(client.plans().get("code-123", Some(&query)).await.unwrap())
                    .unwrap()
            }
            "updateCatalogPlan" => {
                let input: models::CatalogPlanUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plans()
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchCatalogPlan" => {
                let input: models::CatalogPlanUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plans()
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findAllPlanAppliedRateCards" => serde_json::to_value(
                client
                    .plan_applied_rate_cards("plan_code-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createPlanAppliedRateCard" => {
                let input: models::PlanAppliedRateCardCreate =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_applied_rate_cards("plan_code-123")
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findPlanAppliedRateCard" => serde_json::to_value(
                client
                    .plan_applied_rate_cards("plan_code-123")
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updatePlanAppliedRateCard" => {
                let input: models::PlanAppliedRateCardUpdate =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_applied_rate_cards("plan_code-123")
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchPlanAppliedRateCard" => {
                let input: models::PlanAppliedRateCardUpdate =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_applied_rate_cards("plan_code-123")
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyPlanAppliedRateCard" => serde_json::to_value(
                client
                    .plan_applied_rate_cards("plan_code-123")
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllPlanRatePhases" => serde_json::to_value(
                client
                    .plan_rate_phases("plan_code-123", "applied_rate_card_code-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createPlanRatePhase" => {
                let input: models::RatePhaseCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_rate_phases("plan_code-123", "applied_rate_card_code-123")
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "updatePlanRatePhase" => {
                let input: models::RatePhaseUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_rate_phases("plan_code-123", "applied_rate_card_code-123")
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchPlanRatePhase" => {
                let input: models::RatePhaseUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_rate_phases("plan_code-123", "applied_rate_card_code-123")
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyPlanRatePhase" => serde_json::to_value(
                client
                    .plan_rate_phases("plan_code-123", "applied_rate_card_code-123")
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllContractAppliedRateCards" => serde_json::to_value(
                client
                    .contract_applied_rate_cards("contract_external_id-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createContractAppliedRateCard" => {
                let input: models::ContractAppliedRateCardCreate =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_applied_rate_cards("contract_external_id-123")
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findContractAppliedRateCard" => serde_json::to_value(
                client
                    .contract_applied_rate_cards("contract_external_id-123")
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateContractAppliedRateCard" => {
                let input: models::ContractAppliedRateCardUpdate =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_applied_rate_cards("contract_external_id-123")
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchContractAppliedRateCard" => {
                let input: models::ContractAppliedRateCardUpdate =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_applied_rate_cards("contract_external_id-123")
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyContractAppliedRateCard" => serde_json::to_value(
                client
                    .contract_applied_rate_cards("contract_external_id-123")
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllContractRatePhases" => serde_json::to_value(
                client
                    .contract_rate_phases("contract_external_id-123", "applied_rate_card_code-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createContractRatePhase" => {
                let input: models::RatePhaseCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_rate_phases(
                            "contract_external_id-123",
                            "applied_rate_card_code-123",
                        )
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "updateContractRatePhase" => {
                let input: models::RatePhaseUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_rate_phases(
                            "contract_external_id-123",
                            "applied_rate_card_code-123",
                        )
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchContractRatePhase" => {
                let input: models::RatePhaseUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_rate_phases(
                            "contract_external_id-123",
                            "applied_rate_card_code-123",
                        )
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyContractRatePhase" => serde_json::to_value(
                client
                    .contract_rate_phases("contract_external_id-123", "applied_rate_card_code-123")
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllContracts" => {
                serde_json::to_value(client.contracts().get_all(Some(&query)).await.unwrap())
                    .unwrap()
            }
            "createContract" => {
                let input: models::ContractCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contracts()
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findContract" => serde_json::to_value(
                client
                    .contracts()
                    .get("external_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateContract" => {
                let input: models::ContractUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contracts()
                        .update(&input, "external_id-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchContract" => {
                let input: models::ContractUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contracts()
                        .patch(&input, "external_id-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyContract" => serde_json::to_value(
                client
                    .contracts()
                    .delete("external_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "publishContract" => serde_json::to_value(
                client
                    .contracts()
                    .publish("external_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findContractCurrentUsage" => serde_json::to_value(
                client
                    .contracts()
                    .current_usage("external_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllInvoices" => {
                serde_json::to_value(client.invoices().get_all(Some(&query)).await.unwrap())
                    .unwrap()
            }
            "findInvoice" => serde_json::to_value(
                client
                    .invoices()
                    .get("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateInvoice" => {
                let input: models::InvoiceUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .invoices()
                        .update(&input, "lago_id-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchInvoice" => {
                let input: models::InvoiceUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .invoices()
                        .patch(&input, "lago_id-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyInvoice" => serde_json::to_value(
                client
                    .invoices()
                    .delete("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "voidInvoice" => {
                let input: models::VoidInvoiceInput = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .invoices()
                        .void("lago_id-123", &input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "loseDisputeInvoice" => serde_json::to_value(
                client
                    .invoices()
                    .lose_dispute("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "downloadPdfInvoice" => serde_json::to_value(
                client
                    .invoices()
                    .download_pdf("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "resendEmailInvoice" => {
                let input: models::ResendEmailInput = serde_json::from_value(input).unwrap();
                client
                    .invoices()
                    .resend_email("lago_id-123", &input, Some(&query))
                    .await
                    .unwrap();
                serde_json::Value::Null
            }
            "retryTaxesInvoice" => serde_json::to_value(
                client
                    .invoices()
                    .retry_taxes("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "retryPaymentInvoice" => {
                let input: models::RetryInvoicePaymentInput =
                    serde_json::from_value(input).unwrap();
                client
                    .invoices()
                    .retry_payment("lago_id-123", &input, Some(&query))
                    .await
                    .unwrap();
                serde_json::Value::Null
            }
            "finalizeInvoice" => serde_json::to_value(
                client
                    .invoices()
                    .finalize("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "refreshInvoice" => serde_json::to_value(
                client
                    .invoices()
                    .refresh("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createInvoicePaymentUrl" => serde_json::to_value(
                client
                    .invoices()
                    .payment_url("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllFees" => {
                serde_json::to_value(client.fees().get_all(Some(&query)).await.unwrap()).unwrap()
            }
            "findFee" => serde_json::to_value(
                client
                    .fees()
                    .get("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateFee" => {
                let input: models::FeeUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .fees()
                        .update(&input, "lago_id-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchFee" => {
                let input: models::FeeUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .fees()
                        .patch(&input, "lago_id-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyFee" => serde_json::to_value(
                client
                    .fees()
                    .delete("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllPayments" => {
                serde_json::to_value(client.payments().get_all(Some(&query)).await.unwrap())
                    .unwrap()
            }
            "createPayment" => {
                let input: models::PaymentCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .payments()
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findPayment" => serde_json::to_value(
                client
                    .payments()
                    .get("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllPaymentRequests" => serde_json::to_value(
                client
                    .payment_requests()
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createPaymentRequest" => {
                let input: models::PaymentRequestCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .payment_requests()
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findPaymentRequest" => serde_json::to_value(
                client
                    .payment_requests()
                    .get("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllPaymentReceipts" => serde_json::to_value(
                client
                    .payment_receipts()
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findPaymentReceipt" => serde_json::to_value(
                client
                    .payment_receipts()
                    .get("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "resendPaymentReceiptEmail" => {
                let input: models::ResendEmailInput = serde_json::from_value(input).unwrap();
                client
                    .payment_receipts()
                    .resend_email("lago_id-123", &input, Some(&query))
                    .await
                    .unwrap();
                serde_json::Value::Null
            }
            "findAllCreditNotes" => {
                serde_json::to_value(client.credit_notes().get_all(Some(&query)).await.unwrap())
                    .unwrap()
            }
            "createCreditNote" => {
                let input: models::CreditNoteCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .credit_notes()
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findCreditNote" => serde_json::to_value(
                client
                    .credit_notes()
                    .get("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateCreditNote" => {
                let input: models::CreditNoteUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .credit_notes()
                        .update(&input, "lago_id-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchCreditNote" => {
                let input: models::CreditNoteUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .credit_notes()
                        .patch(&input, "lago_id-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "estimateCreditNote" => {
                let input: models::CreditNoteEstimate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .credit_notes()
                        .estimate(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "downloadPdfCreditNote" => serde_json::to_value(
                client
                    .credit_notes()
                    .download_pdf("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "downloadXmlCreditNote" => serde_json::to_value(
                client
                    .credit_notes()
                    .download_xml("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "resendEmailCreditNote" => {
                let input: models::ResendEmailInput = serde_json::from_value(input).unwrap();
                client
                    .credit_notes()
                    .resend_email("lago_id-123", &input, Some(&query))
                    .await
                    .unwrap();
                serde_json::Value::Null
            }
            "voidCreditNote" => serde_json::to_value(
                client
                    .credit_notes()
                    .void("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "postCreditNoteMetadata" => {
                let input: std::collections::BTreeMap<String, Option<String>> =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .credit_notes()
                        .replace_metadata("credit_note_id-123", &input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "putCreditNoteMetadata" => {
                let input: std::collections::BTreeMap<String, Option<String>> =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .credit_notes()
                        .update_metadata("credit_note_id-123", &input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchCreditNoteMetadata" => {
                let input: std::collections::BTreeMap<String, Option<String>> =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .credit_notes()
                        .patch_metadata("credit_note_id-123", &input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "deleteCreditNoteMetadata" => serde_json::to_value(
                client
                    .credit_notes()
                    .destroy_metadata("credit_note_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "deleteCreditNoteMetadataKey" => serde_json::to_value(
                client
                    .credit_notes()
                    .destroy_metadata_key("credit_note_id-123", "key-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllCustomers" => {
                serde_json::to_value(client.customers().get_all(Some(&query)).await.unwrap())
                    .unwrap()
            }
            "createCustomer" => {
                let input: models::CustomerCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .customers()
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findCustomer" => serde_json::to_value(
                client
                    .customers()
                    .get("external_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateCustomer" => {
                let input: models::CustomerUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .customers()
                        .update(&input, "external_id-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchCustomer" => {
                let input: models::CustomerUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .customers()
                        .patch(&input, "external_id-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyCustomer" => serde_json::to_value(
                client
                    .customers()
                    .delete("external_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createCustomerCheckoutUrl" => serde_json::to_value(
                client
                    .customers()
                    .checkout_url("customer_external_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllCustomerInvoices" => serde_json::to_value(
                client
                    .customers()
                    .invoices("customer_external_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllCustomerCreditNotes" => serde_json::to_value(
                client
                    .customers()
                    .credit_notes("customer_external_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllCustomerPayments" => serde_json::to_value(
                client
                    .customers()
                    .payments("customer_external_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllCustomerPaymentRequests" => serde_json::to_value(
                client
                    .customers()
                    .payment_requests("customer_external_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllCustomerPaymentMethods" => serde_json::to_value(
                client
                    .customers()
                    .payment_methods("customer_external_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "destroyCustomerPaymentMethod" => serde_json::to_value(
                client
                    .customers()
                    .destroy_payment_method("customer_external_id-123", "lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "setDefaultCustomerPaymentMethod" => serde_json::to_value(
                client
                    .customers()
                    .set_default_payment_method(
                        "customer_external_id-123",
                        "lago_id-123",
                        Some(&query),
                    )
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findOrganization" => {
                serde_json::to_value(client.organizations().get(Some(&query)).await.unwrap())
                    .unwrap()
            }
            "updateOrganization" => {
                let input: models::OrganizationUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .organizations()
                        .update(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findAllBillingEntities" => serde_json::to_value(
                client
                    .billing_entities()
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createBillingEntity" => {
                let input: models::BillingEntityCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .billing_entities()
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findBillingEntity" => serde_json::to_value(
                client
                    .billing_entities()
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateBillingEntity" => {
                let input: models::BillingEntityUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .billing_entities()
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchBillingEntity" => {
                let input: models::BillingEntityUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .billing_entities()
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findAllBillableMetrics" => serde_json::to_value(
                client
                    .billable_metrics()
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createBillableMetric" => {
                let input: models::BillableMetricCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .billable_metrics()
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findBillableMetric" => serde_json::to_value(
                client
                    .billable_metrics()
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateBillableMetric" => {
                let input: models::BillableMetricUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .billable_metrics()
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchBillableMetric" => {
                let input: models::BillableMetricUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .billable_metrics()
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyBillableMetric" => serde_json::to_value(
                client
                    .billable_metrics()
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllEvents" => {
                serde_json::to_value(client.events().get_all(Some(&query)).await.unwrap()).unwrap()
            }
            "createEvent" => {
                let input: models::EventCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(client.events().create(&input, Some(&query)).await.unwrap())
                    .unwrap()
            }
            "createEventsBatch" => {
                let input: Vec<models::EventInput> = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .events()
                        .create_batch(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findAllActivityLogs" => {
                serde_json::to_value(client.activity_logs().get_all(Some(&query)).await.unwrap())
                    .unwrap()
            }
            "findActivityLog" => serde_json::to_value(
                client
                    .activity_logs()
                    .get("activity_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllApiLogs" => {
                serde_json::to_value(client.api_logs().get_all(Some(&query)).await.unwrap())
                    .unwrap()
            }
            "findApiLog" => serde_json::to_value(
                client
                    .api_logs()
                    .get("request_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllSecurityLogs" => {
                serde_json::to_value(client.security_logs().get_all(Some(&query)).await.unwrap())
                    .unwrap()
            }
            "findSecurityLog" => serde_json::to_value(
                client
                    .security_logs()
                    .get("log_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllWebhookEndpoints" => serde_json::to_value(
                client
                    .webhook_endpoints()
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createWebhookEndpoint" => {
                let input: models::WebhookEndpointCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .webhook_endpoints()
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findWebhookEndpoint" => serde_json::to_value(
                client
                    .webhook_endpoints()
                    .get("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateWebhookEndpoint" => {
                let input: models::WebhookEndpointUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .webhook_endpoints()
                        .update(&input, "lago_id-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchWebhookEndpoint" => {
                let input: models::WebhookEndpointUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .webhook_endpoints()
                        .patch(&input, "lago_id-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyWebhookEndpoint" => serde_json::to_value(
                client
                    .webhook_endpoints()
                    .delete("lago_id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllFeatures" => {
                serde_json::to_value(client.features().get_all(Some(&query)).await.unwrap())
                    .unwrap()
            }
            "createFeature" => {
                let input: models::FeatureCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .features()
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findFeature" => serde_json::to_value(
                client
                    .features()
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateFeature" => {
                let input: models::FeatureUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .features()
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchFeature" => {
                let input: models::FeatureUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .features()
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyFeature" => serde_json::to_value(
                client
                    .features()
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllFeaturePrivileges" => serde_json::to_value(
                client
                    .feature_privileges("feature_code-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createFeaturePrivilege" => {
                let input: models::FeaturePrivilegeCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .feature_privileges("feature_code-123")
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findFeaturePrivilege" => serde_json::to_value(
                client
                    .feature_privileges("feature_code-123")
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateFeaturePrivilege" => {
                let input: models::FeaturePrivilegeUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .feature_privileges("feature_code-123")
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchFeaturePrivilege" => {
                let input: models::FeaturePrivilegeUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .feature_privileges("feature_code-123")
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyFeaturePrivilege" => serde_json::to_value(
                client
                    .feature_privileges("feature_code-123")
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllPlanWallets" => serde_json::to_value(
                client
                    .plan_wallets("plan_code-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createPlanWallet" => {
                let input: models::PlanWalletCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_wallets("plan_code-123")
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findPlanWallet" => serde_json::to_value(
                client
                    .plan_wallets("plan_code-123")
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updatePlanWallet" => {
                let input: models::PlanWalletUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_wallets("plan_code-123")
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchPlanWallet" => {
                let input: models::PlanWalletUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_wallets("plan_code-123")
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyPlanWallet" => serde_json::to_value(
                client
                    .plan_wallets("plan_code-123")
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllContractWallets" => serde_json::to_value(
                client
                    .contract_wallets("contract_external_id-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createContractWallet" => {
                let input: models::ContractWalletCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_wallets("contract_external_id-123")
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findContractWallet" => serde_json::to_value(
                client
                    .contract_wallets("contract_external_id-123")
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateContractWallet" => {
                let input: models::ContractWalletUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_wallets("contract_external_id-123")
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchContractWallet" => {
                let input: models::ContractWalletUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_wallets("contract_external_id-123")
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyContractWallet" => serde_json::to_value(
                client
                    .contract_wallets("contract_external_id-123")
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllContractWalletTransactions" => serde_json::to_value(
                client
                    .contract_wallet_transactions("contract_external_id-123", "wallet_code-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findContractWalletTransaction" => serde_json::to_value(
                client
                    .contract_wallet_transactions("contract_external_id-123", "wallet_code-123")
                    .get("id-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllPlanWalletAlerts" => serde_json::to_value(
                client
                    .plan_wallet_alerts("plan_code-123", "wallet_code-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createPlanWalletAlert" => {
                let input: models::CatalogWalletAlertCreate =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_wallet_alerts("plan_code-123", "wallet_code-123")
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findPlanWalletAlert" => serde_json::to_value(
                client
                    .plan_wallet_alerts("plan_code-123", "wallet_code-123")
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updatePlanWalletAlert" => {
                let input: models::CatalogWalletAlertUpdate =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_wallet_alerts("plan_code-123", "wallet_code-123")
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchPlanWalletAlert" => {
                let input: models::CatalogWalletAlertUpdate =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_wallet_alerts("plan_code-123", "wallet_code-123")
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyPlanWalletAlert" => serde_json::to_value(
                client
                    .plan_wallet_alerts("plan_code-123", "wallet_code-123")
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllContractWalletAlerts" => serde_json::to_value(
                client
                    .contract_wallet_alerts("contract_external_id-123", "wallet_code-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createContractWalletAlert" => {
                let input: models::CatalogWalletAlertCreate =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_wallet_alerts("contract_external_id-123", "wallet_code-123")
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findContractWalletAlert" => serde_json::to_value(
                client
                    .contract_wallet_alerts("contract_external_id-123", "wallet_code-123")
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateContractWalletAlert" => {
                let input: models::CatalogWalletAlertUpdate =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_wallet_alerts("contract_external_id-123", "wallet_code-123")
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchContractWalletAlert" => {
                let input: models::CatalogWalletAlertUpdate =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_wallet_alerts("contract_external_id-123", "wallet_code-123")
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyContractWalletAlert" => serde_json::to_value(
                client
                    .contract_wallet_alerts("contract_external_id-123", "wallet_code-123")
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllContractAlerts" => serde_json::to_value(
                client
                    .contract_alerts("contract_external_id-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createContractAlert" => {
                let input: models::ContractAlertCreate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_alerts("contract_external_id-123")
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findContractAlert" => serde_json::to_value(
                client
                    .contract_alerts("contract_external_id-123")
                    .get("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateContractAlert" => {
                let input: models::ContractAlertUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_alerts("contract_external_id-123")
                        .update(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchContractAlert" => {
                let input: models::ContractAlertUpdate = serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_alerts("contract_external_id-123")
                        .patch(&input, "code-123", Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyContractAlert" => serde_json::to_value(
                client
                    .contract_alerts("contract_external_id-123")
                    .delete("code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllPlanEntitlements" => serde_json::to_value(
                client
                    .plan_entitlements("plan_code-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createPlanEntitlement" => {
                let input: models::EntitlementCreateInputEntitlement =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_entitlements("plan_code-123")
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findPlanEntitlement" => serde_json::to_value(
                client
                    .plan_entitlements("plan_code-123")
                    .get("feature_code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "destroyPlanEntitlement" => serde_json::to_value(
                client
                    .plan_entitlements("plan_code-123")
                    .delete("feature_code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updatePlanEntitlementValue" => {
                let input: models::PlanEntitlementValueInput =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_entitlements("plan_code-123")
                        .update_value(
                            &input,
                            "feature_code-123",
                            "privilege_code-123",
                            Some(&query),
                        )
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchPlanEntitlementValue" => {
                let input: models::PlanEntitlementValueInput =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .plan_entitlements("plan_code-123")
                        .patch_value(
                            &input,
                            "feature_code-123",
                            "privilege_code-123",
                            Some(&query),
                        )
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyPlanEntitlementValue" => serde_json::to_value(
                client
                    .plan_entitlements("plan_code-123")
                    .delete_value("feature_code-123", "privilege_code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "findAllContractEntitlements" => serde_json::to_value(
                client
                    .contract_entitlements("contract_external_id-123")
                    .get_all(Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "createContractEntitlement" => {
                let input: models::EntitlementCreateInputEntitlement =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_entitlements("contract_external_id-123")
                        .create(&input, Some(&query))
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "findContractEntitlement" => serde_json::to_value(
                client
                    .contract_entitlements("contract_external_id-123")
                    .get("feature_code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "destroyContractEntitlement" => serde_json::to_value(
                client
                    .contract_entitlements("contract_external_id-123")
                    .delete("feature_code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            "updateContractEntitlementValue" => {
                let input: models::ContractEntitlementValueInput =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_entitlements("contract_external_id-123")
                        .update_value(
                            &input,
                            "feature_code-123",
                            "privilege_code-123",
                            Some(&query),
                        )
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "patchContractEntitlementValue" => {
                let input: models::ContractEntitlementValueInput =
                    serde_json::from_value(input).unwrap();
                serde_json::to_value(
                    client
                        .contract_entitlements("contract_external_id-123")
                        .patch_value(
                            &input,
                            "feature_code-123",
                            "privilege_code-123",
                            Some(&query),
                        )
                        .await
                        .unwrap(),
                )
                .unwrap()
            }
            "destroyContractEntitlementValue" => serde_json::to_value(
                client
                    .contract_entitlements("contract_external_id-123")
                    .delete_value("feature_code-123", "privilege_code-123", Some(&query))
                    .await
                    .unwrap(),
            )
            .unwrap(),
            _ => panic!("missing operation {id}"),
        };
        let expected = operation["response_root"]
            .as_str()
            .map(|root| response[root].clone())
            .unwrap_or(response);
        assert_eq!(normalize(actual), normalize(expected), "{id}");
        mock.assert_async().await;
    }
}

fn normalize(value: Value) -> Value {
    match value {
        Value::Number(number) => Value::from(number.as_f64().unwrap()),
        Value::Array(values) => Value::Array(values.into_iter().map(normalize).collect()),
        Value::Object(values) => Value::Object(
            values
                .into_iter()
                .map(|(key, value)| (key, normalize(value)))
                .collect(),
        ),
        other => other,
    }
}
