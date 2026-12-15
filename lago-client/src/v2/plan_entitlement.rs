// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct PlanEntitlement<'a> {
    pub(super) client: &'a Client,
    pub(super) plan_code: String,
}
impl PlanEntitlement<'_> {
    /// Calls GET /plans/{plan_code}/entitlements.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::PlanEntitlementsCollection> {
        self.client
            .request(
                "GET",
                "/plans/{plan_code}/entitlements",
                &[("plan_code", self.plan_code.as_str())],
                options,
                None,
            )
            .await
    }

    /// Calls POST /plans/{plan_code}/entitlements.
    pub async fn replace(
        &self,
        input: &models::EntitlementsUpdateInput,
        options: Option<&Query>,
    ) -> Result<Vec<models::PlanEntitlementObject>> {
        let response: models::PlanEntitlementsCollection = self
            .client
            .request(
                "POST",
                "/plans/{plan_code}/entitlements",
                &[("plan_code", self.plan_code.as_str())],
                options,
                Some(serde_json::to_value(input)?),
            )
            .await?;
        Ok(response.plan_entitlements)
    }

    /// Calls PATCH /plans/{plan_code}/entitlements.
    pub async fn update(
        &self,
        input: &models::EntitlementsUpdateInput,
        options: Option<&Query>,
    ) -> Result<Vec<models::PlanEntitlementObject>> {
        let response: models::PlanEntitlementsCollection = self
            .client
            .request(
                "PATCH",
                "/plans/{plan_code}/entitlements",
                &[("plan_code", self.plan_code.as_str())],
                options,
                Some(serde_json::to_value(input)?),
            )
            .await?;
        Ok(response.plan_entitlements)
    }

    /// Calls GET /plans/{plan_code}/entitlements/{code}.
    pub async fn get(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanEntitlementObject> {
        let response: models::PlanEntitlement = self
            .client
            .request(
                "GET",
                "/plans/{plan_code}/entitlements/{code}",
                &[("plan_code", self.plan_code.as_str()), ("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.plan_entitlement)
    }

    /// Calls DELETE /plans/{plan_code}/entitlements/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanEntitlementObject> {
        let response: models::PlanEntitlement = self
            .client
            .request(
                "DELETE",
                "/plans/{plan_code}/entitlements/{code}",
                &[("plan_code", self.plan_code.as_str()), ("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.plan_entitlement)
    }

    /// Calls DELETE /plans/{plan_code}/entitlements/{code}/privileges/{privilege_code}.
    pub async fn delete_privilege(
        &self,
        code: &str,
        privilege_code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanEntitlementObject> {
        let response: models::PlanEntitlement = self
            .client
            .request(
                "DELETE",
                "/plans/{plan_code}/entitlements/{code}/privileges/{privilege_code}",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    ("code", code),
                    ("privilege_code", privilege_code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.plan_entitlement)
    }
}
