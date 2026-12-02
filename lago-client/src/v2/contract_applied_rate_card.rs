// Operations from Lago OpenAPI fdb05a70dea2c243467b0dd886416d38a2159e8f.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct ContractAppliedRateCard<'a> {
    pub(super) client: &'a Client,
    pub(super) contract_external_id: String,
}
impl ContractAppliedRateCard<'_> {
    /// Calls GET /contracts/{contract_external_id}/applied_rate_cards.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::ContractAppliedRateCardsPaginated> {
        self.client
            .request(
                "GET",
                "/contracts/{contract_external_id}/applied_rate_cards",
                &[("contract_external_id", self.contract_external_id.as_str())],
                options,
                None,
            )
            .await
    }

    /// Calls POST /contracts/{contract_external_id}/applied_rate_cards.
    pub async fn create(
        &self,
        input: &models::ContractAppliedRateCardCreate,
        options: Option<&Query>,
    ) -> Result<models::ContractAppliedRateCardObject> {
        let response: models::ContractAppliedRateCard = self
            .client
            .request(
                "POST",
                "/contracts/{contract_external_id}/applied_rate_cards",
                &[("contract_external_id", self.contract_external_id.as_str())],
                options,
                Some(super::body("applied_rate_card", input)?),
            )
            .await?;
        Ok(*response.applied_rate_card)
    }

    /// Calls GET /contracts/{contract_external_id}/applied_rate_cards/{code}.
    pub async fn get(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractAppliedRateCardObject> {
        let response: models::ContractAppliedRateCard = self
            .client
            .request(
                "GET",
                "/contracts/{contract_external_id}/applied_rate_cards/{code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("code", code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.applied_rate_card)
    }

    /// Calls PUT /contracts/{contract_external_id}/applied_rate_cards/{code}.
    pub async fn update(
        &self,
        input: &models::ContractAppliedRateCardUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractAppliedRateCardObject> {
        let response: models::ContractAppliedRateCard = self
            .client
            .request(
                "PUT",
                "/contracts/{contract_external_id}/applied_rate_cards/{code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("code", code),
                ],
                options,
                Some(super::body("applied_rate_card", input)?),
            )
            .await?;
        Ok(*response.applied_rate_card)
    }

    /// Calls PATCH /contracts/{contract_external_id}/applied_rate_cards/{code}.
    pub async fn patch(
        &self,
        input: &models::ContractAppliedRateCardUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractAppliedRateCardObject> {
        let response: models::ContractAppliedRateCard = self
            .client
            .request(
                "PATCH",
                "/contracts/{contract_external_id}/applied_rate_cards/{code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("code", code),
                ],
                options,
                Some(super::body("applied_rate_card", input)?),
            )
            .await?;
        Ok(*response.applied_rate_card)
    }

    /// Calls DELETE /contracts/{contract_external_id}/applied_rate_cards/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ContractAppliedRateCardObject> {
        let response: models::ContractAppliedRateCard = self
            .client
            .request(
                "DELETE",
                "/contracts/{contract_external_id}/applied_rate_cards/{code}",
                &[
                    ("contract_external_id", self.contract_external_id.as_str()),
                    ("code", code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.applied_rate_card)
    }
}
