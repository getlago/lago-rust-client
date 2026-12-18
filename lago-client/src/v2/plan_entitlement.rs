// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3, resynced with the
// entitlement routes of the current spec.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct PlanEntitlement<'a> {
    pub(super) client: &'a Client,
    pub(super) plan_code: String,
}
impl PlanEntitlement<'_> {
    /// Calls GET /plans/{plan_code}/entitlements.
    ///
    /// Returns one page. Pass `limit`, `after`, `before` or `include_total_count` in `options`
    /// and follow `meta.next_cursor` to read the whole list.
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
    ///
    /// Grants one feature with the values of its privileges.
    pub async fn create(
        &self,
        input: &models::EntitlementCreateInputEntitlement,
        options: Option<&Query>,
    ) -> Result<models::PlanEntitlementObject> {
        let response: models::PlanEntitlement = self
            .client
            .request(
                "POST",
                "/plans/{plan_code}/entitlements",
                &[("plan_code", self.plan_code.as_str())],
                options,
                Some(super::body("entitlement", input)?),
            )
            .await?;
        Ok(*response.plan_entitlement)
    }

    /// Calls GET /plans/{plan_code}/entitlements/{feature_code}.
    pub async fn get(
        &self,
        feature_code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanEntitlementObject> {
        let response: models::PlanEntitlement = self
            .client
            .request(
                "GET",
                "/plans/{plan_code}/entitlements/{feature_code}",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    ("feature_code", feature_code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.plan_entitlement)
    }

    /// Calls DELETE /plans/{plan_code}/entitlements/{feature_code}.
    pub async fn delete(
        &self,
        feature_code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanEntitlementObject> {
        let response: models::PlanEntitlement = self
            .client
            .request(
                "DELETE",
                "/plans/{plan_code}/entitlements/{feature_code}",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    ("feature_code", feature_code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.plan_entitlement)
    }

    /// Calls PUT /plans/{plan_code}/entitlements/{feature_code}/values/{privilege_code}.
    pub async fn update_value(
        &self,
        input: &models::PlanEntitlementValueInput,
        feature_code: &str,
        privilege_code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanEntitlementObject> {
        let response: models::PlanEntitlement = self
            .client
            .request(
                "PUT",
                "/plans/{plan_code}/entitlements/{feature_code}/values/{privilege_code}",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    ("feature_code", feature_code),
                    ("privilege_code", privilege_code),
                ],
                options,
                Some(serde_json::to_value(input)?),
            )
            .await?;
        Ok(*response.plan_entitlement)
    }

    /// Calls PATCH /plans/{plan_code}/entitlements/{feature_code}/values/{privilege_code}.
    pub async fn patch_value(
        &self,
        input: &models::PlanEntitlementValueInput,
        feature_code: &str,
        privilege_code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanEntitlementObject> {
        let response: models::PlanEntitlement = self
            .client
            .request(
                "PATCH",
                "/plans/{plan_code}/entitlements/{feature_code}/values/{privilege_code}",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    ("feature_code", feature_code),
                    ("privilege_code", privilege_code),
                ],
                options,
                Some(serde_json::to_value(input)?),
            )
            .await?;
        Ok(*response.plan_entitlement)
    }

    /// Calls DELETE /plans/{plan_code}/entitlements/{feature_code}/values/{privilege_code}.
    pub async fn delete_value(
        &self,
        feature_code: &str,
        privilege_code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanEntitlementObject> {
        let response: models::PlanEntitlement = self
            .client
            .request(
                "DELETE",
                "/plans/{plan_code}/entitlements/{feature_code}/values/{privilege_code}",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    ("feature_code", feature_code),
                    ("privilege_code", privilege_code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.plan_entitlement)
    }
}
