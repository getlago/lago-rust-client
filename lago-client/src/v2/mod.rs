//! Native API v2 operations. The existing top-level client continues to use API v1.

mod client;
pub use client::Client;
pub use lago_types::v2::error::{Error, HttpError, Result};
pub use lago_types::v2::{OPENAPI_REVISION, Optional, models};

/// Query filters and relationship expansions supported by an operation.
pub type Query = std::collections::BTreeMap<String, serde_json::Value>;

fn body<T: serde::Serialize + ?Sized>(root: &str, input: &T) -> Result<serde_json::Value> {
    let mut body = serde_json::Map::new();
    body.insert(root.into(), serde_json::to_value(input)?);
    Ok(serde_json::Value::Object(body))
}

mod tax;
pub use tax::Tax;
mod product_category;
pub use product_category::ProductCategory;
mod product;
pub use product::Product;
mod product_filter;
pub use product_filter::ProductFilter;
mod rate_card;
pub use rate_card::RateCard;
mod rate_card_rate;
pub use rate_card_rate::RateCardRate;
mod catalog_plan;
pub use catalog_plan::CatalogPlan;
mod plan_applied_rate_card;
pub use plan_applied_rate_card::PlanAppliedRateCard;
mod plan_rate_phase;
pub use plan_rate_phase::PlanRatePhase;
mod contract_applied_rate_card;
pub use contract_applied_rate_card::ContractAppliedRateCard;
mod contract_rate_phase;
pub use contract_rate_phase::ContractRatePhase;
mod contract;
pub use contract::Contract;
mod invoice;
pub use invoice::Invoice;
mod fee;
pub use fee::Fee;
mod payment;
pub use payment::Payment;
mod payment_request;
pub use payment_request::PaymentRequest;
mod payment_receipt;
pub use payment_receipt::PaymentReceipt;
mod credit_note;
pub use credit_note::CreditNote;
mod customer;
pub use customer::Customer;
mod organization;
pub use organization::Organization;
mod billing_entity;
pub use billing_entity::BillingEntity;
mod billable_metric;
pub use billable_metric::BillableMetric;
mod event;
pub use event::Event;
mod activity_log;
pub use activity_log::ActivityLog;
mod api_log;
pub use api_log::ApiLog;
mod security_log;
pub use security_log::SecurityLog;
mod webhook_endpoint;
pub use webhook_endpoint::WebhookEndpoint;
mod feature;
pub use feature::Feature;
mod feature_privilege;
pub use feature_privilege::FeaturePrivilege;
mod plan_wallet;
pub use plan_wallet::PlanWallet;
mod contract_wallet;
pub use contract_wallet::ContractWallet;
mod contract_wallet_transaction;
pub use contract_wallet_transaction::ContractWalletTransaction;
mod plan_wallet_alert;
pub use plan_wallet_alert::PlanWalletAlert;
mod contract_wallet_alert;
pub use contract_wallet_alert::ContractWalletAlert;
mod contract_alert;
pub use contract_alert::ContractAlert;
mod plan_entitlement;
pub use plan_entitlement::PlanEntitlement;
mod contract_entitlement;
pub use contract_entitlement::ContractEntitlement;
impl Client {
    pub fn taxes(&self) -> Tax<'_> {
        Tax { client: self }
    }
    pub fn product_categories(&self) -> ProductCategory<'_> {
        ProductCategory { client: self }
    }
    pub fn products(&self) -> Product<'_> {
        Product { client: self }
    }
    pub fn product_filters(&self, product_code: &str) -> ProductFilter<'_> {
        ProductFilter {
            client: self,
            product_code: product_code.into(),
        }
    }
    pub fn rate_cards(&self) -> RateCard<'_> {
        RateCard { client: self }
    }
    pub fn rate_card_rates(&self, rate_card_code: &str) -> RateCardRate<'_> {
        RateCardRate {
            client: self,
            rate_card_code: rate_card_code.into(),
        }
    }
    pub fn plans(&self) -> CatalogPlan<'_> {
        CatalogPlan { client: self }
    }
    pub fn plan_applied_rate_cards(&self, plan_code: &str) -> PlanAppliedRateCard<'_> {
        PlanAppliedRateCard {
            client: self,
            plan_code: plan_code.into(),
        }
    }
    pub fn plan_rate_phases(
        &self,
        plan_code: &str,
        applied_rate_card_code: &str,
    ) -> PlanRatePhase<'_> {
        PlanRatePhase {
            client: self,
            plan_code: plan_code.into(),
            applied_rate_card_code: applied_rate_card_code.into(),
        }
    }
    pub fn contract_applied_rate_cards(
        &self,
        contract_external_id: &str,
    ) -> ContractAppliedRateCard<'_> {
        ContractAppliedRateCard {
            client: self,
            contract_external_id: contract_external_id.into(),
        }
    }
    pub fn contract_rate_phases(
        &self,
        contract_external_id: &str,
        applied_rate_card_code: &str,
    ) -> ContractRatePhase<'_> {
        ContractRatePhase {
            client: self,
            contract_external_id: contract_external_id.into(),
            applied_rate_card_code: applied_rate_card_code.into(),
        }
    }
    pub fn contracts(&self) -> Contract<'_> {
        Contract { client: self }
    }
    pub fn invoices(&self) -> Invoice<'_> {
        Invoice { client: self }
    }
    pub fn fees(&self) -> Fee<'_> {
        Fee { client: self }
    }
    pub fn payments(&self) -> Payment<'_> {
        Payment { client: self }
    }
    pub fn payment_requests(&self) -> PaymentRequest<'_> {
        PaymentRequest { client: self }
    }
    pub fn payment_receipts(&self) -> PaymentReceipt<'_> {
        PaymentReceipt { client: self }
    }
    pub fn credit_notes(&self) -> CreditNote<'_> {
        CreditNote { client: self }
    }
    pub fn customers(&self) -> Customer<'_> {
        Customer { client: self }
    }
    pub fn organizations(&self) -> Organization<'_> {
        Organization { client: self }
    }
    pub fn billing_entities(&self) -> BillingEntity<'_> {
        BillingEntity { client: self }
    }
    pub fn billable_metrics(&self) -> BillableMetric<'_> {
        BillableMetric { client: self }
    }
    pub fn events(&self) -> Event<'_> {
        Event { client: self }
    }
    pub fn activity_logs(&self) -> ActivityLog<'_> {
        ActivityLog { client: self }
    }
    pub fn api_logs(&self) -> ApiLog<'_> {
        ApiLog { client: self }
    }
    pub fn security_logs(&self) -> SecurityLog<'_> {
        SecurityLog { client: self }
    }
    pub fn webhook_endpoints(&self) -> WebhookEndpoint<'_> {
        WebhookEndpoint { client: self }
    }
    pub fn features(&self) -> Feature<'_> {
        Feature { client: self }
    }
    pub fn feature_privileges(&self, feature_code: &str) -> FeaturePrivilege<'_> {
        FeaturePrivilege {
            client: self,
            feature_code: feature_code.into(),
        }
    }
    pub fn plan_wallets(&self, plan_code: &str) -> PlanWallet<'_> {
        PlanWallet {
            client: self,
            plan_code: plan_code.into(),
        }
    }
    pub fn contract_wallets(&self, contract_external_id: &str) -> ContractWallet<'_> {
        ContractWallet {
            client: self,
            contract_external_id: contract_external_id.into(),
        }
    }
    pub fn contract_wallet_transactions(
        &self,
        contract_external_id: &str,
        wallet_code: &str,
    ) -> ContractWalletTransaction<'_> {
        ContractWalletTransaction {
            client: self,
            contract_external_id: contract_external_id.into(),
            wallet_code: wallet_code.into(),
        }
    }
    pub fn plan_wallet_alerts(&self, plan_code: &str, wallet_code: &str) -> PlanWalletAlert<'_> {
        PlanWalletAlert {
            client: self,
            plan_code: plan_code.into(),
            wallet_code: wallet_code.into(),
        }
    }
    pub fn contract_wallet_alerts(
        &self,
        contract_external_id: &str,
        wallet_code: &str,
    ) -> ContractWalletAlert<'_> {
        ContractWalletAlert {
            client: self,
            contract_external_id: contract_external_id.into(),
            wallet_code: wallet_code.into(),
        }
    }
    pub fn contract_alerts(&self, contract_external_id: &str) -> ContractAlert<'_> {
        ContractAlert {
            client: self,
            contract_external_id: contract_external_id.into(),
        }
    }
    pub fn plan_entitlements(&self, plan_code: &str) -> PlanEntitlement<'_> {
        PlanEntitlement {
            client: self,
            plan_code: plan_code.into(),
        }
    }
    pub fn contract_entitlements(&self, contract_external_id: &str) -> ContractEntitlement<'_> {
        ContractEntitlement {
            client: self,
            contract_external_id: contract_external_id.into(),
        }
    }
    pub fn catalog_plans(&self) -> CatalogPlan<'_> {
        self.plans()
    }
}
