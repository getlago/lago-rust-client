# API v2 (beta)

The client covers all 214 operations in [OpenAPI revision 7991669](https://github.com/getlago/lago-openapi/blob/7991669dbcb1b97b6fa841b1e8114efe97d0a9b3/openapi-v2.yaml).
The plan and contract entitlement operations follow the current spec, which replaced the bulk entitlement updates with one call per feature and per privilege value. The v2 types cover all 243 schemas. The existing top-level `LagoClient` continues to use API v1.

## Configure the client

```rust
use lago_client::{Config, Credentials, Region, v2::Client};

let client = Client::new(
    Config::builder()
        .credentials(Credentials::new("your-api-key"))
        .region(Region::Us)
        .build(),
);
```

Use `Region::Eu` for the EU cluster. For a self-hosted instance, use
`Region::Custom("http://localhost:3000".into())`. Custom endpoints retain path prefixes.
The client appends `/api/v2`; an existing `/api/v1` or `/api/v2` suffix is replaced.
Event ingestion uses the configured endpoint.

`Client::from_env()` uses the existing environment-based configuration. Timeouts, credentials,
retry configuration, and rate-limit callbacks use the existing `Config` API.

## Inputs and responses

```rust
use lago_client::v2::{Optional, models};

let input = models::ContractCreate {
    external_id: "contract-123".into(),
    external_customer_id: "customer-123".into(),
    code: "initial".into(),
    status: Optional::Value(models::ContractCreateStatus::Draft),
    started_at: Optional::Value("2027-01-01T00:00:00Z".into()),
    ..Default::default()
};
let contract = client.contracts().create(&input, None).await?;
let contract = client.contracts().get("contract-123", None).await?;
```

Methods accept typed resource attributes and add the request's JSON root key.
For example, `ContractCreate` contains attributes and `ContractCreateInput` is the full request envelope.
Action models such as `RetryInvoicePaymentInput` describe the complete action body.

Optional fields use `Optional::Unset`, `Optional::Null`, or `Optional::Value(value)`.
Unset fields are omitted. Nulls, false, zero, empty strings, and empty collections are sent.
The API validates supplied attributes. Decimal and timestamp strings retain their precision.

Single-resource methods return the resource model. Collection methods retain their response envelope
and pagination metadata. Required nullable response fields use `Option<T>`; optional relationships
use `Optional<T>` so an unexpanded field remains `Optional::Unset`.

## Queries and cursor pagination

Every operation accepts `Option<&Query>` as its last argument. Use `None` when no query is needed.

```rust
use lago_client::v2::Query;
use serde_json::json;

let query = Query::from([
    ("limit".into(), json!(20)),
    ("include_total_count".into(), json!(true)),
    ("currencies".into(), json!(["EUR", "USD"])),
]);
let page = client.customers().get_all(Some(&query)).await?;
if let Some(cursor) = page.meta.next_cursor {
    let next = Query::from([("after".into(), json!(cursor)), ("limit".into(), json!(20))]);
    let next_page = client.customers().get_all(Some(&next)).await?;
}
```

Use either `after` or `before`, with `limit`. Treat cursors as opaque strings. V2 does not use `page` or `per_page`.
Rate and rate-phase lists return complete collections without pagination metadata.
Arrays use repeated bracketed query parameters. Nested objects use bracketed keys such as `metadata[reference]`.
Null query values are omitted; false and empty strings are sent. Use only supported filters and expansions.

## Contract codes, nested resources, and actions

A code is required on contract creation and cannot be changed. Pass `contract_code` when multiple contracts
share the external ID, including canceled and terminated contracts. Otherwise, the selector is optional.
It applies to contract retrieval, updates, termination, publishing, current usage, and nested rate cards and phases.

```rust
let query = Query::from([
    ("contract_code".into(), json!("initial")),
    ("expands".into(), json!(["applied_rate_cards"])),
]);
let contract = client.contracts().publish("contract-123", Some(&query)).await?;
let selector = Query::from([("contract_code".into(), json!("initial"))]);
let cards = client.contract_applied_rate_cards("contract-123").get_all(Some(&selector)).await?;
let phases = client.contract_rate_phases("contract-123", "storage-rates").get_all(Some(&selector)).await?;
```

Pass parent identifiers when obtaining a nested resource, then pass the child identifier to its methods.
Identifiers are encoded as individual URL path segments. Empty identifiers and literal `.` or `..` segments are rejected.
`plans()` and `catalog_plans()` are aliases. Query options also support webhook signing-key expansions.
Methods with empty success bodies return `()`. Download methods return `None` when the file is still being generated (HTTP 202), and `Some(record)` when it is available.

## Errors and retries

```rust
use lago_client::v2::Error;

match client.contracts().get("contract-123", None).await {
    Ok(contract) => println!("{}", contract.external_id),
    Err(Error::Api(response) | Error::RateLimit(response)) => {
        println!("HTTP {}: {}", response.status, response.body);
        if let Some(error) = response.error {
            for detail in error.details {
                println!("{}: {}", detail.field, detail.code);
            }
        }
    }
    Err(error) => return Err(error.into()),
}
```

HTTP errors retain their status, headers, URL, body, and parsed v2 error details.
Rate-limit responses use `Error::RateLimit`. A successful response that cannot be decoded returns `Error::ResponseDecode`, retaining HTTP context and the parsing error. Request serialization errors use `Error::Serialization`.

Retries are off by default, matching the existing configuration. Enable them with `RetryConfig`.
The client retries HTTP 429 for all methods. Transport failures and HTTP 5xx are retried only for GET requests.
The rate-limit reset header takes priority over backoff. Delays are capped at 20 seconds.
The existing rate-limit callback is called after successful responses with rate-limit headers.

## Release order

Merge and publish `lago-types` 0.1.26 first. Then merge and release `lago-client` 0.1.27.
The client dependency includes a local path for workspace builds and a version for crates.io.
Publishing checks require the types release to exist in the registry.
CI runs workspace checks on stacked PRs. The client publish dry run runs when the PR targets `main`, after the types release is available.

## Tests

Run `cargo test --workspace --all-features`. The v2 tests use local mock HTTP servers;
no Lago server or API key is required. They cover every documented operation and all 243 type schemas.

## Features, entitlements, wallets, and alerts

```rust
let feature = client.features().get("analytics", None).await?;
let privileges = client.feature_privileges("analytics").get_all(None).await?;
let input: models::EntitlementCreateInputEntitlement = serde_json::from_value(json!({
    "feature_code": "analytics",
    "values": [{"privilege_code": "seats", "value": 10}]
}))?;
let entitlement = client.plan_entitlements("standard").create(&input, None).await?;
let value: models::PlanEntitlementValueInput = serde_json::from_value(json!({"value": 20}))?;
let entitlement = client.plan_entitlements("standard")
    .update_value(&value, "analytics", "seats", None).await?;
let selector = Query::from([("contract_code".into(), json!("annual"))]);
let wallets = client.contract_wallets("contract-123").get_all(Some(&selector)).await?;
let transactions = client.contract_wallet_transactions("contract-123", "prepaid")
    .get_all(Some(&selector)).await?;
```

Entitlement writes grant one feature (`create`) or set one privilege value (`update_value`, `patch_value`, `delete_value`), and return the entitlement. A contract value of `null` removes the plan value for that contract.
Plan and contract wallets support create, retrieve, update, and delete operations. Wallet transactions are read-only.
Wallet operations require catalog wallets to be enabled for the organization.
Contract alerts and plan/contract wallet alerts have separate resource accessors. Contract usage alerts monitor all contract versions sharing an external identifier; they do not accept `contract_code`.
Privilege and wallet-alert lists return complete collections without cursor metadata. Wallet, transaction, feature, contract-alert, and plan and contract entitlement lists use cursor pagination.

Current usage contains totals for each rate card and a `segments` array with each segment's pricing, units, amount, and timestamps.
Applied contract rate cards accept `billing_scope` (`cycle` or `segment`).
