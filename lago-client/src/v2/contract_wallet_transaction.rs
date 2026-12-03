// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct ContractWalletTransaction<'a> {
    pub(super) client: &'a Client,
    pub(super) contract_external_id: String,
    pub(super) wallet_code: String,
}
impl ContractWalletTransaction<'_> {
    /// Calls GET /contracts/{contract_external_id}/wallets/{wallet_code}/transactions.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::ContractWalletTransactionsPaginated> {
        self.client
            .request(
                "GET",
                "/contracts/{contract_external_id}/wallets/{wallet_code}/transactions",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("wallet_code", self.wallet_code.as_str()),
                ],
                options,
                None,
            )
            .await
    }

    /// Calls GET /contracts/{contract_external_id}/wallets/{wallet_code}/transactions/{id}.
    pub async fn get(
        &self,
        id: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractWalletTransactionObject> {
        let response: models::ContractWalletTransaction = self
            .client
            .request(
                "GET",
                "/contracts/{contract_external_id}/wallets/{wallet_code}/transactions/{id}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("wallet_code", self.wallet_code.as_str()),
                    ("id", id),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.wallet_transaction)
    }
}
