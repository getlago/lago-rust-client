// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3, resynced with the
// entitlement routes of the current spec.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct ContractEntitlement<'a> {
    pub(super) client: &'a Client,
    pub(super) contract_external_id: String,
}
impl ContractEntitlement<'_> {
    /// Calls GET /contracts/{contract_external_id}/entitlements.
    ///
    /// Returns one page. Pass `limit`, `after`, `before` or `include_total_count` in `options`
    /// and follow `meta.next_cursor` to read the whole list.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::ContractEntitlementsCollection> {
        self.client
            .request(
                "GET",
                "/contracts/{contract_external_id}/entitlements",
                &[("contract_external_id", self.contract_external_id.as_str())],
                options,
                None,
            )
            .await
    }

    /// Calls POST /contracts/{contract_external_id}/entitlements.
    ///
    /// Grants one feature with the values of its privileges.
    pub async fn create(
        &self,
        input: &models::EntitlementCreateInputEntitlement,
        options: Option<&Query>,
    ) -> Result<models::ContractEntitlementObject> {
        let response: models::ContractEntitlement = self
            .client
            .request(
                "POST",
                "/contracts/{contract_external_id}/entitlements",
                &[("contract_external_id", self.contract_external_id.as_str())],
                options,
                Some(super::body("entitlement", input)?),
            )
            .await?;
        Ok(*response.entitlement)
    }

    /// Calls GET /contracts/{contract_external_id}/entitlements/{feature_code}.
    pub async fn get(
        &self,
        feature_code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractEntitlementObject> {
        let response: models::ContractEntitlement = self
            .client
            .request(
                "GET",
                "/contracts/{contract_external_id}/entitlements/{feature_code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("feature_code", feature_code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.entitlement)
    }

    /// Calls DELETE /contracts/{contract_external_id}/entitlements/{feature_code}.
    pub async fn delete(
        &self,
        feature_code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractEntitlementObject> {
        let response: models::ContractEntitlement = self
            .client
            .request(
                "DELETE",
                "/contracts/{contract_external_id}/entitlements/{feature_code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("feature_code", feature_code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.entitlement)
    }

    /// Calls PUT /contracts/{contract_external_id}/entitlements/{feature_code}/values/{privilege_code}.
    pub async fn update_value(
        &self,
        input: &models::ContractEntitlementValueInput,
        feature_code: &str,
        privilege_code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractEntitlementObject> {
        let response: models::ContractEntitlement = self
            .client
            .request(
                "PUT",
                "/contracts/{contract_external_id}/entitlements/{feature_code}/values/{privilege_code}",
                &[("contract_external_id", self.contract_external_id.as_str()), ("feature_code", feature_code), ("privilege_code", privilege_code)],
                options,
                Some(serde_json::to_value(input)?),
            )
            .await?;
        Ok(*response.entitlement)
    }

    /// Calls PATCH /contracts/{contract_external_id}/entitlements/{feature_code}/values/{privilege_code}.
    pub async fn patch_value(
        &self,
        input: &models::ContractEntitlementValueInput,
        feature_code: &str,
        privilege_code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractEntitlementObject> {
        let response: models::ContractEntitlement = self
            .client
            .request(
                "PATCH",
                "/contracts/{contract_external_id}/entitlements/{feature_code}/values/{privilege_code}",
                &[("contract_external_id", self.contract_external_id.as_str()), ("feature_code", feature_code), ("privilege_code", privilege_code)],
                options,
                Some(serde_json::to_value(input)?),
            )
            .await?;
        Ok(*response.entitlement)
    }

    /// Calls DELETE /contracts/{contract_external_id}/entitlements/{feature_code}/values/{privilege_code}.
    pub async fn delete_value(
        &self,
        feature_code: &str,
        privilege_code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractEntitlementObject> {
        let response: models::ContractEntitlement = self
            .client
            .request(
                "DELETE",
                "/contracts/{contract_external_id}/entitlements/{feature_code}/values/{privilege_code}",
                &[("contract_external_id", self.contract_external_id.as_str()), ("feature_code", feature_code), ("privilege_code", privilege_code)],
                options,
                None,
            )
            .await?;
        Ok(*response.entitlement)
    }
}
