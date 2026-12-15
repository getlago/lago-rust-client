// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct PlanWallet<'a> {
    pub(super) client: &'a Client,
    pub(super) plan_code: String,
}
impl PlanWallet<'_> {
    /// Calls GET /plans/{plan_code}/wallets.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::PlanWalletsPaginated> {
        self.client
            .request(
                "GET",
                "/plans/{plan_code}/wallets",
                &[("plan_code", self.plan_code.as_str())],
                options,
                None,
            )
            .await
    }

    /// Calls POST /plans/{plan_code}/wallets.
    pub async fn create(
        &self,
        input: &models::PlanWalletCreate,
        options: Option<&Query>,
    ) -> Result<models::PlanWalletObject> {
        let response: models::PlanWallet = self
            .client
            .request(
                "POST",
                "/plans/{plan_code}/wallets",
                &[("plan_code", self.plan_code.as_str())],
                options,
                Some(super::body("plan_wallet", input)?),
            )
            .await?;
        Ok(*response.plan_wallet)
    }

    /// Calls GET /plans/{plan_code}/wallets/{code}.
    pub async fn get(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanWalletObject> {
        let response: models::PlanWallet = self
            .client
            .request(
                "GET",
                "/plans/{plan_code}/wallets/{code}",
                &[("plan_code", self.plan_code.as_str()), ("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.plan_wallet)
    }

    /// Calls PUT /plans/{plan_code}/wallets/{code}.
    pub async fn update(
        &self,
        input: &models::PlanWalletUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanWalletObject> {
        let response: models::PlanWallet = self
            .client
            .request(
                "PUT",
                "/plans/{plan_code}/wallets/{code}",
                &[("plan_code", self.plan_code.as_str()), ("code", code)],
                options,
                Some(super::body("plan_wallet", input)?),
            )
            .await?;
        Ok(*response.plan_wallet)
    }

    /// Calls PATCH /plans/{plan_code}/wallets/{code}.
    pub async fn patch(
        &self,
        input: &models::PlanWalletUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanWalletObject> {
        let response: models::PlanWallet = self
            .client
            .request(
                "PATCH",
                "/plans/{plan_code}/wallets/{code}",
                &[("plan_code", self.plan_code.as_str()), ("code", code)],
                options,
                Some(super::body("plan_wallet", input)?),
            )
            .await?;
        Ok(*response.plan_wallet)
    }

    /// Calls DELETE /plans/{plan_code}/wallets/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanWalletObject> {
        let response: models::PlanWallet = self
            .client
            .request(
                "DELETE",
                "/plans/{plan_code}/wallets/{code}",
                &[("plan_code", self.plan_code.as_str()), ("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.plan_wallet)
    }
}
