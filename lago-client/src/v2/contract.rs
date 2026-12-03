// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct Contract<'a> {
    pub(super) client: &'a Client,
}
impl Contract<'_> {
    /// Calls GET /contracts.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::ContractsPaginated> {
        self.client
            .request("GET", "/contracts", &[], options, None)
            .await
    }

    /// Calls POST /contracts.
    pub async fn create(
        &self,
        input: &models::ContractCreate,
        options: Option<&Query>,
    ) -> Result<models::ContractObject> {
        let response: models::Contract = self
            .client
            .request(
                "POST",
                "/contracts",
                &[],
                options,
                Some(super::body("contract", input)?),
            )
            .await?;
        Ok(*response.contract)
    }

    /// Calls GET /contracts/{external_id}.
    pub async fn get(
        &self,
        external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractObject> {
        let response: models::Contract = self
            .client
            .request(
                "GET",
                "/contracts/{external_id}",
                &[("external_id", external_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.contract)
    }

    /// Calls PUT /contracts/{external_id}.
    pub async fn update(
        &self,
        input: &models::ContractUpdate,
        external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractObject> {
        let response: models::Contract = self
            .client
            .request(
                "PUT",
                "/contracts/{external_id}",
                &[("external_id", external_id)],
                options,
                Some(super::body("contract", input)?),
            )
            .await?;
        Ok(*response.contract)
    }

    /// Calls PATCH /contracts/{external_id}.
    pub async fn patch(
        &self,
        input: &models::ContractUpdate,
        external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractObject> {
        let response: models::Contract = self
            .client
            .request(
                "PATCH",
                "/contracts/{external_id}",
                &[("external_id", external_id)],
                options,
                Some(super::body("contract", input)?),
            )
            .await?;
        Ok(*response.contract)
    }

    /// Calls DELETE /contracts/{external_id}.
    pub async fn delete(
        &self,
        external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractObject> {
        let response: models::Contract = self
            .client
            .request(
                "DELETE",
                "/contracts/{external_id}",
                &[("external_id", external_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.contract)
    }

    /// Calls POST /contracts/{external_id}/publish.
    pub async fn publish(
        &self,
        external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractObject> {
        let response: models::Contract = self
            .client
            .request(
                "POST",
                "/contracts/{external_id}/publish",
                &[("external_id", external_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.contract)
    }

    /// Calls GET /contracts/{external_id}/current_usage.
    pub async fn current_usage(
        &self,
        external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractUsageObject> {
        let response: models::ContractUsage = self
            .client
            .request(
                "GET",
                "/contracts/{external_id}/current_usage",
                &[("external_id", external_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.current_usage)
    }
}
