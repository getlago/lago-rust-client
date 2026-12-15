// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct ContractWalletAlert<'a> {
    pub(super) client: &'a Client,
    pub(super) contract_external_id: String,
    pub(super) wallet_code: String,
}
impl ContractWalletAlert<'_> {
    /// Calls GET /contracts/{contract_external_id}/wallets/{wallet_code}/alerts.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::CatalogWalletAlertsCollection> {
        self.client
            .request(
                "GET",
                "/contracts/{contract_external_id}/wallets/{wallet_code}/alerts",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("wallet_code", self.wallet_code.as_str()),
                ],
                options,
                None,
            )
            .await
    }

    /// Calls POST /contracts/{contract_external_id}/wallets/{wallet_code}/alerts.
    pub async fn create(
        &self,
        input: &models::CatalogWalletAlertCreate,
        options: Option<&Query>,
    ) -> Result<models::CatalogWalletAlertObject> {
        let response: models::CatalogWalletAlert = self
            .client
            .request(
                "POST",
                "/contracts/{contract_external_id}/wallets/{wallet_code}/alerts",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("wallet_code", self.wallet_code.as_str()),
                ],
                options,
                Some(super::body("alert", input)?),
            )
            .await?;
        Ok(*response.alert)
    }

    /// Calls GET /contracts/{contract_external_id}/wallets/{wallet_code}/alerts/{code}.
    pub async fn get(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::CatalogWalletAlertObject> {
        let response: models::CatalogWalletAlert = self
            .client
            .request(
                "GET",
                "/contracts/{contract_external_id}/wallets/{wallet_code}/alerts/{code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("wallet_code", self.wallet_code.as_str()),
                    ("code", code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.alert)
    }

    /// Calls PUT /contracts/{contract_external_id}/wallets/{wallet_code}/alerts/{code}.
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
                "/contracts/{contract_external_id}/wallets/{wallet_code}/alerts/{code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("wallet_code", self.wallet_code.as_str()),
                    ("code", code),
                ],
                options,
                Some(super::body("alert", input)?),
            )
            .await?;
        Ok(*response.alert)
    }

    /// Calls PATCH /contracts/{contract_external_id}/wallets/{wallet_code}/alerts/{code}.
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
                "/contracts/{contract_external_id}/wallets/{wallet_code}/alerts/{code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("wallet_code", self.wallet_code.as_str()),
                    ("code", code),
                ],
                options,
                Some(super::body("alert", input)?),
            )
            .await?;
        Ok(*response.alert)
    }

    /// Calls DELETE /contracts/{contract_external_id}/wallets/{wallet_code}/alerts/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::CatalogWalletAlertObject> {
        let response: models::CatalogWalletAlert = self
            .client
            .request(
                "DELETE",
                "/contracts/{contract_external_id}/wallets/{wallet_code}/alerts/{code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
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
