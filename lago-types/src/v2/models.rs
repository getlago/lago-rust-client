// Types from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.

use super::Optional;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TaxCreate {
    pub name: String,
    pub code: String,
    pub rate: TaxCreateRate,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TaxCreateRate {
    Variant1(f64),
    Variant2(String),
}
impl Default for TaxCreateRate {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TaxUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate: Optional<TaxUpdateRate>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TaxUpdateRate {
    Variant1(f64),
    Variant2(String),
}
impl Default for TaxUpdateRate {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductCategoryCreate {
    pub name: String,
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductCategoryUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductCreate {
    pub name: String,
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
    pub product_type: ProductCreateProductType,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub product_category_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billable_metric_code: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ProductCreateProductType {
    #[default]
    #[serde(rename = "metered")]
    Metered,
    #[serde(rename = "fixed")]
    Fixed,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub product_category_code: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductFilterCreate {
    pub name: String,
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
    pub values: Vec<ProductFilterValueInput>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductFilterUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub values: Optional<Vec<ProductFilterValueInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardCreate {
    pub name: String,
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    pub currency: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_timing: Optional<RateCardCreateBillingTiming>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub proration: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub display_on_invoice: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub regroup_paid_fees: Optional<RateCardCreateRegroupPaidFees>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applied_pricing_unit_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
    pub product_code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub product_filter_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rates: Optional<Vec<RateCardCreateRatesItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardCreateBillingTiming {
    #[default]
    #[serde(rename = "arrears")]
    Arrears,
    #[serde(rename = "advance")]
    Advance,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardCreateRegroupPaidFees {
    #[default]
    #[serde(rename = "invoice")]
    Invoice,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardCreateRatesItem {
    pub code: String,
    pub effective_from: String,
    pub rate_model: RateCardCreateRatesItemRateModel,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_properties: Optional<Box<RatePropertiesInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub min_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_count: Optional<i64>,
    pub billing_interval_unit: RateCardCreateRatesItemBillingIntervalUnit,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applied_pricing_unit_conversion_rate: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardCreateRatesItemRateModel {
    #[default]
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "graduated")]
    Graduated,
    #[serde(rename = "package")]
    Package,
    #[serde(rename = "percentage")]
    Percentage,
    #[serde(rename = "volume")]
    Volume,
    #[serde(rename = "graduated_percentage")]
    GraduatedPercentage,
    #[serde(rename = "custom")]
    Custom,
    #[serde(rename = "dynamic")]
    Dynamic,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardCreateRatesItemBillingIntervalUnit {
    #[default]
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "week")]
    Week,
    #[serde(rename = "month")]
    Month,
    #[serde(rename = "year")]
    Year,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub currency: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_timing: Optional<RateCardUpdateBillingTiming>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub proration: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub display_on_invoice: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub regroup_paid_fees: Optional<RateCardUpdateRegroupPaidFees>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applied_pricing_unit_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardUpdateBillingTiming {
    #[default]
    #[serde(rename = "arrears")]
    Arrears,
    #[serde(rename = "advance")]
    Advance,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardUpdateRegroupPaidFees {
    #[default]
    #[serde(rename = "invoice")]
    Invoice,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardRateCreate {
    pub code: String,
    pub effective_from: String,
    pub rate_model: RateCardRateCreateRateModel,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_properties: Optional<Box<RatePropertiesInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub min_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_count: Optional<i64>,
    pub billing_interval_unit: RateCardRateCreateBillingIntervalUnit,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applied_pricing_unit_conversion_rate: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardRateCreateRateModel {
    #[default]
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "graduated")]
    Graduated,
    #[serde(rename = "package")]
    Package,
    #[serde(rename = "percentage")]
    Percentage,
    #[serde(rename = "volume")]
    Volume,
    #[serde(rename = "graduated_percentage")]
    GraduatedPercentage,
    #[serde(rename = "custom")]
    Custom,
    #[serde(rename = "dynamic")]
    Dynamic,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardRateCreateBillingIntervalUnit {
    #[default]
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "week")]
    Week,
    #[serde(rename = "month")]
    Month,
    #[serde(rename = "year")]
    Year,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardRateUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub effective_from: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_model: Optional<RateCardRateUpdateRateModel>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_properties: Optional<Box<RatePropertiesInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub min_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_count: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_unit: Optional<RateCardRateUpdateBillingIntervalUnit>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applied_pricing_unit_conversion_rate: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardRateUpdateRateModel {
    #[default]
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "graduated")]
    Graduated,
    #[serde(rename = "package")]
    Package,
    #[serde(rename = "percentage")]
    Percentage,
    #[serde(rename = "volume")]
    Volume,
    #[serde(rename = "graduated_percentage")]
    GraduatedPercentage,
    #[serde(rename = "custom")]
    Custom,
    #[serde(rename = "dynamic")]
    Dynamic,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardRateUpdateBillingIntervalUnit {
    #[default]
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "week")]
    Week,
    #[serde(rename = "month")]
    Month,
    #[serde(rename = "year")]
    Year,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogPlanCreate {
    pub name: String,
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
    pub currency: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogPlanUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub currency: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanAppliedRateCardCreate {
    pub rate_card_code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub units: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_phases: Optional<Vec<PlanAppliedRateCardCreateRatePhasesItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanAppliedRateCardCreateRatePhasesItem {
    pub code: String,
    pub position: i64,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_cycle_count: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_override: Optional<Box<RateOverrideInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanAppliedRateCardUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub units: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RatePhaseCreate {
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub position: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_cycle_count: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_override: Optional<Box<RateOverrideInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RatePhaseUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub position: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_cycle_count: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_override: Optional<Box<RateOverrideInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAppliedRateCardCreate {
    pub rate_card_code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub units: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_phases: Optional<Vec<ContractAppliedRateCardCreateRatePhasesItem>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_anchor_date: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_scope: Optional<ContractAppliedRateCardCreateBillingScope>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAppliedRateCardCreateRatePhasesItem {
    pub code: String,
    pub position: i64,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_cycle_count: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_override: Optional<Box<RateOverrideInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractAppliedRateCardCreateBillingScope {
    #[default]
    #[serde(rename = "cycle")]
    Cycle,
    #[serde(rename = "segment")]
    Segment,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAppliedRateCardUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub units: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_anchor_date: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_scope: Optional<ContractAppliedRateCardUpdateBillingScope>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractAppliedRateCardUpdateBillingScope {
    #[default]
    #[serde(rename = "cycle")]
    Cycle,
    #[serde(rename = "segment")]
    Segment,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractCreate {
    pub external_id: String,
    pub code: String,
    pub external_customer_id: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub plan_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub status: Optional<ContractCreateStatus>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_anchor_date: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub started_at: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub ended_at: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub consolidate_invoice: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub purchase_order_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_custom_section: Optional<ContractCreateInvoiceCustomSection>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractCreateStatus {
    #[default]
    #[serde(rename = "draft")]
    Draft,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractCreateInvoiceCustomSection {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub skip_invoice_custom_sections: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_custom_section_codes: Optional<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub status: Optional<ContractUpdateStatus>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub plan_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_anchor_date: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub started_at: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub ended_at: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub consolidate_invoice: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub purchase_order_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_custom_section: Optional<ContractUpdateInvoiceCustomSection>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractUpdateStatus {
    #[default]
    #[serde(rename = "draft")]
    Draft,
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "active")]
    Active,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractUpdateInvoiceCustomSection {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub skip_invoice_custom_sections: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_custom_section_codes: Optional<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvoiceUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_status: Optional<InvoiceUpdatePaymentStatus>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum InvoiceUpdatePaymentStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeeUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_status: Optional<FeeUpdatePaymentStatus>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum FeeUpdatePaymentStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "refunded")]
    Refunded,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentCreate {
    pub invoice_id: String,
    pub amount_cents: i64,
    pub reference: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub paid_at: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentRequestCreate {
    pub external_customer_id: String,
    pub lago_invoice_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub email: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_method: Optional<Box<PaymentMethodSelectionInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreditNoteCreate {
    pub invoice_id: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub reason: Optional<CreditNoteCreateReason>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub credit_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub refund_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub offset_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<BTreeMap<String, Option<String>>>,
    pub items: Vec<CreditNoteItemInput>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CreditNoteCreateReason {
    #[default]
    #[serde(rename = "duplicated_charge")]
    DuplicatedCharge,
    #[serde(rename = "product_unsatisfactory")]
    ProductUnsatisfactory,
    #[serde(rename = "order_change")]
    OrderChange,
    #[serde(rename = "order_cancellation")]
    OrderCancellation,
    #[serde(rename = "fraudulent_charge")]
    FraudulentCharge,
    #[serde(rename = "other")]
    Other,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreditNoteUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub refund_status: Optional<CreditNoteUpdateRefundStatus>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<BTreeMap<String, Option<String>>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CreditNoteUpdateRefundStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreditNoteEstimate {
    pub invoice_id: String,
    pub items: Vec<CreditNoteItemInput>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerCreate {
    pub external_id: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub firstname: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub lastname: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub customer_type: Optional<CustomerCreateCustomerType>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub account_type: Optional<CustomerCreateAccountType>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub email: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub phone: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub url: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub logo_url: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub address_line1: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub address_line2: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub city: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub state: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub zipcode: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub country: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub legal_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub legal_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_identification_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub currency: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub timezone: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub finalize_zero_amount_invoice: Optional<CustomerCreateFinalizeZeroAmountInvoice>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub skip_invoice_custom_sections: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub external_salesforce_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_entity_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_grace_period: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_provider: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_provider_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub provider_customer_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub provider_payment_methods: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub document_locale: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub periodic_invoice_issuing_date_anchor:
        Optional<CustomerCreatePeriodicInvoiceIssuingDateAnchor>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub periodic_invoice_issuing_date_adjustment:
        Optional<CustomerCreatePeriodicInvoiceIssuingDateAdjustment>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub sync: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub sync_with_provider: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub shipping_address: Optional<Box<ShippingAddressInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_custom_section_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<Vec<CustomerCreateMetadataItem>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub integration_customers: Optional<Vec<CustomerCreateIntegrationCustomersItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerCreateCustomerType {
    #[default]
    #[serde(rename = "company")]
    Company,
    #[serde(rename = "individual")]
    Individual,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerCreateAccountType {
    #[default]
    #[serde(rename = "customer")]
    Customer,
    #[serde(rename = "partner")]
    Partner,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerCreateFinalizeZeroAmountInvoice {
    #[default]
    #[serde(rename = "inherit")]
    Inherit,
    #[serde(rename = "skip")]
    Skip,
    #[serde(rename = "finalize")]
    Finalize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerCreatePeriodicInvoiceIssuingDateAnchor {
    #[default]
    #[serde(rename = "current_period_end")]
    CurrentPeriodEnd,
    #[serde(rename = "next_period_start")]
    NextPeriodStart,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerCreatePeriodicInvoiceIssuingDateAdjustment {
    #[default]
    #[serde(rename = "keep_anchor")]
    KeepAnchor,
    #[serde(rename = "align_with_finalization_date")]
    AlignWithFinalizationDate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerCreateMetadataItemVariant0 {
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CustomerCreateMetadataItem {
    Variant1(CustomerCreateMetadataItemVariant0),
    Variant2(serde_json::Value),
}
impl Default for CustomerCreateMetadataItem {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerCreateIntegrationCustomersItem {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub external_customer_id: Optional<String>,
    pub integration_type: CustomerCreateIntegrationCustomersItemIntegrationType,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub integration_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub subsidiary_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub sync_with_provider: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub targeted_object: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerCreateIntegrationCustomersItemIntegrationType {
    #[default]
    #[serde(rename = "netsuite")]
    Netsuite,
    #[serde(rename = "okta")]
    Okta,
    #[serde(rename = "anrok")]
    Anrok,
    #[serde(rename = "avalara")]
    Avalara,
    #[serde(rename = "xero")]
    Xero,
    #[serde(rename = "quickbooks")]
    Quickbooks,
    #[serde(rename = "hubspot")]
    Hubspot,
    #[serde(rename = "salesforce")]
    Salesforce,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub external_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub firstname: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub lastname: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub customer_type: Optional<CustomerUpdateCustomerType>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub account_type: Optional<CustomerUpdateAccountType>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub email: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub phone: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub url: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub logo_url: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub address_line1: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub address_line2: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub city: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub state: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub zipcode: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub country: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub legal_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub legal_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_identification_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub currency: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub timezone: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub finalize_zero_amount_invoice: Optional<CustomerUpdateFinalizeZeroAmountInvoice>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub skip_invoice_custom_sections: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub external_salesforce_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_entity_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_grace_period: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_provider: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_provider_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub provider_customer_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub provider_payment_methods: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub document_locale: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub periodic_invoice_issuing_date_anchor:
        Optional<CustomerUpdatePeriodicInvoiceIssuingDateAnchor>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub periodic_invoice_issuing_date_adjustment:
        Optional<CustomerUpdatePeriodicInvoiceIssuingDateAdjustment>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub sync: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub sync_with_provider: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub shipping_address: Optional<Box<ShippingAddressInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_custom_section_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<Vec<CustomerUpdateMetadataItem>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub integration_customers: Optional<Vec<CustomerUpdateIntegrationCustomersItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerUpdateCustomerType {
    #[default]
    #[serde(rename = "company")]
    Company,
    #[serde(rename = "individual")]
    Individual,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerUpdateAccountType {
    #[default]
    #[serde(rename = "customer")]
    Customer,
    #[serde(rename = "partner")]
    Partner,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerUpdateFinalizeZeroAmountInvoice {
    #[default]
    #[serde(rename = "inherit")]
    Inherit,
    #[serde(rename = "skip")]
    Skip,
    #[serde(rename = "finalize")]
    Finalize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerUpdatePeriodicInvoiceIssuingDateAnchor {
    #[default]
    #[serde(rename = "current_period_end")]
    CurrentPeriodEnd,
    #[serde(rename = "next_period_start")]
    NextPeriodStart,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerUpdatePeriodicInvoiceIssuingDateAdjustment {
    #[default]
    #[serde(rename = "keep_anchor")]
    KeepAnchor,
    #[serde(rename = "align_with_finalization_date")]
    AlignWithFinalizationDate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerUpdateMetadataItemVariant0 {
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CustomerUpdateMetadataItem {
    Variant1(CustomerUpdateMetadataItemVariant0),
    Variant2(serde_json::Value),
}
impl Default for CustomerUpdateMetadataItem {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerUpdateIntegrationCustomersItem {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub external_customer_id: Optional<String>,
    pub integration_type: CustomerUpdateIntegrationCustomersItemIntegrationType,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub integration_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub subsidiary_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub sync_with_provider: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub targeted_object: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerUpdateIntegrationCustomersItemIntegrationType {
    #[default]
    #[serde(rename = "netsuite")]
    Netsuite,
    #[serde(rename = "okta")]
    Okta,
    #[serde(rename = "anrok")]
    Anrok,
    #[serde(rename = "avalara")]
    Avalara,
    #[serde(rename = "xero")]
    Xero,
    #[serde(rename = "quickbooks")]
    Quickbooks,
    #[serde(rename = "hubspot")]
    Hubspot,
    #[serde(rename = "salesforce")]
    Salesforce,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OrganizationUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub email: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub slug: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillingEntityCreate {
    pub code: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub default_currency: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub country: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub address_line1: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub address_line2: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub phone: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub city: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub state: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub zipcode: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub einvoicing: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub email: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub legal_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub legal_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub timezone: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub email_settings: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub document_numbering: Optional<BillingEntityCreateDocumentNumbering>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub document_number_prefix: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_identification_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub finalize_zero_amount_invoice: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_footer: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_grace_period: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub document_locale: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub eu_tax_management: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub periodic_invoice_issuing_date_anchor:
        Optional<BillingEntityCreatePeriodicInvoiceIssuingDateAnchor>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub periodic_invoice_issuing_date_adjustment:
        Optional<BillingEntityCreatePeriodicInvoiceIssuingDateAdjustment>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub logo: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_custom_section_codes: Optional<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillingEntityCreateDocumentNumbering {
    #[default]
    #[serde(rename = "per_customer")]
    PerCustomer,
    #[serde(rename = "per_billing_entity")]
    PerBillingEntity,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillingEntityCreatePeriodicInvoiceIssuingDateAnchor {
    #[default]
    #[serde(rename = "current_period_end")]
    CurrentPeriodEnd,
    #[serde(rename = "next_period_start")]
    NextPeriodStart,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillingEntityCreatePeriodicInvoiceIssuingDateAdjustment {
    #[default]
    #[serde(rename = "keep_anchor")]
    KeepAnchor,
    #[serde(rename = "align_with_finalization_date")]
    AlignWithFinalizationDate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillingEntityUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub default_currency: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub country: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub address_line1: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub address_line2: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub phone: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub city: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub state: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub zipcode: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub einvoicing: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub email: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub legal_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub legal_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub timezone: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub email_settings: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub document_numbering: Optional<BillingEntityUpdateDocumentNumbering>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub document_number_prefix: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_identification_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub finalize_zero_amount_invoice: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_footer: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_grace_period: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub document_locale: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub eu_tax_management: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub periodic_invoice_issuing_date_anchor:
        Optional<BillingEntityUpdatePeriodicInvoiceIssuingDateAnchor>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub periodic_invoice_issuing_date_adjustment:
        Optional<BillingEntityUpdatePeriodicInvoiceIssuingDateAdjustment>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub logo: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_custom_section_codes: Optional<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillingEntityUpdateDocumentNumbering {
    #[default]
    #[serde(rename = "per_customer")]
    PerCustomer,
    #[serde(rename = "per_billing_entity")]
    PerBillingEntity,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillingEntityUpdatePeriodicInvoiceIssuingDateAnchor {
    #[default]
    #[serde(rename = "current_period_end")]
    CurrentPeriodEnd,
    #[serde(rename = "next_period_start")]
    NextPeriodStart,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillingEntityUpdatePeriodicInvoiceIssuingDateAdjustment {
    #[default]
    #[serde(rename = "keep_anchor")]
    KeepAnchor,
    #[serde(rename = "align_with_finalization_date")]
    AlignWithFinalizationDate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillableMetricCreate {
    pub name: String,
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub field_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub expression: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rounding_precision: Optional<i64>,
    pub aggregation_type: BillableMetricCreateAggregationType,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub weighted_interval: Optional<BillableMetricCreateWeightedInterval>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub recurring: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rounding_function: Optional<BillableMetricCreateRoundingFunction>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub filters: Optional<Vec<BillableMetricCreateFiltersItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricCreateAggregationType {
    #[default]
    #[serde(rename = "count_agg")]
    CountAgg,
    #[serde(rename = "sum_agg")]
    SumAgg,
    #[serde(rename = "max_agg")]
    MaxAgg,
    #[serde(rename = "unique_count_agg")]
    UniqueCountAgg,
    #[serde(rename = "weighted_sum_agg")]
    WeightedSumAgg,
    #[serde(rename = "latest_agg")]
    LatestAgg,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricCreateWeightedInterval {
    #[default]
    #[serde(rename = "seconds")]
    Seconds,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricCreateRoundingFunction {
    #[default]
    #[serde(rename = "ceil")]
    Ceil,
    #[serde(rename = "floor")]
    Floor,
    #[serde(rename = "round")]
    Round,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillableMetricCreateFiltersItem {
    pub key: String,
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillableMetricUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub field_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub expression: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rounding_precision: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub aggregation_type: Optional<BillableMetricUpdateAggregationType>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub weighted_interval: Optional<BillableMetricUpdateWeightedInterval>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub recurring: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rounding_function: Optional<BillableMetricUpdateRoundingFunction>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub filters: Optional<Vec<BillableMetricUpdateFiltersItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricUpdateAggregationType {
    #[default]
    #[serde(rename = "count_agg")]
    CountAgg,
    #[serde(rename = "sum_agg")]
    SumAgg,
    #[serde(rename = "max_agg")]
    MaxAgg,
    #[serde(rename = "unique_count_agg")]
    UniqueCountAgg,
    #[serde(rename = "weighted_sum_agg")]
    WeightedSumAgg,
    #[serde(rename = "latest_agg")]
    LatestAgg,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricUpdateWeightedInterval {
    #[default]
    #[serde(rename = "seconds")]
    Seconds,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricUpdateRoundingFunction {
    #[default]
    #[serde(rename = "ceil")]
    Ceil,
    #[serde(rename = "floor")]
    Floor,
    #[serde(rename = "round")]
    Round,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillableMetricUpdateFiltersItem {
    pub key: String,
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EventCreate {
    pub transaction_id: String,
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub external_contract_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub timestamp: Optional<EventCreateTimestamp>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub precise_total_amount_cents: Optional<EventCreatePreciseTotalAmountCents>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub properties: Optional<BTreeMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EventCreateTimestamp {
    Variant1(f64),
    Variant2(String),
}
impl Default for EventCreateTimestamp {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EventCreatePreciseTotalAmountCents {
    Variant1(f64),
    Variant2(String),
}
impl Default for EventCreatePreciseTotalAmountCents {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookEndpointCreate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    pub webhook_url: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub signature_algo: Optional<WebhookEndpointCreateSignatureAlgo>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub event_types: Optional<Vec<WebhookEndpointCreateEventTypesItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum WebhookEndpointCreateSignatureAlgo {
    #[default]
    #[serde(rename = "standard_webhooks")]
    StandardWebhooks,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum WebhookEndpointCreateEventTypesItemVariant1 {
    #[default]
    #[serde(rename = "*")]
    Empty,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum WebhookEndpointCreateEventTypesItem {
    Variant1(WebhookEventTypeEnum),
    Variant2(WebhookEndpointCreateEventTypesItemVariant1),
}
impl Default for WebhookEndpointCreateEventTypesItem {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookEndpointUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub webhook_url: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub signature_algo: Optional<WebhookEndpointUpdateSignatureAlgo>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub event_types: Optional<Vec<WebhookEndpointUpdateEventTypesItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum WebhookEndpointUpdateSignatureAlgo {
    #[default]
    #[serde(rename = "standard_webhooks")]
    StandardWebhooks,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum WebhookEndpointUpdateEventTypesItemVariant1 {
    #[default]
    #[serde(rename = "*")]
    Empty,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum WebhookEndpointUpdateEventTypesItem {
    Variant1(WebhookEventTypeEnum),
    Variant2(WebhookEndpointUpdateEventTypesItemVariant1),
}
impl Default for WebhookEndpointUpdateEventTypesItem {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeatureCreate {
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub privileges: Optional<Vec<FeaturePrivilegeBaseInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeatureUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeaturePrivilegeCreate {
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub value_type: Optional<FeaturePrivilegeCreateValueType>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub select_options: Optional<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum FeaturePrivilegeCreateValueType {
    #[default]
    #[serde(rename = "integer")]
    Integer,
    #[serde(rename = "string")]
    String,
    #[serde(rename = "boolean")]
    Boolean,
    #[serde(rename = "select")]
    Select,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeaturePrivilegeUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub select_options: Optional<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanWalletCreate {
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
    pub currency: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_application: Optional<PlanWalletCreateTaxApplication>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub priority: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub top_up_min_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub top_up_max_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applies_to: Optional<Box<CatalogWalletAppliesToInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<BTreeMap<String, Option<String>>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum PlanWalletCreateTaxApplication {
    #[default]
    #[serde(rename = "tax_on_consumption")]
    TaxOnConsumption,
    #[serde(rename = "tax_on_purchase")]
    TaxOnPurchase,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanWalletUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub currency: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_application: Optional<PlanWalletUpdateTaxApplication>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub priority: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub top_up_min_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub top_up_max_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applies_to: Optional<Box<CatalogWalletAppliesToInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<BTreeMap<String, Option<String>>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum PlanWalletUpdateTaxApplication {
    #[default]
    #[serde(rename = "tax_on_consumption")]
    TaxOnConsumption,
    #[serde(rename = "tax_on_purchase")]
    TaxOnPurchase,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractWalletCreate {
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
    pub currency: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_application: Optional<ContractWalletCreateTaxApplication>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub priority: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub top_up_min_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub top_up_max_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applies_to: Optional<Box<CatalogWalletAppliesToInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<BTreeMap<String, Option<String>>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractWalletCreateTaxApplication {
    #[default]
    #[serde(rename = "tax_on_consumption")]
    TaxOnConsumption,
    #[serde(rename = "tax_on_purchase")]
    TaxOnPurchase,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractWalletUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub currency: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_application: Optional<ContractWalletUpdateTaxApplication>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub priority: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub top_up_min_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub top_up_max_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applies_to: Optional<Box<CatalogWalletAppliesToInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<BTreeMap<String, Option<String>>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractWalletUpdateTaxApplication {
    #[default]
    #[serde(rename = "tax_on_consumption")]
    TaxOnConsumption,
    #[serde(rename = "tax_on_purchase")]
    TaxOnPurchase,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletAlertCreate {
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    pub alert_type: CatalogWalletAlertCreateAlertType,
    pub thresholds: Vec<CatalogWalletAlertThresholdInput>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CatalogWalletAlertCreateAlertType {
    #[default]
    #[serde(rename = "balance")]
    Balance,
    #[serde(rename = "ongoing_balance")]
    OngoingBalance,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletAlertUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub thresholds: Optional<Vec<CatalogWalletAlertThresholdInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAlertCreate {
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    pub alert_type: ContractAlertCreateAlertType,
    pub scope: Vec<ContractAlertScopeInput>,
    pub thresholds: Vec<AlertThresholdInput>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractAlertCreateAlertType {
    #[default]
    #[serde(rename = "usage_amount")]
    UsageAmount,
    #[serde(rename = "usage_units")]
    UsageUnits,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAlertUpdate {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub thresholds: Optional<Vec<AlertThresholdInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TaxObject {
    pub lago_id: String,
    pub name: String,
    pub code: String,
    pub rate: f64,
    #[serde(deserialize_with = "super::required_nullable")]
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CursorPaginationMeta {
    #[serde(deserialize_with = "super::required_nullable")]
    pub next_cursor: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub prev_cursor: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub total_count: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub total_count_estimated: Optional<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TaxesPaginated {
    pub taxes: Vec<TaxObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ApiError {
    pub code: String,
    pub details: Vec<ApiErrorDetailsItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ApiErrorDetailsItem {
    pub code: String,
    pub field: String,
    pub meta: ApiErrorDetailsItemMeta,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ApiErrorDetailsItemMeta {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub min: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub max: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub min_length: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub max_length: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub max_items: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub allowed_values: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invalid_values: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub value: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub resource: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub provider_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub provider_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub provider_error_code: Optional<String>,
    #[serde(flatten)]
    pub additional_properties: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TaxBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate: Optional<TaxBaseInputRate>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TaxBaseInputRate {
    Variant1(f64),
    Variant2(String),
}
impl Default for TaxBaseInputRate {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TaxCreateInput {
    pub tax: TaxCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tax {
    pub tax: Box<TaxObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TaxUpdateInput {
    pub tax: TaxUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductCategoryObject {
    pub lago_id: String,
    pub name: String,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub description: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub invoice_display_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductCategoriesPaginated {
    pub product_categories: Vec<ProductCategoryObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductCategoryBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductCategoryCreateInput {
    pub product_category: ProductCategoryCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductCategory {
    pub product_category: Box<ProductCategoryObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductCategoryUpdateInput {
    pub product_category: ProductCategoryUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillableMetricObject {
    pub lago_id: String,
    pub name: String,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub description: Option<String>,
    pub aggregation_type: BillableMetricObjectAggregationType,
    #[serde(deserialize_with = "super::required_nullable")]
    pub weighted_interval: Option<BillableMetricObjectWeightedInterval>,
    pub recurring: bool,
    #[serde(deserialize_with = "super::required_nullable")]
    pub rounding_function: Option<BillableMetricObjectRoundingFunction>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub rounding_precision: Option<i64>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub field_name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub expression: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricObjectAggregationType {
    #[default]
    #[serde(rename = "count_agg")]
    CountAgg,
    #[serde(rename = "sum_agg")]
    SumAgg,
    #[serde(rename = "max_agg")]
    MaxAgg,
    #[serde(rename = "unique_count_agg")]
    UniqueCountAgg,
    #[serde(rename = "weighted_sum_agg")]
    WeightedSumAgg,
    #[serde(rename = "latest_agg")]
    LatestAgg,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricObjectWeightedInterval {
    #[default]
    #[serde(rename = "seconds")]
    Seconds,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricObjectRoundingFunction {
    #[default]
    #[serde(rename = "round")]
    Round,
    #[serde(rename = "ceil")]
    Ceil,
    #[serde(rename = "floor")]
    Floor,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductObject {
    pub lago_id: String,
    pub name: String,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub description: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub invoice_display_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_category_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub billable_metric_code: Option<String>,
    pub product_type: ProductObjectProductType,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub product_category: Optional<Box<ProductCategoryObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billable_metric: Optional<Box<BillableMetricObject>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ProductObjectProductType {
    #[default]
    #[serde(rename = "metered")]
    Metered,
    #[serde(rename = "fixed")]
    Fixed,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductsPaginated {
    pub products: Vec<ProductObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub product_type: Optional<ProductBaseInputProductType>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub product_category_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billable_metric_code: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ProductBaseInputProductType {
    #[default]
    #[serde(rename = "metered")]
    Metered,
    #[serde(rename = "fixed")]
    Fixed,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductCreateInput {
    pub product: ProductCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Product {
    pub product: Box<ProductObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductUpdateInput {
    pub product: ProductUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductFilterValueObject {
    pub key: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub value: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductFilterObject {
    pub lago_id: String,
    pub name: String,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub description: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub invoice_display_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
    pub product_code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_category_code: Option<String>,
    pub values: Vec<ProductFilterValueObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductFiltersPaginated {
    pub filters: Vec<ProductFilterObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductFilterValueInput {
    pub key: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub value: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductFilterBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub values: Optional<Vec<ProductFilterValueInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductFilterCreateInput {
    pub filter: ProductFilterCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductFilter {
    pub filter: Box<ProductFilterObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductFilterUpdateInput {
    pub filter: ProductFilterUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateTierObject {
    #[serde(deserialize_with = "super::required_nullable")]
    pub to_value: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub flat_amount: Optional<RateTierObjectFlatAmount>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub per_unit_amount: Optional<RateTierObjectPerUnitAmount>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate: Optional<RateTierObjectRate>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RateTierObjectFlatAmount {
    Variant1(f64),
    Variant2(String),
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}
impl Default for RateTierObjectFlatAmount {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RateTierObjectPerUnitAmount {
    Variant1(f64),
    Variant2(String),
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}
impl Default for RateTierObjectPerUnitAmount {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RateTierObjectRate {
    Variant1(f64),
    Variant2(String),
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}
impl Default for RateTierObjectRate {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RatePropertiesObject {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub amount: Optional<RatePropertiesObjectAmount>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub free_units: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub package_size: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate: Optional<RatePropertiesObjectRate>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub fixed_amount: Optional<RatePropertiesObjectFixedAmount>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub free_units_per_events: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub free_units_per_total_aggregation:
        Optional<RatePropertiesObjectFreeUnitsPerTotalAggregation>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub per_transaction_min_amount: Optional<RatePropertiesObjectPerTransactionMinAmount>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub per_transaction_max_amount: Optional<RatePropertiesObjectPerTransactionMaxAmount>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub graduated_ranges: Optional<Vec<RateTierObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub volume_ranges: Optional<Vec<RateTierObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub graduated_percentage_ranges: Optional<Vec<RateTierObject>>,
    #[serde(
        flatten,
        deserialize_with = "super::rate_properties::deserialize",
        serialize_with = "super::rate_properties::serialize"
    )]
    pub additional_properties: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RatePropertiesObjectAmount {
    Variant1(f64),
    Variant2(String),
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}
impl Default for RatePropertiesObjectAmount {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RatePropertiesObjectRate {
    Variant1(f64),
    Variant2(String),
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}
impl Default for RatePropertiesObjectRate {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RatePropertiesObjectFixedAmount {
    Variant1(f64),
    Variant2(String),
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}
impl Default for RatePropertiesObjectFixedAmount {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RatePropertiesObjectFreeUnitsPerTotalAggregation {
    Variant1(f64),
    Variant2(String),
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}
impl Default for RatePropertiesObjectFreeUnitsPerTotalAggregation {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RatePropertiesObjectPerTransactionMinAmount {
    Variant1(f64),
    Variant2(String),
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}
impl Default for RatePropertiesObjectPerTransactionMinAmount {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RatePropertiesObjectPerTransactionMaxAmount {
    Variant1(f64),
    Variant2(String),
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}
impl Default for RatePropertiesObjectPerTransactionMaxAmount {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardRateObject {
    pub lago_id: String,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub rate_card_code: Option<String>,
    pub status: RateCardRateObjectStatus,
    pub rate_model: RateCardRateObjectRateModel,
    pub rate_properties: Box<RatePropertiesObject>,
    pub min_amount_cents: i64,
    pub billing_interval_count: i64,
    pub billing_interval_unit: RateCardRateObjectBillingIntervalUnit,
    #[serde(deserialize_with = "super::required_nullable")]
    pub applied_pricing_unit_conversion_rate: Option<String>,
    pub effective_from: String,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardRateObjectStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "terminated")]
    Terminated,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardRateObjectRateModel {
    #[default]
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "graduated")]
    Graduated,
    #[serde(rename = "package")]
    Package,
    #[serde(rename = "percentage")]
    Percentage,
    #[serde(rename = "volume")]
    Volume,
    #[serde(rename = "graduated_percentage")]
    GraduatedPercentage,
    #[serde(rename = "custom")]
    Custom,
    #[serde(rename = "dynamic")]
    Dynamic,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardRateObjectBillingIntervalUnit {
    #[default]
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "week")]
    Week,
    #[serde(rename = "month")]
    Month,
    #[serde(rename = "year")]
    Year,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardObject {
    pub lago_id: String,
    pub name: String,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
    pub product_code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_filter_code: Option<String>,
    pub currency: String,
    pub billing_timing: RateCardObjectBillingTiming,
    pub proration: bool,
    pub display_on_invoice: bool,
    #[serde(deserialize_with = "super::required_nullable")]
    pub regroup_paid_fees: Option<RateCardObjectRegroupPaidFees>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub applied_pricing_unit_code: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub active_rate: Optional<Box<RateCardRateObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rates: Optional<Vec<RateCardRateObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub taxes: Optional<Vec<TaxObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub product: Optional<Box<ProductObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub product_filter: Optional<Box<ProductFilterObject>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardObjectBillingTiming {
    #[default]
    #[serde(rename = "arrears")]
    Arrears,
    #[serde(rename = "advance")]
    Advance,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardObjectRegroupPaidFees {
    #[default]
    #[serde(rename = "invoice")]
    Invoice,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardsPaginated {
    pub rate_cards: Vec<RateCardObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateTierInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub to_value: Optional<RateTierInputToValue>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub flat_amount: Optional<RateTierInputFlatAmount>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub per_unit_amount: Optional<RateTierInputPerUnitAmount>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate: Optional<RateTierInputRate>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RateTierInputToValue {
    Variant1(String),
    Variant2(f64),
}
impl Default for RateTierInputToValue {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RateTierInputFlatAmount {
    Variant1(f64),
    Variant2(String),
}
impl Default for RateTierInputFlatAmount {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RateTierInputPerUnitAmount {
    Variant1(f64),
    Variant2(String),
}
impl Default for RateTierInputPerUnitAmount {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RateTierInputRate {
    Variant1(f64),
    Variant2(String),
}
impl Default for RateTierInputRate {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RatePropertiesInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub amount: Optional<RatePropertiesInputAmount>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub free_units: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub package_size: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate: Optional<RatePropertiesInputRate>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub fixed_amount: Optional<RatePropertiesInputFixedAmount>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub free_units_per_events: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub free_units_per_total_aggregation: Optional<RatePropertiesInputFreeUnitsPerTotalAggregation>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub per_transaction_min_amount: Optional<RatePropertiesInputPerTransactionMinAmount>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub per_transaction_max_amount: Optional<RatePropertiesInputPerTransactionMaxAmount>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub graduated_ranges: Optional<Vec<RateTierInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub volume_ranges: Optional<Vec<RateTierInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub graduated_percentage_ranges: Optional<Vec<RateTierInput>>,
    #[serde(
        flatten,
        deserialize_with = "super::rate_properties::deserialize",
        serialize_with = "super::rate_properties::serialize"
    )]
    pub additional_properties: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RatePropertiesInputAmount {
    Variant1(f64),
    Variant2(String),
}
impl Default for RatePropertiesInputAmount {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RatePropertiesInputRate {
    Variant1(f64),
    Variant2(String),
}
impl Default for RatePropertiesInputRate {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RatePropertiesInputFixedAmount {
    Variant1(f64),
    Variant2(String),
}
impl Default for RatePropertiesInputFixedAmount {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RatePropertiesInputFreeUnitsPerTotalAggregation {
    Variant1(f64),
    Variant2(String),
}
impl Default for RatePropertiesInputFreeUnitsPerTotalAggregation {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RatePropertiesInputPerTransactionMinAmount {
    Variant1(f64),
    Variant2(String),
}
impl Default for RatePropertiesInputPerTransactionMinAmount {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RatePropertiesInputPerTransactionMaxAmount {
    Variant1(f64),
    Variant2(String),
}
impl Default for RatePropertiesInputPerTransactionMaxAmount {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardRateBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub effective_from: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_model: Optional<RateCardRateBaseInputRateModel>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_properties: Optional<Box<RatePropertiesInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub min_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_count: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_unit: Optional<RateCardRateBaseInputBillingIntervalUnit>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applied_pricing_unit_conversion_rate: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardRateBaseInputRateModel {
    #[default]
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "graduated")]
    Graduated,
    #[serde(rename = "package")]
    Package,
    #[serde(rename = "percentage")]
    Percentage,
    #[serde(rename = "volume")]
    Volume,
    #[serde(rename = "graduated_percentage")]
    GraduatedPercentage,
    #[serde(rename = "custom")]
    Custom,
    #[serde(rename = "dynamic")]
    Dynamic,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardRateBaseInputBillingIntervalUnit {
    #[default]
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "week")]
    Week,
    #[serde(rename = "month")]
    Month,
    #[serde(rename = "year")]
    Year,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub currency: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_timing: Optional<RateCardBaseInputBillingTiming>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub proration: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub display_on_invoice: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub regroup_paid_fees: Optional<RateCardBaseInputRegroupPaidFees>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applied_pricing_unit_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub product_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub product_filter_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rates: Optional<Vec<RateCardBaseInputRatesItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardBaseInputBillingTiming {
    #[default]
    #[serde(rename = "arrears")]
    Arrears,
    #[serde(rename = "advance")]
    Advance,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardBaseInputRegroupPaidFees {
    #[default]
    #[serde(rename = "invoice")]
    Invoice,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardBaseInputRatesItem {
    pub code: String,
    pub effective_from: String,
    pub rate_model: RateCardBaseInputRatesItemRateModel,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_properties: Optional<Box<RatePropertiesInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub min_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_count: Optional<i64>,
    pub billing_interval_unit: RateCardBaseInputRatesItemBillingIntervalUnit,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applied_pricing_unit_conversion_rate: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardBaseInputRatesItemRateModel {
    #[default]
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "graduated")]
    Graduated,
    #[serde(rename = "package")]
    Package,
    #[serde(rename = "percentage")]
    Percentage,
    #[serde(rename = "volume")]
    Volume,
    #[serde(rename = "graduated_percentage")]
    GraduatedPercentage,
    #[serde(rename = "custom")]
    Custom,
    #[serde(rename = "dynamic")]
    Dynamic,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardBaseInputRatesItemBillingIntervalUnit {
    #[default]
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "week")]
    Week,
    #[serde(rename = "month")]
    Month,
    #[serde(rename = "year")]
    Year,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardCreateInput {
    pub rate_card: RateCardCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCard {
    pub rate_card: Box<RateCardObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardUpdateInput {
    pub rate_card: RateCardUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardRatesCollection {
    pub rates: Vec<RateCardRateObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardRateCreateInput {
    pub rate: RateCardRateCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardRate {
    pub rate: Box<RateCardRateObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardRateUpdateInput {
    pub rate: RateCardRateUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogPlanObject {
    pub lago_id: String,
    pub name: String,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub description: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub invoice_display_name: Option<String>,
    pub currency: String,
    pub created_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub taxes: Optional<Vec<TaxObject>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogPlansPaginated {
    pub plans: Vec<CatalogPlanObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogPlanBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_display_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub currency: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogPlanCreateInput {
    pub plan: CatalogPlanCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogPlan {
    pub plan: Box<CatalogPlanObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogPlanUpdateInput {
    pub plan: CatalogPlanUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanAppliedRateCardObject {
    pub lago_id: String,
    pub plan_code: String,
    pub rate_card_code: String,
    pub product_code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_filter_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub units: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanAppliedRateCardsPaginated {
    pub applied_rate_cards: Vec<PlanAppliedRateCardObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateOverrideInput {
    pub rate_model: RateOverrideInputRateModel,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_properties: Optional<Box<RatePropertiesInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub min_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_count: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_unit: Optional<RateOverrideInputBillingIntervalUnit>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub pricing_unit_conversion_rate: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateOverrideInputRateModel {
    #[default]
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "graduated")]
    Graduated,
    #[serde(rename = "package")]
    Package,
    #[serde(rename = "percentage")]
    Percentage,
    #[serde(rename = "volume")]
    Volume,
    #[serde(rename = "graduated_percentage")]
    GraduatedPercentage,
    #[serde(rename = "custom")]
    Custom,
    #[serde(rename = "dynamic")]
    Dynamic,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateOverrideInputBillingIntervalUnit {
    #[default]
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "week")]
    Week,
    #[serde(rename = "month")]
    Month,
    #[serde(rename = "year")]
    Year,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RatePhaseBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub position: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_cycle_count: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_override: Optional<Box<RateOverrideInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanAppliedRateCardBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_card_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub units: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_phases: Optional<Vec<PlanAppliedRateCardBaseInputRatePhasesItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanAppliedRateCardBaseInputRatePhasesItem {
    pub code: String,
    pub position: i64,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_cycle_count: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_override: Optional<Box<RateOverrideInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanAppliedRateCardCreateInput {
    pub applied_rate_card: PlanAppliedRateCardCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanAppliedRateCard {
    pub applied_rate_card: Box<PlanAppliedRateCardObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanAppliedRateCardUpdateInput {
    pub applied_rate_card: PlanAppliedRateCardUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateOverrideObject {
    pub lago_id: String,
    pub rate_model: RateOverrideObjectRateModel,
    pub rate_properties: Box<RatePropertiesObject>,
    pub min_amount_cents: i64,
    #[serde(deserialize_with = "super::required_nullable")]
    pub billing_interval_count: Option<i64>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub billing_interval_unit: Option<RateOverrideObjectBillingIntervalUnit>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub pricing_unit_conversion_rate: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateOverrideObjectRateModel {
    #[default]
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "graduated")]
    Graduated,
    #[serde(rename = "package")]
    Package,
    #[serde(rename = "percentage")]
    Percentage,
    #[serde(rename = "volume")]
    Volume,
    #[serde(rename = "graduated_percentage")]
    GraduatedPercentage,
    #[serde(rename = "custom")]
    Custom,
    #[serde(rename = "dynamic")]
    Dynamic,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateOverrideObjectBillingIntervalUnit {
    #[default]
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "week")]
    Week,
    #[serde(rename = "month")]
    Month,
    #[serde(rename = "year")]
    Year,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RatePhaseObject {
    pub lago_id: String,
    pub code: String,
    pub position: i64,
    #[serde(deserialize_with = "super::required_nullable")]
    pub name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub billing_interval_cycle_count: Option<i64>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub rate_override: Option<Box<RateOverrideObject>>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanRatePhasesCollection {
    pub rate_phases: Vec<RatePhaseObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RatePhaseCreateInput {
    pub rate_phase: RatePhaseCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanRatePhase {
    pub rate_phase: Box<RatePhaseObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RatePhaseUpdateInput {
    pub rate_phase: RatePhaseUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAppliedRateCardObject {
    pub lago_id: String,
    pub external_contract_id: String,
    pub rate_card_code: String,
    pub product_code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_filter_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub units: Option<String>,
    pub effective_date: String,
    pub billing_anchor_date: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub next_billing_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
    pub billing_scope: ContractAppliedRateCardObjectBillingScope,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractAppliedRateCardObjectBillingScope {
    #[default]
    #[serde(rename = "cycle")]
    Cycle,
    #[serde(rename = "segment")]
    Segment,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAppliedRateCardsPaginated {
    pub applied_rate_cards: Vec<ContractAppliedRateCardObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAppliedRateCardBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_card_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub units: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_phases: Optional<Vec<ContractAppliedRateCardBaseInputRatePhasesItem>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_anchor_date: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_scope: Optional<ContractAppliedRateCardBaseInputBillingScope>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAppliedRateCardBaseInputRatePhasesItem {
    pub code: String,
    pub position: i64,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_interval_cycle_count: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_override: Optional<Box<RateOverrideInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractAppliedRateCardBaseInputBillingScope {
    #[default]
    #[serde(rename = "cycle")]
    Cycle,
    #[serde(rename = "segment")]
    Segment,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAppliedRateCardCreateInput {
    pub applied_rate_card: ContractAppliedRateCardCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAppliedRateCard {
    pub applied_rate_card: Box<ContractAppliedRateCardObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAppliedRateCardUpdateInput {
    pub applied_rate_card: ContractAppliedRateCardUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractRatePhasesCollection {
    pub rate_phases: Vec<RatePhaseObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractRatePhase {
    pub rate_phase: Box<RatePhaseObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerObject {
    pub lago_id: String,
    pub billing_entity_code: String,
    pub external_id: String,
    pub account_type: CustomerObjectAccountType,
    #[serde(deserialize_with = "super::required_nullable")]
    pub name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub firstname: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lastname: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub customer_type: Option<CustomerObjectCustomerType>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub sequential_id: Option<i64>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub slug: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub country: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub address_line1: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub address_line2: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub state: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub zipcode: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub email: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub city: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub url: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub phone: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub logo_url: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub legal_name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub legal_number: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub currency: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub tax_identification_number: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub timezone: Option<String>,
    pub applicable_timezone: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub external_salesforce_id: Option<String>,
    pub finalize_zero_amount_invoice: CustomerObjectFinalizeZeroAmountInvoice,
    pub skip_invoice_custom_sections: bool,
    #[serde(deserialize_with = "super::required_nullable")]
    pub invoice_grace_period: Option<i64>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub periodic_invoice_issuing_date_anchor: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub periodic_invoice_issuing_date_adjustment: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub payment_provider: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub payment_provider_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub provider_customer_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub provider_payment_methods: Option<Vec<String>>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub document_locale: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub x402_agent_address: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerObjectAccountType {
    #[default]
    #[serde(rename = "customer")]
    Customer,
    #[serde(rename = "partner")]
    Partner,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerObjectCustomerType {
    #[default]
    #[serde(rename = "company")]
    Company,
    #[serde(rename = "individual")]
    Individual,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerObjectFinalizeZeroAmountInvoice {
    #[default]
    #[serde(rename = "inherit")]
    Inherit,
    #[serde(rename = "skip")]
    Skip,
    #[serde(rename = "finalize")]
    Finalize,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvoiceCustomSectionObject {
    pub lago_id: String,
    pub code: String,
    pub name: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub description: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub details: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub display_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractObject {
    pub lago_id: String,
    pub external_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub code: Option<String>,
    pub lago_customer_id: String,
    pub external_customer_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub plan_code: Option<String>,
    pub status: ContractObjectStatus,
    pub consolidate_invoice: bool,
    #[serde(deserialize_with = "super::required_nullable")]
    pub purchase_order_number: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub billing_anchor_date: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub effective_billing_anchor_date: Option<String>,
    pub skip_invoice_custom_sections: bool,
    #[serde(deserialize_with = "super::required_nullable")]
    pub started_at: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub ended_at: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub terminated_at: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub canceled_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applied_rate_cards: Optional<Vec<ContractAppliedRateCardObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub plan: Optional<Box<CatalogPlanObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub customer: Optional<Box<CustomerObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_custom_sections: Optional<Vec<InvoiceCustomSectionObject>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractObjectStatus {
    #[default]
    #[serde(rename = "draft")]
    Draft,
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "terminated")]
    Terminated,
    #[serde(rename = "canceled")]
    Canceled,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractsPaginated {
    pub contracts: Vec<ContractObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub external_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub external_customer_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub plan_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub status: Optional<ContractBaseInputStatus>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_anchor_date: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub started_at: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub ended_at: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub consolidate_invoice: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub purchase_order_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_custom_section: Optional<ContractBaseInputInvoiceCustomSection>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractBaseInputStatus {
    #[default]
    #[serde(rename = "draft")]
    Draft,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractBaseInputInvoiceCustomSection {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub skip_invoice_custom_sections: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_custom_section_codes: Optional<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractCreateInput {
    pub contract: ContractCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Contract {
    pub contract: Box<ContractObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractUpdateInput {
    pub contract: ContractUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardUsageSegmentObject {
    pub rate_model: RateCardUsageSegmentObjectRateModel,
    pub rate_properties: BTreeMap<String, serde_json::Value>,
    pub units: String,
    pub events_count: i64,
    pub amount_cents: i64,
    pub from_datetime: String,
    pub to_datetime: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardUsageSegmentObjectRateModel {
    #[default]
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "graduated")]
    Graduated,
    #[serde(rename = "package")]
    Package,
    #[serde(rename = "percentage")]
    Percentage,
    #[serde(rename = "volume")]
    Volume,
    #[serde(rename = "graduated_percentage")]
    GraduatedPercentage,
    #[serde(rename = "custom")]
    Custom,
    #[serde(rename = "dynamic")]
    Dynamic,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateCardUsageObject {
    pub rate_card_code: String,
    pub rate_card_name: String,
    pub product_code: String,
    pub product_name: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_category_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_category_name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_filter_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_filter_name: Option<String>,
    pub invoice_display_name: String,
    pub product_type: RateCardUsageObjectProductType,
    #[serde(deserialize_with = "super::required_nullable")]
    pub billable_metric_code: Option<String>,
    pub billing_timing: RateCardUsageObjectBillingTiming,
    #[serde(deserialize_with = "super::required_nullable")]
    pub rate_phase_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub rate_phase_name: Option<String>,
    pub rate_source: RateCardUsageObjectRateSource,
    pub units: String,
    pub events_count: i64,
    pub amount_cents: i64,
    pub from_datetime: String,
    pub to_datetime: String,
    pub segments: Vec<RateCardUsageSegmentObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardUsageObjectProductType {
    #[default]
    #[serde(rename = "metered")]
    Metered,
    #[serde(rename = "fixed")]
    Fixed,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardUsageObjectBillingTiming {
    #[default]
    #[serde(rename = "arrears")]
    Arrears,
    #[serde(rename = "advance")]
    Advance,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum RateCardUsageObjectRateSource {
    #[default]
    #[serde(rename = "rate")]
    Rate,
    #[serde(rename = "phase_override")]
    PhaseOverride,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractUsageObject {
    pub external_contract_id: String,
    pub external_customer_id: String,
    pub currency: String,
    pub amount_cents: i64,
    pub taxes_amount_cents: i64,
    pub total_amount_cents: i64,
    pub rate_cards: Vec<RateCardUsageObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractUsage {
    pub current_usage: Box<ContractUsageObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeePricingUnitDetailsObject {
    pub lago_pricing_unit_id: String,
    pub pricing_unit_code: String,
    pub short_name: String,
    pub amount_cents: i64,
    pub precise_amount_cents: String,
    pub unit_amount_cents: i64,
    pub precise_unit_amount: String,
    pub conversion_rate: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeeAppliedTaxObject {
    pub lago_id: String,
    pub lago_fee_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_tax_id: Option<String>,
    pub tax_name: String,
    pub tax_code: String,
    pub tax_rate: f64,
    #[serde(deserialize_with = "super::required_nullable")]
    pub tax_description: Option<String>,
    pub amount_cents: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvoiceObject {
    pub lago_id: String,
    pub number: String,
    pub invoice_type: InvoiceObjectInvoiceType,
    pub status: InvoiceObjectStatus,
    pub payment_status: InvoiceObjectPaymentStatus,
    pub billing_entity_code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_customer_id: Option<String>,
    pub external_customer_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub currency: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub issuing_date: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub payment_due_date: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub payment_overdue: Option<bool>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub purchase_order_number: Option<String>,
    pub fees_amount_cents: i64,
    pub sub_total_excluding_taxes_amount_cents: i64,
    pub taxes_amount_cents: i64,
    pub sub_total_including_taxes_amount_cents: i64,
    pub credit_notes_amount_cents: i64,
    pub total_amount_cents: i64,
    pub total_offsetted_credit_note_amount_cents: i64,
    pub total_paid_amount_cents: i64,
    pub total_due_amount_cents: i64,
    #[serde(deserialize_with = "super::required_nullable")]
    pub pdf_url: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub xml_url: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub payment_dispute_lost_at: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub voided_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub fees: Optional<Vec<FeeObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applied_taxes: Optional<Vec<InvoiceAppliedTaxObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub customer: Optional<Box<CustomerObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub contracts: Optional<Vec<ContractObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applied_invoice_custom_sections: Optional<Vec<AppliedInvoiceCustomSectionObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub error_details: Optional<Vec<ErrorDetailObject>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum InvoiceObjectInvoiceType {
    #[default]
    #[serde(rename = "contract")]
    Contract,
    #[serde(rename = "advance_fees")]
    AdvanceFees,
    #[serde(rename = "subscription")]
    Subscription,
    #[serde(rename = "add_on")]
    AddOn,
    #[serde(rename = "credit")]
    Credit,
    #[serde(rename = "one_off")]
    OneOff,
    #[serde(rename = "progressive_billing")]
    ProgressiveBilling,
    #[serde(rename = "credit_purchase")]
    CreditPurchase,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum InvoiceObjectStatus {
    #[default]
    #[serde(rename = "generating")]
    Generating,
    #[serde(rename = "draft")]
    Draft,
    #[serde(rename = "open")]
    Open,
    #[serde(rename = "finalized")]
    Finalized,
    #[serde(rename = "voided")]
    Voided,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "closed")]
    Closed,
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "deleted")]
    Deleted,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum InvoiceObjectPaymentStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeeObject {
    pub lago_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_invoice_id: Option<String>,
    pub fee_type: FeeObjectFeeType,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_customer_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub external_customer_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_contract_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub external_contract_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_product_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_product_category_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_category_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_product_filter_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_filter_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_rate_card_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub rate_card_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_rate_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub rate_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_rate_override_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_true_up_parent_fee_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_true_up_fee_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub event_transaction_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub display_on_invoice: Option<bool>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_invoice_display_name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_category_invoice_display_name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub product_filter_invoice_display_name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub filters: Option<BTreeMap<String, Vec<Option<String>>>>,
    pub billing_timing: FeeObjectBillingTiming,
    pub grouped_by: BTreeMap<String, serde_json::Value>,
    pub currency: String,
    pub units: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub total_aggregated_units: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub events_count: Option<i64>,
    pub unit_amount_cents: i64,
    pub precise_unit_amount_cents: String,
    pub amount_cents: i64,
    pub sub_total_excluding_taxes_amount_cents: i64,
    pub taxes_amount_cents: i64,
    pub total_amount_cents: i64,
    pub amount_details: BTreeMap<String, serde_json::Value>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub pricing_unit_details: Option<Box<FeePricingUnitDetailsObject>>,
    pub payment_status: FeeObjectPaymentStatus,
    #[serde(deserialize_with = "super::required_nullable")]
    pub from_datetime: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub to_datetime: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub succeeded_at: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub failed_at: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub refunded_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applied_taxes: Optional<Vec<FeeAppliedTaxObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice: Optional<Box<InvoiceObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub product: Optional<Box<ProductObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub product_filter: Optional<Box<ProductFilterObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_card: Optional<Box<RateCardObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate: Optional<Box<RateCardRateObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub contract: Optional<Box<ContractObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub customer: Optional<Box<CustomerObject>>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_wallet_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub wallet_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_wallet_transaction_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum FeeObjectFeeType {
    #[default]
    #[serde(rename = "product")]
    Product,
    #[serde(rename = "credit_purchase")]
    CreditPurchase,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum FeeObjectBillingTiming {
    #[default]
    #[serde(rename = "advance")]
    Advance,
    #[serde(rename = "arrears")]
    Arrears,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum FeeObjectPaymentStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "refunded")]
    Refunded,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvoiceAppliedTaxObject {
    pub lago_id: String,
    pub lago_invoice_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_tax_id: Option<String>,
    pub tax_name: String,
    pub tax_code: String,
    pub tax_rate: f64,
    #[serde(deserialize_with = "super::required_nullable")]
    pub tax_description: Option<String>,
    pub amount_cents: i64,
    pub fees_amount_cents: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AppliedInvoiceCustomSectionObject {
    pub lago_id: String,
    pub lago_invoice_id: String,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub details: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub display_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ErrorDetailObject {
    pub lago_id: String,
    pub error_code: ErrorDetailObjectErrorCode,
    pub details: BTreeMap<String, serde_json::Value>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ErrorDetailObjectErrorCode {
    #[default]
    #[serde(rename = "not_provided")]
    NotProvided,
    #[serde(rename = "tax_error")]
    TaxError,
    #[serde(rename = "tax_voiding_error")]
    TaxVoidingError,
    #[serde(rename = "invoice_generation_error")]
    InvoiceGenerationError,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvoicesPaginated {
    pub invoices: Vec<InvoiceObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Invoice {
    pub invoice: Box<InvoiceObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvoiceBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_status: Optional<InvoiceBaseInputPaymentStatus>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum InvoiceBaseInputPaymentStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvoiceUpdateInput {
    pub invoice: InvoiceUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeesPaginated {
    pub fees: Vec<FeeObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Fee {
    pub fee: Box<FeeObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeeBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_status: Optional<FeeBaseInputPaymentStatus>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum FeeBaseInputPaymentStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "refunded")]
    Refunded,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeeUpdateInput {
    pub fee: FeeUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VoidInvoiceInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub generate_credit_note: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub refund_amount: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub credit_amount: Optional<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ResendEmailInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub to: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub cc: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub bcc: Optional<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentMethodSelectionInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_method_type: Optional<PaymentMethodSelectionInputPaymentMethodType>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_method_id: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum PaymentMethodSelectionInputPaymentMethodType {
    #[default]
    #[serde(rename = "provider")]
    Provider,
    #[serde(rename = "manual")]
    Manual,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RetryInvoicePaymentInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_method: Optional<Box<PaymentMethodSelectionInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvoicePaymentUrlObject {
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_customer_id: Option<String>,
    pub external_customer_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub payment_provider: Option<String>,
    pub lago_invoice_id: String,
    pub payment_url: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvoicePaymentUrl {
    pub payment_url: Box<InvoicePaymentUrlObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentObject {
    pub lago_id: String,
    pub lago_customer_id: String,
    pub external_customer_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_payable_id: Option<String>,
    pub payable_type: PaymentObjectPayableType,
    pub lago_invoice_ids: Vec<String>,
    pub amount_cents: i64,
    pub currency: String,
    pub status: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub payment_status: Option<PaymentObjectPaymentStatus>,
    pub payment_type: PaymentObjectPaymentType,
    #[serde(deserialize_with = "super::required_nullable")]
    pub reference: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub payment_provider_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub payment_provider_type: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub provider_payment_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub provider_customer_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub next_action: Option<BTreeMap<String, serde_json::Value>>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum PaymentObjectPayableType {
    #[default]
    #[serde(rename = "Invoice")]
    Invoice,
    #[serde(rename = "PaymentRequest")]
    PaymentRequest,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum PaymentObjectPaymentStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "processing")]
    Processing,
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum PaymentObjectPaymentType {
    #[default]
    #[serde(rename = "provider")]
    Provider,
    #[serde(rename = "manual")]
    Manual,
    #[serde(rename = "x402")]
    X402,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentsPaginated {
    pub payments: Vec<PaymentObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub reference: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub paid_at: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentCreateInput {
    pub payment: PaymentCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Payment {
    pub payment: Box<PaymentObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentRequestObject {
    pub lago_id: String,
    pub lago_customer_id: String,
    pub external_customer_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub email: Option<String>,
    pub amount_cents: i64,
    pub currency: String,
    pub payment_status: PaymentRequestObjectPaymentStatus,
    pub lago_invoice_ids: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum PaymentRequestObjectPaymentStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentRequestsPaginated {
    pub payment_requests: Vec<PaymentRequestObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentRequestBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub external_customer_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub lago_invoice_ids: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub email: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_method: Optional<Box<PaymentMethodSelectionInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentRequestCreateInput {
    pub payment_request: PaymentRequestCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentRequest {
    pub payment_request: Box<PaymentRequestObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentReceiptObject {
    pub lago_id: String,
    pub number: String,
    pub lago_payment_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub pdf_url: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub xml_url: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub pdf_url_expires_at: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub xml_url_expires_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment: Optional<Box<PaymentObject>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentReceiptsPaginated {
    pub payment_receipts: Vec<PaymentReceiptObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentReceipt {
    pub payment_receipt: Box<PaymentReceiptObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreditNoteItemObject {
    pub lago_fee_id: String,
    pub amount_cents: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreditNoteAppliedTaxObject {
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_tax_id: Option<String>,
    pub tax_name: String,
    pub tax_code: String,
    pub tax_rate: f64,
    #[serde(deserialize_with = "super::required_nullable")]
    pub tax_description: Option<String>,
    pub base_amount_cents: i64,
    pub amount_cents: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreditNoteErrorDetailObject {
    pub lago_id: String,
    pub error_code: CreditNoteErrorDetailObjectErrorCode,
    pub details: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CreditNoteErrorDetailObjectErrorCode {
    #[default]
    #[serde(rename = "not_provided")]
    NotProvided,
    #[serde(rename = "tax_error")]
    TaxError,
    #[serde(rename = "tax_voiding_error")]
    TaxVoidingError,
    #[serde(rename = "invoice_generation_error")]
    InvoiceGenerationError,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreditNoteObject {
    pub lago_id: String,
    pub billing_entity_code: String,
    pub sequential_id: i64,
    pub number: String,
    pub lago_invoice_id: String,
    pub invoice_number: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub purchase_order_number: Option<String>,
    pub issuing_date: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub credit_status: Option<CreditNoteObjectCreditStatus>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub refund_status: Option<CreditNoteObjectRefundStatus>,
    pub reason: CreditNoteObjectReason,
    #[serde(deserialize_with = "super::required_nullable")]
    pub description: Option<String>,
    pub currency: String,
    pub sub_total_excluding_taxes_amount_cents: i64,
    pub taxes_amount_cents: i64,
    pub sub_total_including_taxes_amount_cents: i64,
    pub total_amount_cents: i64,
    pub balance_amount_cents: i64,
    pub credit_amount_cents: i64,
    pub refund_amount_cents: i64,
    pub offset_amount_cents: i64,
    #[serde(deserialize_with = "super::required_nullable")]
    pub file_url: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub xml_url: Option<String>,
    pub self_billed: bool,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub items: Optional<Vec<CreditNoteItemObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub applied_taxes: Optional<Vec<CreditNoteAppliedTaxObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub customer: Optional<Box<CustomerObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub error_details: Optional<Vec<CreditNoteErrorDetailObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<BTreeMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CreditNoteObjectCreditStatus {
    #[default]
    #[serde(rename = "available")]
    Available,
    #[serde(rename = "consumed")]
    Consumed,
    #[serde(rename = "voided")]
    Voided,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CreditNoteObjectRefundStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CreditNoteObjectReason {
    #[default]
    #[serde(rename = "duplicated_charge")]
    DuplicatedCharge,
    #[serde(rename = "product_unsatisfactory")]
    ProductUnsatisfactory,
    #[serde(rename = "order_change")]
    OrderChange,
    #[serde(rename = "order_cancellation")]
    OrderCancellation,
    #[serde(rename = "fraudulent_charge")]
    FraudulentCharge,
    #[serde(rename = "other")]
    Other,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreditNotesPaginated {
    pub credit_notes: Vec<CreditNoteObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreditNoteItemInput {
    pub fee_id: String,
    pub amount_cents: CreditNoteItemInputAmountCents,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreditNoteItemInputAmountCents {
    Variant1(f64),
    Variant2(String),
}
impl Default for CreditNoteItemInputAmountCents {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreditNoteBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub reason: Optional<CreditNoteBaseInputReason>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub credit_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub refund_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub offset_amount_cents: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<BTreeMap<String, Option<String>>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub items: Optional<Vec<CreditNoteItemInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CreditNoteBaseInputReason {
    #[default]
    #[serde(rename = "duplicated_charge")]
    DuplicatedCharge,
    #[serde(rename = "product_unsatisfactory")]
    ProductUnsatisfactory,
    #[serde(rename = "order_change")]
    OrderChange,
    #[serde(rename = "order_cancellation")]
    OrderCancellation,
    #[serde(rename = "fraudulent_charge")]
    FraudulentCharge,
    #[serde(rename = "other")]
    Other,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreditNoteCreateInput {
    pub credit_note: CreditNoteCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreditNote {
    pub credit_note: Box<CreditNoteObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreditNoteUpdateInput {
    pub credit_note: CreditNoteUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreditNoteEstimateInput {
    pub credit_note: CreditNoteEstimate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EstimatedCreditNoteObject {
    pub lago_invoice_id: String,
    pub invoice_number: String,
    pub currency: String,
    pub sub_total_excluding_taxes_amount_cents: i64,
    pub taxes_amount_cents: i64,
    pub sub_total_including_taxes_amount_cents: i64,
    pub total_amount_cents: i64,
    pub max_creditable_amount_cents: i64,
    pub max_refundable_amount_cents: i64,
    pub items: Vec<CreditNoteItemObject>,
    pub applied_taxes: Vec<CreditNoteAppliedTaxObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EstimatedCreditNote {
    pub estimated_credit_note: Box<EstimatedCreditNoteObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MetadataInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<BTreeMap<String, Option<String>>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Metadata {
    #[serde(deserialize_with = "super::required_nullable")]
    pub metadata: Option<BTreeMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ShippingAddressObject {
    #[serde(deserialize_with = "super::required_nullable")]
    pub address_line1: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub address_line2: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub city: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub zipcode: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub state: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub country: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerMetadataObject {
    pub lago_id: String,
    pub key: String,
    pub value: String,
    pub display_on_invoice: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct IntegrationCustomerObject {
    pub lago_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub external_customer_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable", rename = "type")]
    pub type_: Option<IntegrationCustomerObjectType>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub integration_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub code: Option<String>,
    pub is_default: bool,
    #[serde(deserialize_with = "super::required_nullable")]
    pub category: Option<IntegrationCustomerObjectCategory>,
    #[serde(flatten)]
    pub additional_properties: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum IntegrationCustomerObjectType {
    #[default]
    #[serde(rename = "netsuite")]
    Netsuite,
    #[serde(rename = "anrok")]
    Anrok,
    #[serde(rename = "avalara")]
    Avalara,
    #[serde(rename = "xero")]
    Xero,
    #[serde(rename = "hubspot")]
    Hubspot,
    #[serde(rename = "salesforce")]
    Salesforce,
    #[serde(rename = "quickbooks")]
    Quickbooks,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum IntegrationCustomerObjectCategory {
    #[default]
    #[serde(rename = "payment")]
    Payment,
    #[serde(rename = "tax")]
    Tax,
    #[serde(rename = "accounting")]
    Accounting,
    #[serde(rename = "crm")]
    Crm,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerEndpointObject {
    pub lago_id: String,
    pub billing_entity_code: String,
    pub external_id: String,
    pub account_type: CustomerEndpointObjectAccountType,
    #[serde(deserialize_with = "super::required_nullable")]
    pub name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub firstname: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lastname: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub customer_type: Option<CustomerEndpointObjectCustomerType>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub sequential_id: Option<i64>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub slug: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub country: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub address_line1: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub address_line2: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub state: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub zipcode: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub email: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub city: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub url: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub phone: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub logo_url: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub legal_name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub legal_number: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub currency: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub tax_identification_number: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub timezone: Option<String>,
    pub applicable_timezone: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub external_salesforce_id: Option<String>,
    pub finalize_zero_amount_invoice: CustomerEndpointObjectFinalizeZeroAmountInvoice,
    pub skip_invoice_custom_sections: bool,
    #[serde(deserialize_with = "super::required_nullable")]
    pub invoice_grace_period: Option<i64>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub periodic_invoice_issuing_date_anchor: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub periodic_invoice_issuing_date_adjustment: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub payment_provider: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub payment_provider_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub provider_customer_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub provider_payment_methods: Option<Vec<String>>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub document_locale: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub x402_agent_address: Optional<String>,
    pub shipping_address: Box<ShippingAddressObject>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<Vec<CustomerMetadataObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub taxes: Optional<Vec<TaxObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub integration_customers: Optional<Vec<IntegrationCustomerObject>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerEndpointObjectAccountType {
    #[default]
    #[serde(rename = "customer")]
    Customer,
    #[serde(rename = "partner")]
    Partner,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerEndpointObjectCustomerType {
    #[default]
    #[serde(rename = "company")]
    Company,
    #[serde(rename = "individual")]
    Individual,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerEndpointObjectFinalizeZeroAmountInvoice {
    #[default]
    #[serde(rename = "inherit")]
    Inherit,
    #[serde(rename = "skip")]
    Skip,
    #[serde(rename = "finalize")]
    Finalize,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomersPaginated {
    pub customers: Vec<CustomerEndpointObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ShippingAddressInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub address_line1: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub address_line2: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub city: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub zipcode: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub state: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub country: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub external_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub firstname: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub lastname: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub customer_type: Optional<CustomerBaseInputCustomerType>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub account_type: Optional<CustomerBaseInputAccountType>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub email: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub phone: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub url: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub logo_url: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub address_line1: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub address_line2: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub city: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub state: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub zipcode: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub country: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub legal_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub legal_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_identification_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub currency: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub timezone: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub finalize_zero_amount_invoice: Optional<CustomerBaseInputFinalizeZeroAmountInvoice>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub skip_invoice_custom_sections: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub external_salesforce_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub billing_entity_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_grace_period: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_provider: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub payment_provider_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub provider_customer_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub provider_payment_methods: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub document_locale: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub periodic_invoice_issuing_date_anchor:
        Optional<CustomerBaseInputPeriodicInvoiceIssuingDateAnchor>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub periodic_invoice_issuing_date_adjustment:
        Optional<CustomerBaseInputPeriodicInvoiceIssuingDateAdjustment>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub sync: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub sync_with_provider: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub shipping_address: Optional<Box<ShippingAddressInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_custom_section_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<Vec<CustomerBaseInputMetadataItem>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub integration_customers: Optional<Vec<CustomerBaseInputIntegrationCustomersItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerBaseInputCustomerType {
    #[default]
    #[serde(rename = "company")]
    Company,
    #[serde(rename = "individual")]
    Individual,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerBaseInputAccountType {
    #[default]
    #[serde(rename = "customer")]
    Customer,
    #[serde(rename = "partner")]
    Partner,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerBaseInputFinalizeZeroAmountInvoice {
    #[default]
    #[serde(rename = "inherit")]
    Inherit,
    #[serde(rename = "skip")]
    Skip,
    #[serde(rename = "finalize")]
    Finalize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerBaseInputPeriodicInvoiceIssuingDateAnchor {
    #[default]
    #[serde(rename = "current_period_end")]
    CurrentPeriodEnd,
    #[serde(rename = "next_period_start")]
    NextPeriodStart,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerBaseInputPeriodicInvoiceIssuingDateAdjustment {
    #[default]
    #[serde(rename = "keep_anchor")]
    KeepAnchor,
    #[serde(rename = "align_with_finalization_date")]
    AlignWithFinalizationDate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerBaseInputMetadataItemVariant0 {
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CustomerBaseInputMetadataItem {
    Variant1(CustomerBaseInputMetadataItemVariant0),
    Variant2(serde_json::Value),
}
impl Default for CustomerBaseInputMetadataItem {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerBaseInputIntegrationCustomersItem {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub external_customer_id: Optional<String>,
    pub integration_type: CustomerBaseInputIntegrationCustomersItemIntegrationType,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub integration_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub subsidiary_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub sync_with_provider: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub targeted_object: Optional<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CustomerBaseInputIntegrationCustomersItemIntegrationType {
    #[default]
    #[serde(rename = "netsuite")]
    Netsuite,
    #[serde(rename = "okta")]
    Okta,
    #[serde(rename = "anrok")]
    Anrok,
    #[serde(rename = "avalara")]
    Avalara,
    #[serde(rename = "xero")]
    Xero,
    #[serde(rename = "quickbooks")]
    Quickbooks,
    #[serde(rename = "hubspot")]
    Hubspot,
    #[serde(rename = "salesforce")]
    Salesforce,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerCreateInput {
    pub customer: CustomerCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Customer {
    pub customer: Box<CustomerEndpointObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerUpdateInput {
    pub customer: CustomerUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OrganizationObject {
    pub lago_id: String,
    pub name: String,
    pub slug: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub email: Option<String>,
    pub events_store: OrganizationObjectEventsStore,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum OrganizationObjectEventsStore {
    #[default]
    #[serde(rename = "clickhouse")]
    Clickhouse,
    #[serde(rename = "postgres")]
    Postgres,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Organization {
    pub organization: Box<OrganizationObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OrganizationUpdateInput {
    pub organization: OrganizationUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillingEntityObject {
    pub code: String,
    pub name: String,
    pub default_currency: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub country: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub address_line1: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub address_line2: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub phone: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub city: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub state: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub zipcode: Option<String>,
    pub einvoicing: bool,
    #[serde(deserialize_with = "super::required_nullable")]
    pub email: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub legal_name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub legal_number: Option<String>,
    pub timezone: String,
    pub email_settings: Vec<String>,
    pub document_numbering: BillingEntityObjectDocumentNumbering,
    #[serde(deserialize_with = "super::required_nullable")]
    pub document_number_prefix: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub tax_identification_number: Option<String>,
    pub finalize_zero_amount_invoice: bool,
    #[serde(deserialize_with = "super::required_nullable")]
    pub invoice_footer: Option<String>,
    pub invoice_grace_period: i64,
    pub document_locale: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub eu_tax_management: Option<bool>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub periodic_invoice_issuing_date_anchor:
        Option<BillingEntityObjectPeriodicInvoiceIssuingDateAnchor>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub periodic_invoice_issuing_date_adjustment:
        Option<BillingEntityObjectPeriodicInvoiceIssuingDateAdjustment>,
    pub lago_id: String,
    pub is_default: bool,
    #[serde(deserialize_with = "super::required_nullable")]
    pub logo_url: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub archived_at: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub taxes: Optional<Vec<TaxObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub selected_invoice_custom_sections: Optional<Vec<InvoiceCustomSectionObject>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillingEntityObjectDocumentNumbering {
    #[default]
    #[serde(rename = "per_customer")]
    PerCustomer,
    #[serde(rename = "per_billing_entity")]
    PerBillingEntity,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillingEntityObjectPeriodicInvoiceIssuingDateAnchor {
    #[default]
    #[serde(rename = "current_period_end")]
    CurrentPeriodEnd,
    #[serde(rename = "next_period_start")]
    NextPeriodStart,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillingEntityObjectPeriodicInvoiceIssuingDateAdjustment {
    #[default]
    #[serde(rename = "keep_anchor")]
    KeepAnchor,
    #[serde(rename = "align_with_finalization_date")]
    AlignWithFinalizationDate,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillingEntitiesPaginated {
    pub billing_entities: Vec<BillingEntityObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillingEntityBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub default_currency: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub country: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub address_line1: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub address_line2: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub phone: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub city: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub state: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub zipcode: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub einvoicing: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub email: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub legal_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub legal_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub timezone: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub email_settings: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub document_numbering: Optional<BillingEntityBaseInputDocumentNumbering>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub document_number_prefix: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_identification_number: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub finalize_zero_amount_invoice: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_footer: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_grace_period: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub document_locale: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub eu_tax_management: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub periodic_invoice_issuing_date_anchor:
        Optional<BillingEntityBaseInputPeriodicInvoiceIssuingDateAnchor>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub periodic_invoice_issuing_date_adjustment:
        Optional<BillingEntityBaseInputPeriodicInvoiceIssuingDateAdjustment>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub logo: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub tax_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub invoice_custom_section_codes: Optional<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillingEntityBaseInputDocumentNumbering {
    #[default]
    #[serde(rename = "per_customer")]
    PerCustomer,
    #[serde(rename = "per_billing_entity")]
    PerBillingEntity,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillingEntityBaseInputPeriodicInvoiceIssuingDateAnchor {
    #[default]
    #[serde(rename = "current_period_end")]
    CurrentPeriodEnd,
    #[serde(rename = "next_period_start")]
    NextPeriodStart,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillingEntityBaseInputPeriodicInvoiceIssuingDateAdjustment {
    #[default]
    #[serde(rename = "keep_anchor")]
    KeepAnchor,
    #[serde(rename = "align_with_finalization_date")]
    AlignWithFinalizationDate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillingEntityCreateInput {
    pub billing_entity: BillingEntityCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillingEntity {
    pub billing_entity: Box<BillingEntityObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillingEntityUpdateInput {
    pub billing_entity: BillingEntityUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillableMetricFilterObject {
    pub lago_id: String,
    pub key: String,
    pub values: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillableMetricEndpointObject {
    pub lago_id: String,
    pub name: String,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub description: Option<String>,
    pub aggregation_type: BillableMetricEndpointObjectAggregationType,
    #[serde(deserialize_with = "super::required_nullable")]
    pub weighted_interval: Option<BillableMetricEndpointObjectWeightedInterval>,
    pub recurring: bool,
    #[serde(deserialize_with = "super::required_nullable")]
    pub rounding_function: Option<BillableMetricEndpointObjectRoundingFunction>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub rounding_precision: Option<i64>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub field_name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub expression: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub filters: Optional<Vec<BillableMetricFilterObject>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricEndpointObjectAggregationType {
    #[default]
    #[serde(rename = "count_agg")]
    CountAgg,
    #[serde(rename = "sum_agg")]
    SumAgg,
    #[serde(rename = "max_agg")]
    MaxAgg,
    #[serde(rename = "unique_count_agg")]
    UniqueCountAgg,
    #[serde(rename = "weighted_sum_agg")]
    WeightedSumAgg,
    #[serde(rename = "latest_agg")]
    LatestAgg,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricEndpointObjectWeightedInterval {
    #[default]
    #[serde(rename = "seconds")]
    Seconds,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricEndpointObjectRoundingFunction {
    #[default]
    #[serde(rename = "round")]
    Round,
    #[serde(rename = "ceil")]
    Ceil,
    #[serde(rename = "floor")]
    Floor,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillableMetricsPaginated {
    pub billable_metrics: Vec<BillableMetricEndpointObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillableMetricBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub field_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub expression: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rounding_precision: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub aggregation_type: Optional<BillableMetricBaseInputAggregationType>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub weighted_interval: Optional<BillableMetricBaseInputWeightedInterval>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub recurring: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rounding_function: Optional<BillableMetricBaseInputRoundingFunction>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub filters: Optional<Vec<BillableMetricBaseInputFiltersItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricBaseInputAggregationType {
    #[default]
    #[serde(rename = "count_agg")]
    CountAgg,
    #[serde(rename = "sum_agg")]
    SumAgg,
    #[serde(rename = "max_agg")]
    MaxAgg,
    #[serde(rename = "unique_count_agg")]
    UniqueCountAgg,
    #[serde(rename = "weighted_sum_agg")]
    WeightedSumAgg,
    #[serde(rename = "latest_agg")]
    LatestAgg,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricBaseInputWeightedInterval {
    #[default]
    #[serde(rename = "seconds")]
    Seconds,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum BillableMetricBaseInputRoundingFunction {
    #[default]
    #[serde(rename = "ceil")]
    Ceil,
    #[serde(rename = "floor")]
    Floor,
    #[serde(rename = "round")]
    Round,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillableMetricBaseInputFiltersItem {
    pub key: String,
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillableMetricCreateInput {
    pub billable_metric: BillableMetricCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillableMetric {
    pub billable_metric: Box<BillableMetricEndpointObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillableMetricUpdateInput {
    pub billable_metric: BillableMetricUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EventObject {
    pub transaction_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub external_contract_id: Option<String>,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub precise_total_amount_cents: Option<String>,
    pub properties: BTreeMap<String, serde_json::Value>,
    pub timestamp: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EventsPaginated {
    pub events: Vec<EventObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EventInput {
    pub transaction_id: String,
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub external_contract_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub timestamp: Optional<EventInputTimestamp>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub precise_total_amount_cents: Optional<EventInputPreciseTotalAmountCents>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub properties: Optional<BTreeMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EventInputTimestamp {
    Variant1(f64),
    Variant2(String),
}
impl Default for EventInputTimestamp {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EventInputPreciseTotalAmountCents {
    Variant1(f64),
    Variant2(String),
}
impl Default for EventInputPreciseTotalAmountCents {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EventCreateInput {
    pub event: EventCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub event: Box<EventObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EventBatchCreateInput {
    pub events: Vec<EventInput>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EventsCollection {
    pub events: Vec<EventObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CheckoutUrlObject {
    pub lago_customer_id: String,
    pub external_customer_id: String,
    pub payment_provider: String,
    pub payment_provider_code: String,
    pub checkout_url: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CheckoutUrl {
    pub checkout_url: Box<CheckoutUrlObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentMethodObject {
    pub lago_id: String,
    pub lago_customer_id: String,
    pub external_customer_id: String,
    pub is_default: bool,
    #[serde(deserialize_with = "super::required_nullable")]
    pub payment_provider_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub payment_provider_name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub payment_provider_type: Option<String>,
    pub provider_method_id: String,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentMethodsPaginated {
    pub payment_methods: Vec<PaymentMethodObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentMethod {
    pub payment_method: Box<PaymentMethodObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ActivityLogObject {
    pub activity_id: String,
    pub activity_type: String,
    pub activity_source: String,
    pub activity_object: BTreeMap<String, serde_json::Value>,
    pub activity_object_changes: BTreeMap<String, serde_json::Value>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub user_email: Option<String>,
    pub resource_id: String,
    pub resource_type: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub external_customer_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub external_subscription_id: Option<String>,
    pub logged_at: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ActivityLogsPaginated {
    pub activity_logs: Vec<ActivityLogObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ActivityLog {
    pub activity_log: Box<ActivityLogObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ApiLogObject {
    pub request_id: String,
    pub client: String,
    pub http_method: ApiLogObjectHttpMethod,
    pub http_status: i64,
    pub request_origin: String,
    pub request_path: String,
    pub request_body: BTreeMap<String, serde_json::Value>,
    pub request_response: BTreeMap<String, serde_json::Value>,
    pub api_version: String,
    pub logged_at: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ApiLogObjectHttpMethod {
    #[default]
    #[serde(rename = "get")]
    Get,
    #[serde(rename = "post")]
    Post,
    #[serde(rename = "put")]
    Put,
    #[serde(rename = "delete")]
    Delete,
    #[serde(rename = "patch")]
    Patch,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ApiLogsPaginated {
    pub api_logs: Vec<ApiLogObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ApiLog {
    pub api_log: Box<ApiLogObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SecurityLogObject {
    pub log_id: String,
    pub log_type: String,
    pub log_event: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub user_email: Option<String>,
    pub resources: BTreeMap<String, serde_json::Value>,
    pub device_info: BTreeMap<String, serde_json::Value>,
    pub logged_at: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SecurityLogsPaginated {
    pub security_logs: Vec<SecurityLogObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SecurityLog {
    pub security_log: Box<SecurityLogObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum WebhookEndpointObjectEventType {
    #[default]
    #[serde(rename = "add_on.created")]
    AddOnCreated,
    #[serde(rename = "add_on.updated")]
    AddOnUpdated,
    #[serde(rename = "add_on.deleted")]
    AddOnDeleted,
    #[serde(rename = "alert.resolved")]
    AlertResolved,
    #[serde(rename = "alert.triggered")]
    AlertTriggered,
    #[serde(rename = "billable_metric.created")]
    BillableMetricCreated,
    #[serde(rename = "billable_metric.updated")]
    BillableMetricUpdated,
    #[serde(rename = "billable_metric.deleted")]
    BillableMetricDeleted,
    #[serde(rename = "customer.created")]
    CustomerCreated,
    #[serde(rename = "customer.updated")]
    CustomerUpdated,
    #[serde(rename = "customer.accounting_provider_created")]
    CustomerAccountingProviderCreated,
    #[serde(rename = "customer.accounting_provider_error")]
    CustomerAccountingProviderError,
    #[serde(rename = "customer.crm_provider_created")]
    CustomerCrmProviderCreated,
    #[serde(rename = "customer.crm_provider_error")]
    CustomerCrmProviderError,
    #[serde(rename = "customer.payment_provider_created")]
    CustomerPaymentProviderCreated,
    #[serde(rename = "customer.payment_provider_error")]
    CustomerPaymentProviderError,
    #[serde(rename = "customer.checkout_url_generated")]
    CustomerCheckoutUrlGenerated,
    #[serde(rename = "customer.tax_provider_error")]
    CustomerTaxProviderError,
    #[serde(rename = "customer.vies_check")]
    CustomerViesCheck,
    #[serde(rename = "credit_note.created")]
    CreditNoteCreated,
    #[serde(rename = "credit_note.generated")]
    CreditNoteGenerated,
    #[serde(rename = "credit_note.refund_failure")]
    CreditNoteRefundFailure,
    #[serde(rename = "coupon.created")]
    CouponCreated,
    #[serde(rename = "coupon.updated")]
    CouponUpdated,
    #[serde(rename = "coupon.deleted")]
    CouponDeleted,
    #[serde(rename = "coupon.terminated")]
    CouponTerminated,
    #[serde(rename = "dunning_campaign.finished")]
    DunningCampaignFinished,
    #[serde(rename = "event.error")]
    EventError,
    #[serde(rename = "events.errors")]
    EventsErrors,
    #[serde(rename = "feature.created")]
    FeatureCreated,
    #[serde(rename = "feature.updated")]
    FeatureUpdated,
    #[serde(rename = "feature.deleted")]
    FeatureDeleted,
    #[serde(rename = "fee.created")]
    FeeCreated,
    #[serde(rename = "fee.tax_provider_error")]
    FeeTaxProviderError,
    #[serde(rename = "invoice.created")]
    InvoiceCreated,
    #[serde(rename = "invoice.one_off_created")]
    InvoiceOneOffCreated,
    #[serde(rename = "invoice.paid_credit_added")]
    InvoicePaidCreditAdded,
    #[serde(rename = "invoice.generated")]
    InvoiceGenerated,
    #[serde(rename = "invoice.drafted")]
    InvoiceDrafted,
    #[serde(rename = "invoice.ready_to_finalize")]
    InvoiceReadyToFinalize,
    #[serde(rename = "invoice.voided")]
    InvoiceVoided,
    #[serde(rename = "invoice.deleted")]
    InvoiceDeleted,
    #[serde(rename = "invoice.payment_dispute_lost")]
    InvoicePaymentDisputeLost,
    #[serde(rename = "invoice.payment_status_updated")]
    InvoicePaymentStatusUpdated,
    #[serde(rename = "invoice.payment_overdue")]
    InvoicePaymentOverdue,
    #[serde(rename = "invoice.payment_failure")]
    InvoicePaymentFailure,
    #[serde(rename = "invoice.resynced")]
    InvoiceResynced,
    #[serde(rename = "integration.provider_error")]
    IntegrationProviderError,
    #[serde(rename = "order.created")]
    OrderCreated,
    #[serde(rename = "order.executed")]
    OrderExecuted,
    #[serde(rename = "order_form.created")]
    OrderFormCreated,
    #[serde(rename = "order_form.signed")]
    OrderFormSigned,
    #[serde(rename = "order_form.expired")]
    OrderFormExpired,
    #[serde(rename = "order_form.voided")]
    OrderFormVoided,
    #[serde(rename = "payment.succeeded")]
    PaymentSucceeded,
    #[serde(rename = "payment.requires_action")]
    PaymentRequiresAction,
    #[serde(rename = "payment_provider.error")]
    PaymentProviderError,
    #[serde(rename = "payment_receipt.created")]
    PaymentReceiptCreated,
    #[serde(rename = "payment_receipt.generated")]
    PaymentReceiptGenerated,
    #[serde(rename = "payment_request.created")]
    PaymentRequestCreated,
    #[serde(rename = "payment_request.payment_failure")]
    PaymentRequestPaymentFailure,
    #[serde(rename = "payment_request.payment_status_updated")]
    PaymentRequestPaymentStatusUpdated,
    #[serde(rename = "plan.created")]
    PlanCreated,
    #[serde(rename = "plan.updated")]
    PlanUpdated,
    #[serde(rename = "plan.deleted")]
    PlanDeleted,
    #[serde(rename = "product_category.created")]
    ProductCategoryCreated,
    #[serde(rename = "product_category.updated")]
    ProductCategoryUpdated,
    #[serde(rename = "product_category.deleted")]
    ProductCategoryDeleted,
    #[serde(rename = "product.created")]
    ProductCreated,
    #[serde(rename = "product.updated")]
    ProductUpdated,
    #[serde(rename = "product.deleted")]
    ProductDeleted,
    #[serde(rename = "product_filter.created")]
    ProductFilterCreated,
    #[serde(rename = "product_filter.updated")]
    ProductFilterUpdated,
    #[serde(rename = "product_filter.deleted")]
    ProductFilterDeleted,
    #[serde(rename = "rate_card.created")]
    RateCardCreated,
    #[serde(rename = "rate_card.updated")]
    RateCardUpdated,
    #[serde(rename = "rate_card.deleted")]
    RateCardDeleted,
    #[serde(rename = "rate_card_rate.created")]
    RateCardRateCreated,
    #[serde(rename = "rate_card_rate.updated")]
    RateCardRateUpdated,
    #[serde(rename = "rate_card_rate.deleted")]
    RateCardRateDeleted,
    #[serde(rename = "plan_rate_card.created")]
    PlanRateCardCreated,
    #[serde(rename = "plan_rate_card.updated")]
    PlanRateCardUpdated,
    #[serde(rename = "plan_rate_card.deleted")]
    PlanRateCardDeleted,
    #[serde(rename = "contract_rate_card.created")]
    ContractRateCardCreated,
    #[serde(rename = "contract_rate_card.updated")]
    ContractRateCardUpdated,
    #[serde(rename = "contract_rate_card.deleted")]
    ContractRateCardDeleted,
    #[serde(rename = "contract.created")]
    ContractCreated,
    #[serde(rename = "contract.updated")]
    ContractUpdated,
    #[serde(rename = "contract.published")]
    ContractPublished,
    #[serde(rename = "contract.started")]
    ContractStarted,
    #[serde(rename = "contract.terminated")]
    ContractTerminated,
    #[serde(rename = "contract.canceled")]
    ContractCanceled,
    #[serde(rename = "quote.created")]
    QuoteCreated,
    #[serde(rename = "quote.approved")]
    QuoteApproved,
    #[serde(rename = "quote.voided")]
    QuoteVoided,
    #[serde(rename = "subscription.canceled")]
    SubscriptionCanceled,
    #[serde(rename = "subscription.incomplete")]
    SubscriptionIncomplete,
    #[serde(rename = "subscription.terminated")]
    SubscriptionTerminated,
    #[serde(rename = "subscription.started")]
    SubscriptionStarted,
    #[serde(rename = "subscription.updated")]
    SubscriptionUpdated,
    #[serde(rename = "subscription.termination_alert")]
    SubscriptionTerminationAlert,
    #[serde(rename = "subscription.trial_ended")]
    SubscriptionTrialEnded,
    #[serde(rename = "subscription.usage_threshold_reached")]
    SubscriptionUsageThresholdReached,
    #[serde(rename = "wallet.created")]
    WalletCreated,
    #[serde(rename = "wallet.depleted_ongoing_balance")]
    WalletDepletedOngoingBalance,
    #[serde(rename = "wallet.terminated")]
    WalletTerminated,
    #[serde(rename = "wallet.updated")]
    WalletUpdated,
    #[serde(rename = "wallet_transaction.created")]
    WalletTransactionCreated,
    #[serde(rename = "wallet_transaction.updated")]
    WalletTransactionUpdated,
    #[serde(rename = "wallet_transaction.payment_failure")]
    WalletTransactionPaymentFailure,
    #[serde(rename = "plan_entitlement.created")]
    PlanEntitlementCreated,
    #[serde(rename = "plan_entitlement.updated")]
    PlanEntitlementUpdated,
    #[serde(rename = "plan_entitlement.deleted")]
    PlanEntitlementDeleted,
    #[serde(rename = "contract_entitlement.created")]
    ContractEntitlementCreated,
    #[serde(rename = "contract_entitlement.updated")]
    ContractEntitlementUpdated,
    #[serde(rename = "contract_entitlement.deleted")]
    ContractEntitlementDeleted,
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum WebhookEventTypeEnum {
    #[default]
    #[serde(rename = "add_on.created")]
    AddOnCreated,
    #[serde(rename = "add_on.updated")]
    AddOnUpdated,
    #[serde(rename = "add_on.deleted")]
    AddOnDeleted,
    #[serde(rename = "alert.resolved")]
    AlertResolved,
    #[serde(rename = "alert.triggered")]
    AlertTriggered,
    #[serde(rename = "billable_metric.created")]
    BillableMetricCreated,
    #[serde(rename = "billable_metric.updated")]
    BillableMetricUpdated,
    #[serde(rename = "billable_metric.deleted")]
    BillableMetricDeleted,
    #[serde(rename = "customer.created")]
    CustomerCreated,
    #[serde(rename = "customer.updated")]
    CustomerUpdated,
    #[serde(rename = "customer.accounting_provider_created")]
    CustomerAccountingProviderCreated,
    #[serde(rename = "customer.accounting_provider_error")]
    CustomerAccountingProviderError,
    #[serde(rename = "customer.crm_provider_created")]
    CustomerCrmProviderCreated,
    #[serde(rename = "customer.crm_provider_error")]
    CustomerCrmProviderError,
    #[serde(rename = "customer.payment_provider_created")]
    CustomerPaymentProviderCreated,
    #[serde(rename = "customer.payment_provider_error")]
    CustomerPaymentProviderError,
    #[serde(rename = "customer.checkout_url_generated")]
    CustomerCheckoutUrlGenerated,
    #[serde(rename = "customer.tax_provider_error")]
    CustomerTaxProviderError,
    #[serde(rename = "customer.vies_check")]
    CustomerViesCheck,
    #[serde(rename = "credit_note.created")]
    CreditNoteCreated,
    #[serde(rename = "credit_note.generated")]
    CreditNoteGenerated,
    #[serde(rename = "credit_note.refund_failure")]
    CreditNoteRefundFailure,
    #[serde(rename = "coupon.created")]
    CouponCreated,
    #[serde(rename = "coupon.updated")]
    CouponUpdated,
    #[serde(rename = "coupon.deleted")]
    CouponDeleted,
    #[serde(rename = "coupon.terminated")]
    CouponTerminated,
    #[serde(rename = "dunning_campaign.finished")]
    DunningCampaignFinished,
    #[serde(rename = "event.error")]
    EventError,
    #[serde(rename = "events.errors")]
    EventsErrors,
    #[serde(rename = "feature.created")]
    FeatureCreated,
    #[serde(rename = "feature.updated")]
    FeatureUpdated,
    #[serde(rename = "feature.deleted")]
    FeatureDeleted,
    #[serde(rename = "fee.created")]
    FeeCreated,
    #[serde(rename = "fee.tax_provider_error")]
    FeeTaxProviderError,
    #[serde(rename = "invoice.created")]
    InvoiceCreated,
    #[serde(rename = "invoice.one_off_created")]
    InvoiceOneOffCreated,
    #[serde(rename = "invoice.paid_credit_added")]
    InvoicePaidCreditAdded,
    #[serde(rename = "invoice.generated")]
    InvoiceGenerated,
    #[serde(rename = "invoice.drafted")]
    InvoiceDrafted,
    #[serde(rename = "invoice.ready_to_finalize")]
    InvoiceReadyToFinalize,
    #[serde(rename = "invoice.voided")]
    InvoiceVoided,
    #[serde(rename = "invoice.deleted")]
    InvoiceDeleted,
    #[serde(rename = "invoice.payment_dispute_lost")]
    InvoicePaymentDisputeLost,
    #[serde(rename = "invoice.payment_status_updated")]
    InvoicePaymentStatusUpdated,
    #[serde(rename = "invoice.payment_overdue")]
    InvoicePaymentOverdue,
    #[serde(rename = "invoice.payment_failure")]
    InvoicePaymentFailure,
    #[serde(rename = "invoice.resynced")]
    InvoiceResynced,
    #[serde(rename = "integration.provider_error")]
    IntegrationProviderError,
    #[serde(rename = "order.created")]
    OrderCreated,
    #[serde(rename = "order.executed")]
    OrderExecuted,
    #[serde(rename = "order_form.created")]
    OrderFormCreated,
    #[serde(rename = "order_form.signed")]
    OrderFormSigned,
    #[serde(rename = "order_form.expired")]
    OrderFormExpired,
    #[serde(rename = "order_form.voided")]
    OrderFormVoided,
    #[serde(rename = "payment.succeeded")]
    PaymentSucceeded,
    #[serde(rename = "payment.requires_action")]
    PaymentRequiresAction,
    #[serde(rename = "payment_provider.error")]
    PaymentProviderError,
    #[serde(rename = "payment_receipt.created")]
    PaymentReceiptCreated,
    #[serde(rename = "payment_receipt.generated")]
    PaymentReceiptGenerated,
    #[serde(rename = "payment_request.created")]
    PaymentRequestCreated,
    #[serde(rename = "payment_request.payment_failure")]
    PaymentRequestPaymentFailure,
    #[serde(rename = "payment_request.payment_status_updated")]
    PaymentRequestPaymentStatusUpdated,
    #[serde(rename = "plan.created")]
    PlanCreated,
    #[serde(rename = "plan.updated")]
    PlanUpdated,
    #[serde(rename = "plan.deleted")]
    PlanDeleted,
    #[serde(rename = "product_category.created")]
    ProductCategoryCreated,
    #[serde(rename = "product_category.updated")]
    ProductCategoryUpdated,
    #[serde(rename = "product_category.deleted")]
    ProductCategoryDeleted,
    #[serde(rename = "product.created")]
    ProductCreated,
    #[serde(rename = "product.updated")]
    ProductUpdated,
    #[serde(rename = "product.deleted")]
    ProductDeleted,
    #[serde(rename = "product_filter.created")]
    ProductFilterCreated,
    #[serde(rename = "product_filter.updated")]
    ProductFilterUpdated,
    #[serde(rename = "product_filter.deleted")]
    ProductFilterDeleted,
    #[serde(rename = "rate_card.created")]
    RateCardCreated,
    #[serde(rename = "rate_card.updated")]
    RateCardUpdated,
    #[serde(rename = "rate_card.deleted")]
    RateCardDeleted,
    #[serde(rename = "rate_card_rate.created")]
    RateCardRateCreated,
    #[serde(rename = "rate_card_rate.updated")]
    RateCardRateUpdated,
    #[serde(rename = "rate_card_rate.deleted")]
    RateCardRateDeleted,
    #[serde(rename = "plan_rate_card.created")]
    PlanRateCardCreated,
    #[serde(rename = "plan_rate_card.updated")]
    PlanRateCardUpdated,
    #[serde(rename = "plan_rate_card.deleted")]
    PlanRateCardDeleted,
    #[serde(rename = "contract_rate_card.created")]
    ContractRateCardCreated,
    #[serde(rename = "contract_rate_card.updated")]
    ContractRateCardUpdated,
    #[serde(rename = "contract_rate_card.deleted")]
    ContractRateCardDeleted,
    #[serde(rename = "contract.created")]
    ContractCreated,
    #[serde(rename = "contract.updated")]
    ContractUpdated,
    #[serde(rename = "contract.published")]
    ContractPublished,
    #[serde(rename = "contract.started")]
    ContractStarted,
    #[serde(rename = "contract.terminated")]
    ContractTerminated,
    #[serde(rename = "contract.canceled")]
    ContractCanceled,
    #[serde(rename = "quote.created")]
    QuoteCreated,
    #[serde(rename = "quote.approved")]
    QuoteApproved,
    #[serde(rename = "quote.voided")]
    QuoteVoided,
    #[serde(rename = "subscription.canceled")]
    SubscriptionCanceled,
    #[serde(rename = "subscription.incomplete")]
    SubscriptionIncomplete,
    #[serde(rename = "subscription.terminated")]
    SubscriptionTerminated,
    #[serde(rename = "subscription.started")]
    SubscriptionStarted,
    #[serde(rename = "subscription.updated")]
    SubscriptionUpdated,
    #[serde(rename = "subscription.termination_alert")]
    SubscriptionTerminationAlert,
    #[serde(rename = "subscription.trial_ended")]
    SubscriptionTrialEnded,
    #[serde(rename = "subscription.usage_threshold_reached")]
    SubscriptionUsageThresholdReached,
    #[serde(rename = "wallet.created")]
    WalletCreated,
    #[serde(rename = "wallet.depleted_ongoing_balance")]
    WalletDepletedOngoingBalance,
    #[serde(rename = "wallet.terminated")]
    WalletTerminated,
    #[serde(rename = "wallet.updated")]
    WalletUpdated,
    #[serde(rename = "wallet_transaction.created")]
    WalletTransactionCreated,
    #[serde(rename = "wallet_transaction.updated")]
    WalletTransactionUpdated,
    #[serde(rename = "wallet_transaction.payment_failure")]
    WalletTransactionPaymentFailure,
    #[serde(rename = "plan_entitlement.created")]
    PlanEntitlementCreated,
    #[serde(rename = "plan_entitlement.updated")]
    PlanEntitlementUpdated,
    #[serde(rename = "plan_entitlement.deleted")]
    PlanEntitlementDeleted,
    #[serde(rename = "contract_entitlement.created")]
    ContractEntitlementCreated,
    #[serde(rename = "contract_entitlement.updated")]
    ContractEntitlementUpdated,
    #[serde(rename = "contract_entitlement.deleted")]
    ContractEntitlementDeleted,
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookEndpointSigningKeyObject {
    pub lago_id: String,
    pub secret_key: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookEndpointObject {
    pub lago_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub name: Option<String>,
    pub webhook_url: String,
    pub signature_algo: WebhookEndpointObjectSignatureAlgo,
    #[serde(deserialize_with = "super::required_nullable")]
    pub event_types: Option<Vec<WebhookEndpointObjectEventType>>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub signing_keys: Optional<Vec<WebhookEndpointSigningKeyObject>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum WebhookEndpointObjectSignatureAlgo {
    #[default]
    #[serde(rename = "jwt")]
    Jwt,
    #[serde(rename = "hmac")]
    Hmac,
    #[serde(rename = "standard_webhooks")]
    StandardWebhooks,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookEndpointsPaginated {
    pub webhook_endpoints: Vec<WebhookEndpointObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookEndpointBaseInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub webhook_url: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub signature_algo: Optional<WebhookEndpointBaseInputSignatureAlgo>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub event_types: Optional<Vec<WebhookEndpointBaseInputEventTypesItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum WebhookEndpointBaseInputSignatureAlgo {
    #[default]
    #[serde(rename = "standard_webhooks")]
    StandardWebhooks,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum WebhookEndpointBaseInputEventTypesItemVariant1 {
    #[default]
    #[serde(rename = "*")]
    Empty,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum WebhookEndpointBaseInputEventTypesItem {
    Variant1(WebhookEventTypeEnum),
    Variant2(WebhookEndpointBaseInputEventTypesItemVariant1),
}
impl Default for WebhookEndpointBaseInputEventTypesItem {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookEndpointCreateInput {
    pub webhook_endpoint: WebhookEndpointCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookEndpoint {
    pub webhook_endpoint: Box<WebhookEndpointObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookEndpointUpdateInput {
    pub webhook_endpoint: WebhookEndpointUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeaturePrivilegeObject {
    pub lago_id: String,
    pub feature_code: String,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub name: Option<String>,
    pub value_type: FeaturePrivilegeObjectValueType,
    #[serde(deserialize_with = "super::required_nullable")]
    pub select_options: Option<Vec<String>>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum FeaturePrivilegeObjectValueType {
    #[default]
    #[serde(rename = "integer")]
    Integer,
    #[serde(rename = "string")]
    String,
    #[serde(rename = "boolean")]
    Boolean,
    #[serde(rename = "select")]
    Select,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeatureObject {
    pub lago_id: String,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub privileges: Optional<Vec<FeaturePrivilegeObject>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeaturesPaginated {
    pub features: Vec<FeatureObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeaturePrivilegeBaseInput {
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub value_type: Optional<FeaturePrivilegeBaseInputValueType>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub select_options: Optional<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum FeaturePrivilegeBaseInputValueType {
    #[default]
    #[serde(rename = "integer")]
    Integer,
    #[serde(rename = "string")]
    String,
    #[serde(rename = "boolean")]
    Boolean,
    #[serde(rename = "select")]
    Select,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeatureCreateInput {
    pub feature: FeatureCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Feature {
    pub feature: Box<FeatureObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeatureUpdateInput {
    pub feature: FeatureUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeaturePrivilegesCollection {
    pub privileges: Vec<FeaturePrivilegeObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeaturePrivilegeCreateInput {
    pub privilege: FeaturePrivilegeCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeaturePrivilege {
    pub privilege: Box<FeaturePrivilegeObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FeaturePrivilegeUpdateInput {
    pub privilege: FeaturePrivilegeUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletSelectorObjectVariant0 {
    #[serde(rename = "type")]
    pub type_: CatalogWalletSelectorObjectVariant0Type,
    pub code: CatalogWalletSelectorObjectVariant0Code,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CatalogWalletSelectorObjectVariant0Type {
    #[default]
    #[serde(rename = "fee_type")]
    FeeType,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CatalogWalletSelectorObjectVariant0Code {
    #[default]
    #[serde(rename = "fixed")]
    Fixed,
    #[serde(rename = "metered")]
    Metered,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletSelectorObjectVariant1 {
    #[serde(rename = "type")]
    pub type_: CatalogWalletSelectorObjectVariant1Type,
    pub code: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CatalogWalletSelectorObjectVariant1Type {
    #[default]
    #[serde(rename = "product_category")]
    ProductCategory,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletSelectorObjectVariant2 {
    #[serde(rename = "type")]
    pub type_: CatalogWalletSelectorObjectVariant2Type,
    pub code: String,
    pub with_product_filters: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CatalogWalletSelectorObjectVariant2Type {
    #[default]
    #[serde(rename = "product")]
    Product,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletSelectorObjectVariant3 {
    #[serde(rename = "type")]
    pub type_: CatalogWalletSelectorObjectVariant3Type,
    pub code: String,
    pub product_code: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CatalogWalletSelectorObjectVariant3Type {
    #[default]
    #[serde(rename = "product_filters")]
    ProductFilters,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CatalogWalletSelectorObject {
    Variant1(CatalogWalletSelectorObjectVariant0),
    Variant2(CatalogWalletSelectorObjectVariant1),
    Variant3(CatalogWalletSelectorObjectVariant2),
    Variant4(CatalogWalletSelectorObjectVariant3),
    /// A response object introduced after this version of the client.
    #[serde(untagged)]
    Unknown(serde_json::Value),
}
impl Default for CatalogWalletSelectorObject {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletAppliesToObject {
    pub include: Vec<CatalogWalletSelectorObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanWalletObject {
    pub lago_id: String,
    pub plan_code: String,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub invoice_display_name: Option<String>,
    pub currency: String,
    pub tax_application: PlanWalletObjectTaxApplication,
    pub priority: i64,
    #[serde(deserialize_with = "super::required_nullable")]
    pub top_up_min_amount_cents: Option<i64>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub top_up_max_amount_cents: Option<i64>,
    pub applies_to: Box<CatalogWalletAppliesToObject>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub taxes: Optional<Vec<TaxObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<BTreeMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum PlanWalletObjectTaxApplication {
    #[default]
    #[serde(rename = "tax_on_consumption")]
    TaxOnConsumption,
    #[serde(rename = "tax_on_purchase")]
    TaxOnPurchase,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanWalletsPaginated {
    pub plan_wallets: Vec<PlanWalletObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletSelectorInput {
    #[serde(rename = "type")]
    pub type_: CatalogWalletSelectorInputType,
    pub code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub product_code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub with_product_filters: Optional<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CatalogWalletSelectorInputType {
    #[default]
    #[serde(rename = "fee_type")]
    FeeType,
    #[serde(rename = "product_category")]
    ProductCategory,
    #[serde(rename = "product")]
    Product,
    #[serde(rename = "product_filters")]
    ProductFilters,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletAppliesToInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub include: Optional<Vec<CatalogWalletSelectorInput>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanWalletCreateInput {
    pub plan_wallet: PlanWalletCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanWallet {
    pub plan_wallet: Box<PlanWalletObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanWalletUpdateInput {
    pub plan_wallet: PlanWalletUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractWalletObject {
    pub lago_id: String,
    pub lago_contract_id: String,
    pub external_contract_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub contract_code: Option<String>,
    pub external_customer_id: String,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub name: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub invoice_display_name: Option<String>,
    pub currency: String,
    pub tax_application: ContractWalletObjectTaxApplication,
    pub priority: i64,
    #[serde(deserialize_with = "super::required_nullable")]
    pub top_up_min_amount_cents: Option<i64>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub top_up_max_amount_cents: Option<i64>,
    pub applies_to: Box<CatalogWalletAppliesToObject>,
    pub balance_cents: i64,
    pub ongoing_balance_cents: i64,
    #[serde(deserialize_with = "super::required_nullable")]
    pub last_ongoing_balance_sync_at: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub terminated_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub taxes: Optional<Vec<TaxObject>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub metadata: Optional<BTreeMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractWalletObjectTaxApplication {
    #[default]
    #[serde(rename = "tax_on_consumption")]
    TaxOnConsumption,
    #[serde(rename = "tax_on_purchase")]
    TaxOnPurchase,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractWalletsPaginated {
    pub contract_wallets: Vec<ContractWalletObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractWalletCreateInput {
    pub contract_wallet: ContractWalletCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractWallet {
    pub contract_wallet: Box<ContractWalletObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractWalletUpdateInput {
    pub contract_wallet: ContractWalletUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractWalletTransactionObject {
    pub lago_id: String,
    pub lago_wallet_id: String,
    pub wallet_code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_invoice_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_credit_allocation_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub credit_allocation_code: Option<String>,
    pub direction: ContractWalletTransactionObjectDirection,
    pub status: ContractWalletTransactionObjectStatus,
    pub reason: ContractWalletTransactionObjectReason,
    #[serde(deserialize_with = "super::required_nullable")]
    pub allocation_type: Option<ContractWalletTransactionObjectAllocationType>,
    pub currency: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub purchase_amount_cents: Option<i64>,
    pub credit_amount_cents: i64,
    #[serde(deserialize_with = "super::required_nullable")]
    pub remaining_credit_amount_cents: Option<i64>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub priority: Option<i64>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub settled_at: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub failed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractWalletTransactionObjectDirection {
    #[default]
    #[serde(rename = "inbound")]
    Inbound,
    #[serde(rename = "outbound")]
    Outbound,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractWalletTransactionObjectStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "settled")]
    Settled,
    #[serde(rename = "failed")]
    Failed,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractWalletTransactionObjectReason {
    #[default]
    #[serde(rename = "top_up")]
    TopUp,
    #[serde(rename = "credit_allocation")]
    CreditAllocation,
    #[serde(rename = "invoice_void")]
    InvoiceVoid,
    #[serde(rename = "invoice_application")]
    InvoiceApplication,
    #[serde(rename = "void")]
    Void,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractWalletTransactionObjectAllocationType {
    #[default]
    #[serde(rename = "billing_cycle")]
    BillingCycle,
    #[serde(rename = "ongoing_balance")]
    OngoingBalance,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractWalletTransactionsPaginated {
    pub wallet_transactions: Vec<ContractWalletTransactionObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractWalletTransaction {
    pub wallet_transaction: Box<ContractWalletTransactionObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AlertThresholdObject {
    #[serde(deserialize_with = "super::required_nullable")]
    pub code: Option<String>,
    pub value: String,
    pub recurring: bool,
    pub notify_on: Vec<AlertThresholdObjectNotifyOnItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum AlertThresholdObjectNotifyOnItem {
    #[default]
    #[serde(rename = "triggered")]
    Triggered,
    #[serde(rename = "resolved")]
    Resolved,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletAlertObject {
    pub lago_id: String,
    pub lago_wallet_id: String,
    pub wallet_code: String,
    pub currency: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub plan_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub lago_contract_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub external_contract_id: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub contract_code: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub external_customer_id: Option<String>,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub name: Option<String>,
    pub alert_type: CatalogWalletAlertObjectAlertType,
    pub direction: CatalogWalletAlertObjectDirection,
    pub thresholds: Vec<AlertThresholdObject>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub previous_value: Option<String>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub last_processed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CatalogWalletAlertObjectAlertType {
    #[default]
    #[serde(rename = "balance")]
    Balance,
    #[serde(rename = "ongoing_balance")]
    OngoingBalance,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CatalogWalletAlertObjectDirection {
    #[default]
    #[serde(rename = "decreasing")]
    Decreasing,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletAlertsCollection {
    pub alerts: Vec<CatalogWalletAlertObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletAlertThresholdInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    pub value: CatalogWalletAlertThresholdInputValue,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub recurring: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub notify_on: Optional<Vec<CatalogWalletAlertThresholdInputNotifyOnItem>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CatalogWalletAlertThresholdInputValue {
    Variant1(i64),
    Variant2(String),
}
impl Default for CatalogWalletAlertThresholdInputValue {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CatalogWalletAlertThresholdInputNotifyOnItem {
    #[default]
    #[serde(rename = "triggered")]
    Triggered,
    #[serde(rename = "resolved")]
    Resolved,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletAlertCreateInput {
    pub alert: CatalogWalletAlertCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletAlert {
    pub alert: Box<CatalogWalletAlertObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CatalogWalletAlertUpdateInput {
    pub alert: CatalogWalletAlertUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAlertScopeObjectVariant0 {
    #[serde(rename = "type")]
    pub type_: ContractAlertScopeObjectVariant0Type,
    pub product_code: String,
    pub product_filter_codes: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractAlertScopeObjectVariant0Type {
    #[default]
    #[serde(rename = "contract")]
    Contract,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAlertScopeObjectVariant1 {
    #[serde(rename = "type")]
    pub type_: ContractAlertScopeObjectVariant1Type,
    pub product_code: String,
    pub with_product_filters: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractAlertScopeObjectVariant1Type {
    #[default]
    #[serde(rename = "contract")]
    Contract,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ContractAlertScopeObject {
    Variant1(ContractAlertScopeObjectVariant0),
    Variant2(ContractAlertScopeObjectVariant1),
    /// A response object introduced after this version of the client.
    #[serde(untagged)]
    Unknown(serde_json::Value),
}
impl Default for ContractAlertScopeObject {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAlertObject {
    pub lago_id: String,
    pub external_contract_id: String,
    pub code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub name: Option<String>,
    pub alert_type: ContractAlertObjectAlertType,
    pub scope: Vec<ContractAlertScopeObject>,
    pub direction: ContractAlertObjectDirection,
    pub thresholds: Vec<AlertThresholdObject>,
    pub previous_value: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub last_processed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractAlertObjectAlertType {
    #[default]
    #[serde(rename = "usage_amount")]
    UsageAmount,
    #[serde(rename = "usage_units")]
    UsageUnits,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractAlertObjectDirection {
    #[default]
    #[serde(rename = "increasing")]
    Increasing,
    #[serde(rename = "decreasing")]
    Decreasing,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAlertsPaginated {
    pub alerts: Vec<ContractAlertObject>,
    pub meta: Box<CursorPaginationMeta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAlertScopeInput {
    #[serde(rename = "type")]
    pub type_: ContractAlertScopeInputType,
    pub product_code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub product_filter_codes: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub with_product_filters: Optional<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractAlertScopeInputType {
    #[default]
    #[serde(rename = "contract")]
    Contract,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AlertThresholdInput {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub code: Optional<String>,
    pub value: AlertThresholdInputValue,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub recurring: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub notify_on: Optional<Vec<AlertThresholdInputNotifyOnItem>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AlertThresholdInputValue {
    Variant1(f64),
    Variant2(String),
}
impl Default for AlertThresholdInputValue {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum AlertThresholdInputNotifyOnItem {
    #[default]
    #[serde(rename = "triggered")]
    Triggered,
    #[serde(rename = "resolved")]
    Resolved,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAlertCreateInput {
    pub alert: ContractAlertCreate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAlert {
    pub alert: Box<ContractAlertObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractAlertUpdateInput {
    pub alert: ContractAlertUpdate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanEntitlementValueObject {
    pub privilege_code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub value: Option<PlanEntitlementValueObjectValue>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PlanEntitlementValueObjectValue {
    Variant1(String),
    Variant2(i64),
    Variant3(bool),
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}
impl Default for PlanEntitlementValueObjectValue {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanEntitlementObject {
    pub lago_id: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub plan_code: Option<String>,
    pub feature_code: String,
    pub values: Vec<PlanEntitlementValueObject>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanEntitlementsCollection {
    pub plan_entitlements: Vec<PlanEntitlementObject>,
    // Optional while the deprecated whole-map write calls still decode this collection without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Box<CursorPaginationMeta>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EntitlementCreateInput {
    pub entitlement: EntitlementCreateInputEntitlement,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EntitlementCreateInputEntitlement {
    pub feature_code: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub values: Optional<Vec<EntitlementCreateInputEntitlementValuesItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EntitlementCreateInputEntitlementValuesItem {
    pub privilege_code: String,
    pub value: EntitlementCreateInputEntitlementValuesItemValue,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EntitlementCreateInputEntitlementValuesItemValue {
    Variant1(String),
    Variant2(i64),
    Variant3(bool),
}
impl Default for EntitlementCreateInputEntitlementValuesItemValue {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanEntitlementValueInput {
    pub value: PlanEntitlementValueInputValue,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PlanEntitlementValueInputValue {
    Variant1(String),
    Variant2(i64),
    Variant3(bool),
}
impl Default for PlanEntitlementValueInputValue {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

/// Input of the whole-map entitlement routes, which the API no longer serves.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EntitlementsUpdateInput {
    pub entitlements:
        BTreeMap<String, BTreeMap<String, EntitlementsUpdateInputEntitlementsValueValue>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EntitlementsUpdateInputEntitlementsValueValue {
    Variant1(String),
    Variant2(i64),
    Variant3(bool),
}
impl Default for EntitlementsUpdateInputEntitlementsValueValue {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanEntitlement {
    pub plan_entitlement: Box<PlanEntitlementObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractEntitlementValueObject {
    pub privilege_code: String,
    #[serde(deserialize_with = "super::required_nullable")]
    pub value: Option<ContractEntitlementValueObjectValue>,
    #[serde(deserialize_with = "super::required_nullable")]
    pub plan_value: Option<ContractEntitlementValueObjectPlanValue>,
    pub source: ContractEntitlementValueObjectSource,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ContractEntitlementValueObjectValue {
    Variant1(String),
    Variant2(i64),
    Variant3(bool),
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}
impl Default for ContractEntitlementValueObjectValue {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ContractEntitlementValueObjectPlanValue {
    Variant1(String),
    Variant2(i64),
    Variant3(bool),
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}
impl Default for ContractEntitlementValueObjectPlanValue {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractEntitlementValueObjectSource {
    #[default]
    #[serde(rename = "plan")]
    Plan,
    #[serde(rename = "contract")]
    Contract,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractEntitlementObject {
    pub lago_contract_id: String,
    pub feature_code: String,
    pub source: ContractEntitlementObjectSource,
    pub values: Vec<ContractEntitlementValueObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum ContractEntitlementObjectSource {
    #[default]
    #[serde(rename = "plan")]
    Plan,
    #[serde(rename = "contract")]
    Contract,
    /// A response value introduced after this version of the client.
    #[serde(untagged)]
    Unknown(String),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractEntitlementsCollection {
    // The API sends `contract_entitlements`; the field keeps its earlier name so the client still builds.
    #[serde(rename = "contract_entitlements", alias = "entitlements")]
    pub entitlements: Vec<ContractEntitlementObject>,
    // Optional while the deprecated whole-map write calls still decode this collection without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Box<CursorPaginationMeta>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractEntitlement {
    // The API sends `contract_entitlement`; the field keeps its earlier name so the client still builds.
    #[serde(rename = "contract_entitlement", alias = "entitlement")]
    pub entitlement: Box<ContractEntitlementObject>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractEntitlementValueInput {
    pub value: Option<ContractEntitlementValueInputValue>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ContractEntitlementValueInputValue {
    Variant1(String),
    Variant2(i64),
    Variant3(bool),
}
impl Default for ContractEntitlementValueInputValue {
    fn default() -> Self {
        Self::Variant1(Default::default())
    }
}

impl std::fmt::Debug for WebhookEndpointSigningKeyObject {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WebhookEndpointSigningKeyObject")
            .field("lago_id", &self.lago_id)
            .field("secret_key", &"[REDACTED]")
            .field("created_at", &self.created_at)
            .finish()
    }
}
