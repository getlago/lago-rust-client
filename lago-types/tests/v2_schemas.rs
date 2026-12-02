use lago_types::v2::models::*;
use serde_json::Value;

#[test]
fn all_openapi_schema_samples_round_trip() {
    let samples: std::collections::BTreeMap<String, Value> =
        serde_json::from_str(include_str!("v2/schema_samples.json")).unwrap();
    assert_eq!(samples.len(), 188);
    let parsed: TaxObject =
        serde_json::from_value(samples["TaxObject"].clone()).expect("TaxObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["TaxObject"].clone()),
        "TaxObject"
    );
    let parsed: CursorPaginationMeta =
        serde_json::from_value(samples["CursorPaginationMeta"].clone())
            .expect("CursorPaginationMeta");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CursorPaginationMeta"].clone()),
        "CursorPaginationMeta"
    );
    let parsed: TaxesPaginated =
        serde_json::from_value(samples["TaxesPaginated"].clone()).expect("TaxesPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["TaxesPaginated"].clone()),
        "TaxesPaginated"
    );
    let parsed: ApiError = serde_json::from_value(samples["ApiError"].clone()).expect("ApiError");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ApiError"].clone()),
        "ApiError"
    );
    let parsed: TaxBaseInput =
        serde_json::from_value(samples["TaxBaseInput"].clone()).expect("TaxBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["TaxBaseInput"].clone()),
        "TaxBaseInput"
    );
    let parsed: TaxCreateInput =
        serde_json::from_value(samples["TaxCreateInput"].clone()).expect("TaxCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["TaxCreateInput"].clone()),
        "TaxCreateInput"
    );
    let parsed: Tax = serde_json::from_value(samples["Tax"].clone()).expect("Tax");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["Tax"].clone()),
        "Tax"
    );
    let parsed: TaxUpdateInput =
        serde_json::from_value(samples["TaxUpdateInput"].clone()).expect("TaxUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["TaxUpdateInput"].clone()),
        "TaxUpdateInput"
    );
    let parsed: ProductCategoryObject =
        serde_json::from_value(samples["ProductCategoryObject"].clone())
            .expect("ProductCategoryObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductCategoryObject"].clone()),
        "ProductCategoryObject"
    );
    let parsed: ProductCategoriesPaginated =
        serde_json::from_value(samples["ProductCategoriesPaginated"].clone())
            .expect("ProductCategoriesPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductCategoriesPaginated"].clone()),
        "ProductCategoriesPaginated"
    );
    let parsed: ProductCategoryBaseInput =
        serde_json::from_value(samples["ProductCategoryBaseInput"].clone())
            .expect("ProductCategoryBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductCategoryBaseInput"].clone()),
        "ProductCategoryBaseInput"
    );
    let parsed: ProductCategoryCreateInput =
        serde_json::from_value(samples["ProductCategoryCreateInput"].clone())
            .expect("ProductCategoryCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductCategoryCreateInput"].clone()),
        "ProductCategoryCreateInput"
    );
    let parsed: ProductCategory =
        serde_json::from_value(samples["ProductCategory"].clone()).expect("ProductCategory");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductCategory"].clone()),
        "ProductCategory"
    );
    let parsed: ProductCategoryUpdateInput =
        serde_json::from_value(samples["ProductCategoryUpdateInput"].clone())
            .expect("ProductCategoryUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductCategoryUpdateInput"].clone()),
        "ProductCategoryUpdateInput"
    );
    let parsed: BillableMetricObject =
        serde_json::from_value(samples["BillableMetricObject"].clone())
            .expect("BillableMetricObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["BillableMetricObject"].clone()),
        "BillableMetricObject"
    );
    let parsed: ProductObject =
        serde_json::from_value(samples["ProductObject"].clone()).expect("ProductObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductObject"].clone()),
        "ProductObject"
    );
    let parsed: ProductsPaginated =
        serde_json::from_value(samples["ProductsPaginated"].clone()).expect("ProductsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductsPaginated"].clone()),
        "ProductsPaginated"
    );
    let parsed: ProductBaseInput =
        serde_json::from_value(samples["ProductBaseInput"].clone()).expect("ProductBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductBaseInput"].clone()),
        "ProductBaseInput"
    );
    let parsed: ProductCreateInput =
        serde_json::from_value(samples["ProductCreateInput"].clone()).expect("ProductCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductCreateInput"].clone()),
        "ProductCreateInput"
    );
    let parsed: Product = serde_json::from_value(samples["Product"].clone()).expect("Product");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["Product"].clone()),
        "Product"
    );
    let parsed: ProductUpdateInput =
        serde_json::from_value(samples["ProductUpdateInput"].clone()).expect("ProductUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductUpdateInput"].clone()),
        "ProductUpdateInput"
    );
    let parsed: ProductFilterValueObject =
        serde_json::from_value(samples["ProductFilterValueObject"].clone())
            .expect("ProductFilterValueObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductFilterValueObject"].clone()),
        "ProductFilterValueObject"
    );
    let parsed: ProductFilterObject =
        serde_json::from_value(samples["ProductFilterObject"].clone())
            .expect("ProductFilterObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductFilterObject"].clone()),
        "ProductFilterObject"
    );
    let parsed: ProductFiltersPaginated =
        serde_json::from_value(samples["ProductFiltersPaginated"].clone())
            .expect("ProductFiltersPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductFiltersPaginated"].clone()),
        "ProductFiltersPaginated"
    );
    let parsed: ProductFilterValueInput =
        serde_json::from_value(samples["ProductFilterValueInput"].clone())
            .expect("ProductFilterValueInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductFilterValueInput"].clone()),
        "ProductFilterValueInput"
    );
    let parsed: ProductFilterBaseInput =
        serde_json::from_value(samples["ProductFilterBaseInput"].clone())
            .expect("ProductFilterBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductFilterBaseInput"].clone()),
        "ProductFilterBaseInput"
    );
    let parsed: ProductFilterCreateInput =
        serde_json::from_value(samples["ProductFilterCreateInput"].clone())
            .expect("ProductFilterCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductFilterCreateInput"].clone()),
        "ProductFilterCreateInput"
    );
    let parsed: ProductFilter =
        serde_json::from_value(samples["ProductFilter"].clone()).expect("ProductFilter");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductFilter"].clone()),
        "ProductFilter"
    );
    let parsed: ProductFilterUpdateInput =
        serde_json::from_value(samples["ProductFilterUpdateInput"].clone())
            .expect("ProductFilterUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ProductFilterUpdateInput"].clone()),
        "ProductFilterUpdateInput"
    );
    let parsed: RateTierObject =
        serde_json::from_value(samples["RateTierObject"].clone()).expect("RateTierObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateTierObject"].clone()),
        "RateTierObject"
    );
    let parsed: RatePropertiesObject =
        serde_json::from_value(samples["RatePropertiesObject"].clone())
            .expect("RatePropertiesObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RatePropertiesObject"].clone()),
        "RatePropertiesObject"
    );
    let parsed: RateCardRateObject =
        serde_json::from_value(samples["RateCardRateObject"].clone()).expect("RateCardRateObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateCardRateObject"].clone()),
        "RateCardRateObject"
    );
    let parsed: RateCardObject =
        serde_json::from_value(samples["RateCardObject"].clone()).expect("RateCardObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateCardObject"].clone()),
        "RateCardObject"
    );
    let parsed: RateCardsPaginated =
        serde_json::from_value(samples["RateCardsPaginated"].clone()).expect("RateCardsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateCardsPaginated"].clone()),
        "RateCardsPaginated"
    );
    let parsed: RateTierInput =
        serde_json::from_value(samples["RateTierInput"].clone()).expect("RateTierInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateTierInput"].clone()),
        "RateTierInput"
    );
    let parsed: RatePropertiesInput =
        serde_json::from_value(samples["RatePropertiesInput"].clone())
            .expect("RatePropertiesInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RatePropertiesInput"].clone()),
        "RatePropertiesInput"
    );
    let parsed: RateCardRateBaseInput =
        serde_json::from_value(samples["RateCardRateBaseInput"].clone())
            .expect("RateCardRateBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateCardRateBaseInput"].clone()),
        "RateCardRateBaseInput"
    );
    let parsed: RateCardBaseInput =
        serde_json::from_value(samples["RateCardBaseInput"].clone()).expect("RateCardBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateCardBaseInput"].clone()),
        "RateCardBaseInput"
    );
    let parsed: RateCardCreateInput =
        serde_json::from_value(samples["RateCardCreateInput"].clone())
            .expect("RateCardCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateCardCreateInput"].clone()),
        "RateCardCreateInput"
    );
    let parsed: RateCard = serde_json::from_value(samples["RateCard"].clone()).expect("RateCard");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateCard"].clone()),
        "RateCard"
    );
    let parsed: RateCardUpdateInput =
        serde_json::from_value(samples["RateCardUpdateInput"].clone())
            .expect("RateCardUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateCardUpdateInput"].clone()),
        "RateCardUpdateInput"
    );
    let parsed: RateCardRatesCollection =
        serde_json::from_value(samples["RateCardRatesCollection"].clone())
            .expect("RateCardRatesCollection");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateCardRatesCollection"].clone()),
        "RateCardRatesCollection"
    );
    let parsed: RateCardRateCreateInput =
        serde_json::from_value(samples["RateCardRateCreateInput"].clone())
            .expect("RateCardRateCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateCardRateCreateInput"].clone()),
        "RateCardRateCreateInput"
    );
    let parsed: RateCardRate =
        serde_json::from_value(samples["RateCardRate"].clone()).expect("RateCardRate");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateCardRate"].clone()),
        "RateCardRate"
    );
    let parsed: RateCardRateUpdateInput =
        serde_json::from_value(samples["RateCardRateUpdateInput"].clone())
            .expect("RateCardRateUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateCardRateUpdateInput"].clone()),
        "RateCardRateUpdateInput"
    );
    let parsed: CatalogPlanObject =
        serde_json::from_value(samples["CatalogPlanObject"].clone()).expect("CatalogPlanObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CatalogPlanObject"].clone()),
        "CatalogPlanObject"
    );
    let parsed: CatalogPlansPaginated =
        serde_json::from_value(samples["CatalogPlansPaginated"].clone())
            .expect("CatalogPlansPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CatalogPlansPaginated"].clone()),
        "CatalogPlansPaginated"
    );
    let parsed: CatalogPlanBaseInput =
        serde_json::from_value(samples["CatalogPlanBaseInput"].clone())
            .expect("CatalogPlanBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CatalogPlanBaseInput"].clone()),
        "CatalogPlanBaseInput"
    );
    let parsed: CatalogPlanCreateInput =
        serde_json::from_value(samples["CatalogPlanCreateInput"].clone())
            .expect("CatalogPlanCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CatalogPlanCreateInput"].clone()),
        "CatalogPlanCreateInput"
    );
    let parsed: CatalogPlan =
        serde_json::from_value(samples["CatalogPlan"].clone()).expect("CatalogPlan");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CatalogPlan"].clone()),
        "CatalogPlan"
    );
    let parsed: CatalogPlanUpdateInput =
        serde_json::from_value(samples["CatalogPlanUpdateInput"].clone())
            .expect("CatalogPlanUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CatalogPlanUpdateInput"].clone()),
        "CatalogPlanUpdateInput"
    );
    let parsed: PlanAppliedRateCardObject =
        serde_json::from_value(samples["PlanAppliedRateCardObject"].clone())
            .expect("PlanAppliedRateCardObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PlanAppliedRateCardObject"].clone()),
        "PlanAppliedRateCardObject"
    );
    let parsed: PlanAppliedRateCardsPaginated =
        serde_json::from_value(samples["PlanAppliedRateCardsPaginated"].clone())
            .expect("PlanAppliedRateCardsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PlanAppliedRateCardsPaginated"].clone()),
        "PlanAppliedRateCardsPaginated"
    );
    let parsed: RateOverrideInput =
        serde_json::from_value(samples["RateOverrideInput"].clone()).expect("RateOverrideInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateOverrideInput"].clone()),
        "RateOverrideInput"
    );
    let parsed: RatePhaseBaseInput =
        serde_json::from_value(samples["RatePhaseBaseInput"].clone()).expect("RatePhaseBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RatePhaseBaseInput"].clone()),
        "RatePhaseBaseInput"
    );
    let parsed: PlanAppliedRateCardBaseInput =
        serde_json::from_value(samples["PlanAppliedRateCardBaseInput"].clone())
            .expect("PlanAppliedRateCardBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PlanAppliedRateCardBaseInput"].clone()),
        "PlanAppliedRateCardBaseInput"
    );
    let parsed: PlanAppliedRateCardCreateInput =
        serde_json::from_value(samples["PlanAppliedRateCardCreateInput"].clone())
            .expect("PlanAppliedRateCardCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PlanAppliedRateCardCreateInput"].clone()),
        "PlanAppliedRateCardCreateInput"
    );
    let parsed: PlanAppliedRateCard =
        serde_json::from_value(samples["PlanAppliedRateCard"].clone())
            .expect("PlanAppliedRateCard");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PlanAppliedRateCard"].clone()),
        "PlanAppliedRateCard"
    );
    let parsed: PlanAppliedRateCardUpdateInput =
        serde_json::from_value(samples["PlanAppliedRateCardUpdateInput"].clone())
            .expect("PlanAppliedRateCardUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PlanAppliedRateCardUpdateInput"].clone()),
        "PlanAppliedRateCardUpdateInput"
    );
    let parsed: RateOverrideObject =
        serde_json::from_value(samples["RateOverrideObject"].clone()).expect("RateOverrideObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateOverrideObject"].clone()),
        "RateOverrideObject"
    );
    let parsed: RatePhaseObject =
        serde_json::from_value(samples["RatePhaseObject"].clone()).expect("RatePhaseObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RatePhaseObject"].clone()),
        "RatePhaseObject"
    );
    let parsed: PlanRatePhasesCollection =
        serde_json::from_value(samples["PlanRatePhasesCollection"].clone())
            .expect("PlanRatePhasesCollection");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PlanRatePhasesCollection"].clone()),
        "PlanRatePhasesCollection"
    );
    let parsed: RatePhaseCreateInput =
        serde_json::from_value(samples["RatePhaseCreateInput"].clone())
            .expect("RatePhaseCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RatePhaseCreateInput"].clone()),
        "RatePhaseCreateInput"
    );
    let parsed: PlanRatePhase =
        serde_json::from_value(samples["PlanRatePhase"].clone()).expect("PlanRatePhase");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PlanRatePhase"].clone()),
        "PlanRatePhase"
    );
    let parsed: RatePhaseUpdateInput =
        serde_json::from_value(samples["RatePhaseUpdateInput"].clone())
            .expect("RatePhaseUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RatePhaseUpdateInput"].clone()),
        "RatePhaseUpdateInput"
    );
    let parsed: ContractAppliedRateCardObject =
        serde_json::from_value(samples["ContractAppliedRateCardObject"].clone())
            .expect("ContractAppliedRateCardObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractAppliedRateCardObject"].clone()),
        "ContractAppliedRateCardObject"
    );
    let parsed: ContractAppliedRateCardsPaginated =
        serde_json::from_value(samples["ContractAppliedRateCardsPaginated"].clone())
            .expect("ContractAppliedRateCardsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractAppliedRateCardsPaginated"].clone()),
        "ContractAppliedRateCardsPaginated"
    );
    let parsed: ContractAppliedRateCardBaseInput =
        serde_json::from_value(samples["ContractAppliedRateCardBaseInput"].clone())
            .expect("ContractAppliedRateCardBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractAppliedRateCardBaseInput"].clone()),
        "ContractAppliedRateCardBaseInput"
    );
    let parsed: ContractAppliedRateCardCreateInput =
        serde_json::from_value(samples["ContractAppliedRateCardCreateInput"].clone())
            .expect("ContractAppliedRateCardCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractAppliedRateCardCreateInput"].clone()),
        "ContractAppliedRateCardCreateInput"
    );
    let parsed: ContractAppliedRateCard =
        serde_json::from_value(samples["ContractAppliedRateCard"].clone())
            .expect("ContractAppliedRateCard");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractAppliedRateCard"].clone()),
        "ContractAppliedRateCard"
    );
    let parsed: ContractAppliedRateCardUpdateInput =
        serde_json::from_value(samples["ContractAppliedRateCardUpdateInput"].clone())
            .expect("ContractAppliedRateCardUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractAppliedRateCardUpdateInput"].clone()),
        "ContractAppliedRateCardUpdateInput"
    );
    let parsed: ContractRatePhasesCollection =
        serde_json::from_value(samples["ContractRatePhasesCollection"].clone())
            .expect("ContractRatePhasesCollection");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractRatePhasesCollection"].clone()),
        "ContractRatePhasesCollection"
    );
    let parsed: ContractRatePhase =
        serde_json::from_value(samples["ContractRatePhase"].clone()).expect("ContractRatePhase");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractRatePhase"].clone()),
        "ContractRatePhase"
    );
    let parsed: CustomerObject =
        serde_json::from_value(samples["CustomerObject"].clone()).expect("CustomerObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CustomerObject"].clone()),
        "CustomerObject"
    );
    let parsed: InvoiceCustomSectionObject =
        serde_json::from_value(samples["InvoiceCustomSectionObject"].clone())
            .expect("InvoiceCustomSectionObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["InvoiceCustomSectionObject"].clone()),
        "InvoiceCustomSectionObject"
    );
    let parsed: ContractObject =
        serde_json::from_value(samples["ContractObject"].clone()).expect("ContractObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractObject"].clone()),
        "ContractObject"
    );
    let parsed: ContractsPaginated =
        serde_json::from_value(samples["ContractsPaginated"].clone()).expect("ContractsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractsPaginated"].clone()),
        "ContractsPaginated"
    );
    let parsed: ContractBaseInput =
        serde_json::from_value(samples["ContractBaseInput"].clone()).expect("ContractBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractBaseInput"].clone()),
        "ContractBaseInput"
    );
    let parsed: ContractCreateInput =
        serde_json::from_value(samples["ContractCreateInput"].clone())
            .expect("ContractCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractCreateInput"].clone()),
        "ContractCreateInput"
    );
    let parsed: Contract = serde_json::from_value(samples["Contract"].clone()).expect("Contract");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["Contract"].clone()),
        "Contract"
    );
    let parsed: ContractUpdateInput =
        serde_json::from_value(samples["ContractUpdateInput"].clone())
            .expect("ContractUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractUpdateInput"].clone()),
        "ContractUpdateInput"
    );
    let parsed: RateCardUsageObject =
        serde_json::from_value(samples["RateCardUsageObject"].clone())
            .expect("RateCardUsageObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RateCardUsageObject"].clone()),
        "RateCardUsageObject"
    );
    let parsed: ContractUsageObject =
        serde_json::from_value(samples["ContractUsageObject"].clone())
            .expect("ContractUsageObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractUsageObject"].clone()),
        "ContractUsageObject"
    );
    let parsed: ContractUsage =
        serde_json::from_value(samples["ContractUsage"].clone()).expect("ContractUsage");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ContractUsage"].clone()),
        "ContractUsage"
    );
    let parsed: FeePricingUnitDetailsObject =
        serde_json::from_value(samples["FeePricingUnitDetailsObject"].clone())
            .expect("FeePricingUnitDetailsObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["FeePricingUnitDetailsObject"].clone()),
        "FeePricingUnitDetailsObject"
    );
    let parsed: FeeAppliedTaxObject =
        serde_json::from_value(samples["FeeAppliedTaxObject"].clone())
            .expect("FeeAppliedTaxObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["FeeAppliedTaxObject"].clone()),
        "FeeAppliedTaxObject"
    );
    let parsed: InvoiceObject =
        serde_json::from_value(samples["InvoiceObject"].clone()).expect("InvoiceObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["InvoiceObject"].clone()),
        "InvoiceObject"
    );
    let parsed: FeeObject =
        serde_json::from_value(samples["FeeObject"].clone()).expect("FeeObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["FeeObject"].clone()),
        "FeeObject"
    );
    let parsed: InvoiceAppliedTaxObject =
        serde_json::from_value(samples["InvoiceAppliedTaxObject"].clone())
            .expect("InvoiceAppliedTaxObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["InvoiceAppliedTaxObject"].clone()),
        "InvoiceAppliedTaxObject"
    );
    let parsed: AppliedInvoiceCustomSectionObject =
        serde_json::from_value(samples["AppliedInvoiceCustomSectionObject"].clone())
            .expect("AppliedInvoiceCustomSectionObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["AppliedInvoiceCustomSectionObject"].clone()),
        "AppliedInvoiceCustomSectionObject"
    );
    let parsed: ErrorDetailObject =
        serde_json::from_value(samples["ErrorDetailObject"].clone()).expect("ErrorDetailObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ErrorDetailObject"].clone()),
        "ErrorDetailObject"
    );
    let parsed: InvoicesPaginated =
        serde_json::from_value(samples["InvoicesPaginated"].clone()).expect("InvoicesPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["InvoicesPaginated"].clone()),
        "InvoicesPaginated"
    );
    let parsed: Invoice = serde_json::from_value(samples["Invoice"].clone()).expect("Invoice");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["Invoice"].clone()),
        "Invoice"
    );
    let parsed: InvoiceBaseInput =
        serde_json::from_value(samples["InvoiceBaseInput"].clone()).expect("InvoiceBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["InvoiceBaseInput"].clone()),
        "InvoiceBaseInput"
    );
    let parsed: InvoiceUpdateInput =
        serde_json::from_value(samples["InvoiceUpdateInput"].clone()).expect("InvoiceUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["InvoiceUpdateInput"].clone()),
        "InvoiceUpdateInput"
    );
    let parsed: FeesPaginated =
        serde_json::from_value(samples["FeesPaginated"].clone()).expect("FeesPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["FeesPaginated"].clone()),
        "FeesPaginated"
    );
    let parsed: Fee = serde_json::from_value(samples["Fee"].clone()).expect("Fee");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["Fee"].clone()),
        "Fee"
    );
    let parsed: FeeBaseInput =
        serde_json::from_value(samples["FeeBaseInput"].clone()).expect("FeeBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["FeeBaseInput"].clone()),
        "FeeBaseInput"
    );
    let parsed: FeeUpdateInput =
        serde_json::from_value(samples["FeeUpdateInput"].clone()).expect("FeeUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["FeeUpdateInput"].clone()),
        "FeeUpdateInput"
    );
    let parsed: VoidInvoiceInput =
        serde_json::from_value(samples["VoidInvoiceInput"].clone()).expect("VoidInvoiceInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["VoidInvoiceInput"].clone()),
        "VoidInvoiceInput"
    );
    let parsed: ResendEmailInput =
        serde_json::from_value(samples["ResendEmailInput"].clone()).expect("ResendEmailInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ResendEmailInput"].clone()),
        "ResendEmailInput"
    );
    let parsed: PaymentMethodSelectionInput =
        serde_json::from_value(samples["PaymentMethodSelectionInput"].clone())
            .expect("PaymentMethodSelectionInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentMethodSelectionInput"].clone()),
        "PaymentMethodSelectionInput"
    );
    let parsed: RetryInvoicePaymentInput =
        serde_json::from_value(samples["RetryInvoicePaymentInput"].clone())
            .expect("RetryInvoicePaymentInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["RetryInvoicePaymentInput"].clone()),
        "RetryInvoicePaymentInput"
    );
    let parsed: InvoicePaymentUrlObject =
        serde_json::from_value(samples["InvoicePaymentUrlObject"].clone())
            .expect("InvoicePaymentUrlObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["InvoicePaymentUrlObject"].clone()),
        "InvoicePaymentUrlObject"
    );
    let parsed: InvoicePaymentUrl =
        serde_json::from_value(samples["InvoicePaymentUrl"].clone()).expect("InvoicePaymentUrl");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["InvoicePaymentUrl"].clone()),
        "InvoicePaymentUrl"
    );
    let parsed: PaymentObject =
        serde_json::from_value(samples["PaymentObject"].clone()).expect("PaymentObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentObject"].clone()),
        "PaymentObject"
    );
    let parsed: PaymentsPaginated =
        serde_json::from_value(samples["PaymentsPaginated"].clone()).expect("PaymentsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentsPaginated"].clone()),
        "PaymentsPaginated"
    );
    let parsed: PaymentBaseInput =
        serde_json::from_value(samples["PaymentBaseInput"].clone()).expect("PaymentBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentBaseInput"].clone()),
        "PaymentBaseInput"
    );
    let parsed: PaymentCreateInput =
        serde_json::from_value(samples["PaymentCreateInput"].clone()).expect("PaymentCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentCreateInput"].clone()),
        "PaymentCreateInput"
    );
    let parsed: Payment = serde_json::from_value(samples["Payment"].clone()).expect("Payment");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["Payment"].clone()),
        "Payment"
    );
    let parsed: PaymentRequestObject =
        serde_json::from_value(samples["PaymentRequestObject"].clone())
            .expect("PaymentRequestObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentRequestObject"].clone()),
        "PaymentRequestObject"
    );
    let parsed: PaymentRequestsPaginated =
        serde_json::from_value(samples["PaymentRequestsPaginated"].clone())
            .expect("PaymentRequestsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentRequestsPaginated"].clone()),
        "PaymentRequestsPaginated"
    );
    let parsed: PaymentRequestBaseInput =
        serde_json::from_value(samples["PaymentRequestBaseInput"].clone())
            .expect("PaymentRequestBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentRequestBaseInput"].clone()),
        "PaymentRequestBaseInput"
    );
    let parsed: PaymentRequestCreateInput =
        serde_json::from_value(samples["PaymentRequestCreateInput"].clone())
            .expect("PaymentRequestCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentRequestCreateInput"].clone()),
        "PaymentRequestCreateInput"
    );
    let parsed: PaymentRequest =
        serde_json::from_value(samples["PaymentRequest"].clone()).expect("PaymentRequest");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentRequest"].clone()),
        "PaymentRequest"
    );
    let parsed: PaymentReceiptObject =
        serde_json::from_value(samples["PaymentReceiptObject"].clone())
            .expect("PaymentReceiptObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentReceiptObject"].clone()),
        "PaymentReceiptObject"
    );
    let parsed: PaymentReceiptsPaginated =
        serde_json::from_value(samples["PaymentReceiptsPaginated"].clone())
            .expect("PaymentReceiptsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentReceiptsPaginated"].clone()),
        "PaymentReceiptsPaginated"
    );
    let parsed: PaymentReceipt =
        serde_json::from_value(samples["PaymentReceipt"].clone()).expect("PaymentReceipt");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentReceipt"].clone()),
        "PaymentReceipt"
    );
    let parsed: CreditNoteItemObject =
        serde_json::from_value(samples["CreditNoteItemObject"].clone())
            .expect("CreditNoteItemObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CreditNoteItemObject"].clone()),
        "CreditNoteItemObject"
    );
    let parsed: CreditNoteAppliedTaxObject =
        serde_json::from_value(samples["CreditNoteAppliedTaxObject"].clone())
            .expect("CreditNoteAppliedTaxObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CreditNoteAppliedTaxObject"].clone()),
        "CreditNoteAppliedTaxObject"
    );
    let parsed: CreditNoteErrorDetailObject =
        serde_json::from_value(samples["CreditNoteErrorDetailObject"].clone())
            .expect("CreditNoteErrorDetailObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CreditNoteErrorDetailObject"].clone()),
        "CreditNoteErrorDetailObject"
    );
    let parsed: CreditNoteObject =
        serde_json::from_value(samples["CreditNoteObject"].clone()).expect("CreditNoteObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CreditNoteObject"].clone()),
        "CreditNoteObject"
    );
    let parsed: CreditNotesPaginated =
        serde_json::from_value(samples["CreditNotesPaginated"].clone())
            .expect("CreditNotesPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CreditNotesPaginated"].clone()),
        "CreditNotesPaginated"
    );
    let parsed: CreditNoteItemInput =
        serde_json::from_value(samples["CreditNoteItemInput"].clone())
            .expect("CreditNoteItemInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CreditNoteItemInput"].clone()),
        "CreditNoteItemInput"
    );
    let parsed: CreditNoteBaseInput =
        serde_json::from_value(samples["CreditNoteBaseInput"].clone())
            .expect("CreditNoteBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CreditNoteBaseInput"].clone()),
        "CreditNoteBaseInput"
    );
    let parsed: CreditNoteCreateInput =
        serde_json::from_value(samples["CreditNoteCreateInput"].clone())
            .expect("CreditNoteCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CreditNoteCreateInput"].clone()),
        "CreditNoteCreateInput"
    );
    let parsed: CreditNote =
        serde_json::from_value(samples["CreditNote"].clone()).expect("CreditNote");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CreditNote"].clone()),
        "CreditNote"
    );
    let parsed: CreditNoteUpdateInput =
        serde_json::from_value(samples["CreditNoteUpdateInput"].clone())
            .expect("CreditNoteUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CreditNoteUpdateInput"].clone()),
        "CreditNoteUpdateInput"
    );
    let parsed: CreditNoteEstimateInput =
        serde_json::from_value(samples["CreditNoteEstimateInput"].clone())
            .expect("CreditNoteEstimateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CreditNoteEstimateInput"].clone()),
        "CreditNoteEstimateInput"
    );
    let parsed: EstimatedCreditNoteObject =
        serde_json::from_value(samples["EstimatedCreditNoteObject"].clone())
            .expect("EstimatedCreditNoteObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["EstimatedCreditNoteObject"].clone()),
        "EstimatedCreditNoteObject"
    );
    let parsed: EstimatedCreditNote =
        serde_json::from_value(samples["EstimatedCreditNote"].clone())
            .expect("EstimatedCreditNote");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["EstimatedCreditNote"].clone()),
        "EstimatedCreditNote"
    );
    let parsed: MetadataInput =
        serde_json::from_value(samples["MetadataInput"].clone()).expect("MetadataInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["MetadataInput"].clone()),
        "MetadataInput"
    );
    let parsed: Metadata = serde_json::from_value(samples["Metadata"].clone()).expect("Metadata");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["Metadata"].clone()),
        "Metadata"
    );
    let parsed: ShippingAddressObject =
        serde_json::from_value(samples["ShippingAddressObject"].clone())
            .expect("ShippingAddressObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ShippingAddressObject"].clone()),
        "ShippingAddressObject"
    );
    let parsed: CustomerMetadataObject =
        serde_json::from_value(samples["CustomerMetadataObject"].clone())
            .expect("CustomerMetadataObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CustomerMetadataObject"].clone()),
        "CustomerMetadataObject"
    );
    let parsed: IntegrationCustomerObject =
        serde_json::from_value(samples["IntegrationCustomerObject"].clone())
            .expect("IntegrationCustomerObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["IntegrationCustomerObject"].clone()),
        "IntegrationCustomerObject"
    );
    let parsed: CustomerEndpointObject =
        serde_json::from_value(samples["CustomerEndpointObject"].clone())
            .expect("CustomerEndpointObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CustomerEndpointObject"].clone()),
        "CustomerEndpointObject"
    );
    let parsed: CustomersPaginated =
        serde_json::from_value(samples["CustomersPaginated"].clone()).expect("CustomersPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CustomersPaginated"].clone()),
        "CustomersPaginated"
    );
    let parsed: ShippingAddressInput =
        serde_json::from_value(samples["ShippingAddressInput"].clone())
            .expect("ShippingAddressInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ShippingAddressInput"].clone()),
        "ShippingAddressInput"
    );
    let parsed: CustomerBaseInput =
        serde_json::from_value(samples["CustomerBaseInput"].clone()).expect("CustomerBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CustomerBaseInput"].clone()),
        "CustomerBaseInput"
    );
    let parsed: CustomerCreateInput =
        serde_json::from_value(samples["CustomerCreateInput"].clone())
            .expect("CustomerCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CustomerCreateInput"].clone()),
        "CustomerCreateInput"
    );
    let parsed: Customer = serde_json::from_value(samples["Customer"].clone()).expect("Customer");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["Customer"].clone()),
        "Customer"
    );
    let parsed: CustomerUpdateInput =
        serde_json::from_value(samples["CustomerUpdateInput"].clone())
            .expect("CustomerUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CustomerUpdateInput"].clone()),
        "CustomerUpdateInput"
    );
    let parsed: OrganizationObject =
        serde_json::from_value(samples["OrganizationObject"].clone()).expect("OrganizationObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["OrganizationObject"].clone()),
        "OrganizationObject"
    );
    let parsed: Organization =
        serde_json::from_value(samples["Organization"].clone()).expect("Organization");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["Organization"].clone()),
        "Organization"
    );
    let parsed: OrganizationUpdateInput =
        serde_json::from_value(samples["OrganizationUpdateInput"].clone())
            .expect("OrganizationUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["OrganizationUpdateInput"].clone()),
        "OrganizationUpdateInput"
    );
    let parsed: BillingEntityObject =
        serde_json::from_value(samples["BillingEntityObject"].clone())
            .expect("BillingEntityObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["BillingEntityObject"].clone()),
        "BillingEntityObject"
    );
    let parsed: BillingEntitiesPaginated =
        serde_json::from_value(samples["BillingEntitiesPaginated"].clone())
            .expect("BillingEntitiesPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["BillingEntitiesPaginated"].clone()),
        "BillingEntitiesPaginated"
    );
    let parsed: BillingEntityBaseInput =
        serde_json::from_value(samples["BillingEntityBaseInput"].clone())
            .expect("BillingEntityBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["BillingEntityBaseInput"].clone()),
        "BillingEntityBaseInput"
    );
    let parsed: BillingEntityCreateInput =
        serde_json::from_value(samples["BillingEntityCreateInput"].clone())
            .expect("BillingEntityCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["BillingEntityCreateInput"].clone()),
        "BillingEntityCreateInput"
    );
    let parsed: BillingEntity =
        serde_json::from_value(samples["BillingEntity"].clone()).expect("BillingEntity");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["BillingEntity"].clone()),
        "BillingEntity"
    );
    let parsed: BillingEntityUpdateInput =
        serde_json::from_value(samples["BillingEntityUpdateInput"].clone())
            .expect("BillingEntityUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["BillingEntityUpdateInput"].clone()),
        "BillingEntityUpdateInput"
    );
    let parsed: BillableMetricFilterObject =
        serde_json::from_value(samples["BillableMetricFilterObject"].clone())
            .expect("BillableMetricFilterObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["BillableMetricFilterObject"].clone()),
        "BillableMetricFilterObject"
    );
    let parsed: BillableMetricEndpointObject =
        serde_json::from_value(samples["BillableMetricEndpointObject"].clone())
            .expect("BillableMetricEndpointObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["BillableMetricEndpointObject"].clone()),
        "BillableMetricEndpointObject"
    );
    let parsed: BillableMetricsPaginated =
        serde_json::from_value(samples["BillableMetricsPaginated"].clone())
            .expect("BillableMetricsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["BillableMetricsPaginated"].clone()),
        "BillableMetricsPaginated"
    );
    let parsed: BillableMetricBaseInput =
        serde_json::from_value(samples["BillableMetricBaseInput"].clone())
            .expect("BillableMetricBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["BillableMetricBaseInput"].clone()),
        "BillableMetricBaseInput"
    );
    let parsed: BillableMetricCreateInput =
        serde_json::from_value(samples["BillableMetricCreateInput"].clone())
            .expect("BillableMetricCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["BillableMetricCreateInput"].clone()),
        "BillableMetricCreateInput"
    );
    let parsed: BillableMetric =
        serde_json::from_value(samples["BillableMetric"].clone()).expect("BillableMetric");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["BillableMetric"].clone()),
        "BillableMetric"
    );
    let parsed: BillableMetricUpdateInput =
        serde_json::from_value(samples["BillableMetricUpdateInput"].clone())
            .expect("BillableMetricUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["BillableMetricUpdateInput"].clone()),
        "BillableMetricUpdateInput"
    );
    let parsed: EventObject =
        serde_json::from_value(samples["EventObject"].clone()).expect("EventObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["EventObject"].clone()),
        "EventObject"
    );
    let parsed: EventsPaginated =
        serde_json::from_value(samples["EventsPaginated"].clone()).expect("EventsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["EventsPaginated"].clone()),
        "EventsPaginated"
    );
    let parsed: EventInput =
        serde_json::from_value(samples["EventInput"].clone()).expect("EventInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["EventInput"].clone()),
        "EventInput"
    );
    let parsed: EventCreateInput =
        serde_json::from_value(samples["EventCreateInput"].clone()).expect("EventCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["EventCreateInput"].clone()),
        "EventCreateInput"
    );
    let parsed: Event = serde_json::from_value(samples["Event"].clone()).expect("Event");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["Event"].clone()),
        "Event"
    );
    let parsed: EventBatchCreateInput =
        serde_json::from_value(samples["EventBatchCreateInput"].clone())
            .expect("EventBatchCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["EventBatchCreateInput"].clone()),
        "EventBatchCreateInput"
    );
    let parsed: EventsCollection =
        serde_json::from_value(samples["EventsCollection"].clone()).expect("EventsCollection");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["EventsCollection"].clone()),
        "EventsCollection"
    );
    let parsed: CheckoutUrlObject =
        serde_json::from_value(samples["CheckoutUrlObject"].clone()).expect("CheckoutUrlObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CheckoutUrlObject"].clone()),
        "CheckoutUrlObject"
    );
    let parsed: CheckoutUrl =
        serde_json::from_value(samples["CheckoutUrl"].clone()).expect("CheckoutUrl");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["CheckoutUrl"].clone()),
        "CheckoutUrl"
    );
    let parsed: PaymentMethodObject =
        serde_json::from_value(samples["PaymentMethodObject"].clone())
            .expect("PaymentMethodObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentMethodObject"].clone()),
        "PaymentMethodObject"
    );
    let parsed: PaymentMethodsPaginated =
        serde_json::from_value(samples["PaymentMethodsPaginated"].clone())
            .expect("PaymentMethodsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentMethodsPaginated"].clone()),
        "PaymentMethodsPaginated"
    );
    let parsed: PaymentMethod =
        serde_json::from_value(samples["PaymentMethod"].clone()).expect("PaymentMethod");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["PaymentMethod"].clone()),
        "PaymentMethod"
    );
    let parsed: ActivityLogObject =
        serde_json::from_value(samples["ActivityLogObject"].clone()).expect("ActivityLogObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ActivityLogObject"].clone()),
        "ActivityLogObject"
    );
    let parsed: ActivityLogsPaginated =
        serde_json::from_value(samples["ActivityLogsPaginated"].clone())
            .expect("ActivityLogsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ActivityLogsPaginated"].clone()),
        "ActivityLogsPaginated"
    );
    let parsed: ActivityLog =
        serde_json::from_value(samples["ActivityLog"].clone()).expect("ActivityLog");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ActivityLog"].clone()),
        "ActivityLog"
    );
    let parsed: ApiLogObject =
        serde_json::from_value(samples["ApiLogObject"].clone()).expect("ApiLogObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ApiLogObject"].clone()),
        "ApiLogObject"
    );
    let parsed: ApiLogsPaginated =
        serde_json::from_value(samples["ApiLogsPaginated"].clone()).expect("ApiLogsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ApiLogsPaginated"].clone()),
        "ApiLogsPaginated"
    );
    let parsed: ApiLog = serde_json::from_value(samples["ApiLog"].clone()).expect("ApiLog");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["ApiLog"].clone()),
        "ApiLog"
    );
    let parsed: SecurityLogObject =
        serde_json::from_value(samples["SecurityLogObject"].clone()).expect("SecurityLogObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["SecurityLogObject"].clone()),
        "SecurityLogObject"
    );
    let parsed: SecurityLogsPaginated =
        serde_json::from_value(samples["SecurityLogsPaginated"].clone())
            .expect("SecurityLogsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["SecurityLogsPaginated"].clone()),
        "SecurityLogsPaginated"
    );
    let parsed: SecurityLog =
        serde_json::from_value(samples["SecurityLog"].clone()).expect("SecurityLog");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["SecurityLog"].clone()),
        "SecurityLog"
    );
    let parsed: WebhookEventTypeEnum =
        serde_json::from_value(samples["WebhookEventTypeEnum"].clone())
            .expect("WebhookEventTypeEnum");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["WebhookEventTypeEnum"].clone()),
        "WebhookEventTypeEnum"
    );
    let parsed: WebhookEndpointSigningKeyObject =
        serde_json::from_value(samples["WebhookEndpointSigningKeyObject"].clone())
            .expect("WebhookEndpointSigningKeyObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["WebhookEndpointSigningKeyObject"].clone()),
        "WebhookEndpointSigningKeyObject"
    );
    let parsed: WebhookEndpointObject =
        serde_json::from_value(samples["WebhookEndpointObject"].clone())
            .expect("WebhookEndpointObject");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["WebhookEndpointObject"].clone()),
        "WebhookEndpointObject"
    );
    let parsed: WebhookEndpointsPaginated =
        serde_json::from_value(samples["WebhookEndpointsPaginated"].clone())
            .expect("WebhookEndpointsPaginated");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["WebhookEndpointsPaginated"].clone()),
        "WebhookEndpointsPaginated"
    );
    let parsed: WebhookEndpointBaseInput =
        serde_json::from_value(samples["WebhookEndpointBaseInput"].clone())
            .expect("WebhookEndpointBaseInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["WebhookEndpointBaseInput"].clone()),
        "WebhookEndpointBaseInput"
    );
    let parsed: WebhookEndpointCreateInput =
        serde_json::from_value(samples["WebhookEndpointCreateInput"].clone())
            .expect("WebhookEndpointCreateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["WebhookEndpointCreateInput"].clone()),
        "WebhookEndpointCreateInput"
    );
    let parsed: WebhookEndpoint =
        serde_json::from_value(samples["WebhookEndpoint"].clone()).expect("WebhookEndpoint");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["WebhookEndpoint"].clone()),
        "WebhookEndpoint"
    );
    let parsed: WebhookEndpointUpdateInput =
        serde_json::from_value(samples["WebhookEndpointUpdateInput"].clone())
            .expect("WebhookEndpointUpdateInput");
    assert_eq!(
        normalize(serde_json::to_value(parsed).unwrap()),
        normalize(samples["WebhookEndpointUpdateInput"].clone()),
        "WebhookEndpointUpdateInput"
    );
}

// JSON numbers such as 20 and 20.0 have the same schema value.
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
