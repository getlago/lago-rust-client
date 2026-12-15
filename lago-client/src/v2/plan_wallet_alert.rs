// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct PlanWalletAlert<'a> {
    pub(super) client: &'a Client,
    pub(super) plan_code: String,
    pub(super) wallet_code: String,
}
impl PlanWalletAlert<'_> {
    /// Calls GET /plans/{plan_code}/wallets/{wallet_code}/alerts.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::CatalogWalletAlertsCollection> {
        self.client
            .request(
                "GET",
                "/plans/{plan_code}/wallets/{wallet_code}/alerts",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    ("wallet_code", self.wallet_code.as_str()),
                ],
                options,
                None,
            )
            .await
    }

    /// Calls POST /plans/{plan_code}/wallets/{wallet_code}/alerts.
    pub async fn create(
        &self,
        input: &models::CatalogWalletAlertCreate,
        options: Option<&Query>,
    ) -> Result<models::CatalogWalletAlertObject> {
        let response: models::CatalogWalletAlert = self
            .client
            .request(
                "POST",
                "/plans/{plan_code}/wallets/{wallet_code}/alerts",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    ("wallet_code", self.wallet_code.as_str()),
                ],
                options,
                Some(super::body("alert", input)?),
            )
            .await?;
        Ok(*response.alert)
    }

    /// Calls GET /plans/{plan_code}/wallets/{wallet_code}/alerts/{code}.
    pub async fn get(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::CatalogWalletAlertObject> {
        let response: models::CatalogWalletAlert = self
            .client
            .request(
                "GET",
                "/plans/{plan_code}/wallets/{wallet_code}/alerts/{code}",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    ("wallet_code", self.wallet_code.as_str()),
                    ("code", code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.alert)
    }

    /// Calls PUT /plans/{plan_code}/wallets/{wallet_code}/alerts/{code}.
    pub async fn update(
        &self,
        input: &models::CatalogWalletAlertUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::CatalogWalletAlertObject> {
        let response: models::CatalogWalletAlert = self
            .client
            .request(
                "PUT",
                "/plans/{plan_code}/wallets/{wallet_code}/alerts/{code}",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    ("wallet_code", self.wallet_code.as_str()),
                    ("code", code),
                ],
                options,
                Some(super::body("alert", input)?),
            )
            .await?;
        Ok(*response.alert)
    }

    /// Calls PATCH /plans/{plan_code}/wallets/{wallet_code}/alerts/{code}.
    pub async fn patch(
        &self,
        input: &models::CatalogWalletAlertUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::CatalogWalletAlertObject> {
        let response: models::CatalogWalletAlert = self
            .client
            .request(
                "PATCH",
                "/plans/{plan_code}/wallets/{wallet_code}/alerts/{code}",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    ("wallet_code", self.wallet_code.as_str()),
                    ("code", code),
                ],
                options,
                Some(super::body("alert", input)?),
            )
            .await?;
        Ok(*response.alert)
    }

    /// Calls DELETE /plans/{plan_code}/wallets/{wallet_code}/alerts/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::CatalogWalletAlertObject> {
        let response: models::CatalogWalletAlert = self
            .client
            .request(
                "DELETE",
                "/plans/{plan_code}/wallets/{wallet_code}/alerts/{code}",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    ("wallet_code", self.wallet_code.as_str()),
                    ("code", code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.alert)
    }
}
