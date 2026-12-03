// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct ContractWallet<'a> {
    pub(super) client: &'a Client,
    pub(super) contract_external_id: String,
}
impl ContractWallet<'_> {
    /// Calls GET /contracts/{contract_external_id}/wallets.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::ContractWalletsPaginated> {
        self.client
            .request(
                "GET",
                "/contracts/{contract_external_id}/wallets",
                &[("contract_external_id", self.contract_external_id.as_str())],
                options,
                None,
            )
            .await
    }

    /// Calls POST /contracts/{contract_external_id}/wallets.
    pub async fn create(
        &self,
        input: &models::ContractWalletCreate,
        options: Option<&Query>,
    ) -> Result<models::ContractWalletObject> {
        let response: models::ContractWallet = self
            .client
            .request(
                "POST",
                "/contracts/{contract_external_id}/wallets",
                &[("contract_external_id", self.contract_external_id.as_str())],
                options,
                Some(super::body("contract_wallet", input)?),
            )
            .await?;
        Ok(*response.contract_wallet)
    }

    /// Calls GET /contracts/{contract_external_id}/wallets/{code}.
    pub async fn get(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractWalletObject> {
        let response: models::ContractWallet = self
            .client
            .request(
                "GET",
                "/contracts/{contract_external_id}/wallets/{code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("code", code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.contract_wallet)
    }

    /// Calls PUT /contracts/{contract_external_id}/wallets/{code}.
    pub async fn update(
        &self,
        input: &models::ContractWalletUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractWalletObject> {
        let response: models::ContractWallet = self
            .client
            .request(
                "PUT",
                "/contracts/{contract_external_id}/wallets/{code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("code", code),
                ],
                options,
                Some(super::body("contract_wallet", input)?),
            )
            .await?;
        Ok(*response.contract_wallet)
    }

    /// Calls PATCH /contracts/{contract_external_id}/wallets/{code}.
    pub async fn patch(
        &self,
        input: &models::ContractWalletUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractWalletObject> {
        let response: models::ContractWallet = self
            .client
            .request(
                "PATCH",
                "/contracts/{contract_external_id}/wallets/{code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("code", code),
                ],
                options,
                Some(super::body("contract_wallet", input)?),
            )
            .await?;
        Ok(*response.contract_wallet)
    }

    /// Calls DELETE /contracts/{contract_external_id}/wallets/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractWalletObject> {
        let response: models::ContractWallet = self
            .client
            .request(
                "DELETE",
                "/contracts/{contract_external_id}/wallets/{code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("code", code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.contract_wallet)
    }
}
