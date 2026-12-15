// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct ContractEntitlement<'a> {
    pub(super) client: &'a Client,
    pub(super) contract_external_id: String,
}
impl ContractEntitlement<'_> {
    /// Calls GET /contracts/{contract_external_id}/entitlements.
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

    /// Calls PATCH /contracts/{contract_external_id}/entitlements.
    pub async fn update(
        &self,
        input: &models::EntitlementsUpdateInput,
        options: Option<&Query>,
    ) -> Result<Vec<models::ContractEntitlementObject>> {
        let response: models::ContractEntitlementsCollection = self
            .client
            .request(
                "PATCH",
                "/contracts/{contract_external_id}/entitlements",
                &[("contract_external_id", self.contract_external_id.as_str())],
                options,
                Some(serde_json::to_value(input)?),
            )
            .await?;
        Ok(response.entitlements)
    }

    /// Calls DELETE /contracts/{contract_external_id}/entitlements/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractEntitlementObject> {
        let response: models::ContractEntitlement = self
            .client
            .request(
                "DELETE",
                "/contracts/{contract_external_id}/entitlements/{code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("code", code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.entitlement)
    }

    /// Calls DELETE /contracts/{contract_external_id}/entitlements/{code}/privileges/{privilege_code}.
    pub async fn delete_privilege(
        &self,
        code: &str,
        privilege_code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractEntitlementObject> {
        let response: models::ContractEntitlement = self
            .client
            .request(
                "DELETE",
                "/contracts/{contract_external_id}/entitlements/{code}/privileges/{privilege_code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("code", code),
                    ("privilege_code", privilege_code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.entitlement)
    }
}
