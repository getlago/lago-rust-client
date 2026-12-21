use lago_client::{Config, Credentials, Region, v2::Client};
use serde_json::{Value, json};

#[tokio::test]
async fn independent_api_responses_parse_without_losing_catalog_data() {
    let mut server = mockito::Server::new_async().await;
    let client = Client::new(
        Config::builder()
            .credentials(Credentials::new("test-key"))
            .region(Region::Custom(server.url()))
            .build(),
    );
    let fixtures = [
        (
            "POST",
            "/api/v2/contracts",
            include_str!("v2/responses/contract.json"),
        ),
        (
            "GET",
            "/api/v2/contracts/contract-123/current_usage",
            include_str!("v2/responses/current_usage.json"),
        ),
        (
            "GET",
            "/api/v2/webhook_endpoints",
            include_str!("v2/responses/webhook_endpoints.json"),
        ),
        (
            "GET",
            "/api/v2/invoices/invoice-1",
            include_str!("v2/responses/credit_purchase_invoice.json"),
        ),
        (
            "GET",
            "/api/v2/contracts/contract-123/entitlements",
            include_str!("v2/responses/contract_entitlements.json"),
        ),
    ];
    for (method, path, body) in fixtures {
        let mock = server
            .mock(method, path)
            .with_body(body)
            .create_async()
            .await;
        let response: Value = serde_json::from_str(body).unwrap();
        let actual = match path {
            "/api/v2/contracts" => serde_json::to_value(client.contracts().create(&serde_json::from_value(json!({"external_id":"contract-123","external_customer_id":"customer-123","code":"annual"})).unwrap(), None).await.unwrap()).unwrap(),
            "/api/v2/contracts/contract-123/current_usage" => serde_json::to_value(client.contracts().current_usage("contract-123", None).await.unwrap()).unwrap(),
            "/api/v2/webhook_endpoints" => serde_json::to_value(client.webhook_endpoints().get_all(None).await.unwrap()).unwrap(),
            "/api/v2/contracts/contract-123/entitlements" => serde_json::to_value(client.contract_entitlements("contract-123").get_all(None).await.unwrap()).unwrap(),
            _ => serde_json::to_value(client.invoices().get("invoice-1", None).await.unwrap()).unwrap(),
        };
        let expected = match path {
            "/api/v2/contracts" => &response["contract"],
            "/api/v2/contracts/contract-123/current_usage" => &response["current_usage"],
            "/api/v2/webhook_endpoints" | "/api/v2/contracts/contract-123/entitlements" => {
                &response
            }
            _ => &response["invoice"],
        };
        assert_eq!(&actual, expected);
        mock.assert_async().await;
    }
}
