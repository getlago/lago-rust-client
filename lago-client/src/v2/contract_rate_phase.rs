// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct ContractRatePhase<'a> {
    pub(super) client: &'a Client,
    pub(super) contract_external_id: String,
    pub(super) applied_rate_card_code: String,
}
impl ContractRatePhase<'_> {
    /// Calls GET /contracts/{contract_external_id}/applied_rate_cards/{applied_rate_card_code}/rate_phases.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::ContractRatePhasesCollection> {
        self.client.request("GET", "/contracts/{contract_external_id}/applied_rate_cards/{applied_rate_card_code}/rate_phases", &[("contract_external_id", self.contract_external_id.as_str()), ("applied_rate_card_code", self.applied_rate_card_code.as_str())], options, None).await
    }

    /// Calls POST /contracts/{contract_external_id}/applied_rate_cards/{applied_rate_card_code}/rate_phases.
    pub async fn create(
        &self,
        input: &models::RatePhaseCreate,
        options: Option<&Query>,
    ) -> Result<models::RatePhaseObject> {
        let response: models::ContractRatePhase = self.client.request("POST", "/contracts/{contract_external_id}/applied_rate_cards/{applied_rate_card_code}/rate_phases", &[("contract_external_id", self.contract_external_id.as_str()), ("applied_rate_card_code", self.applied_rate_card_code.as_str())], options, Some(super::body("rate_phase", input)?)).await?;
        Ok(*response.rate_phase)
    }

    /// Calls PUT /contracts/{contract_external_id}/applied_rate_cards/{applied_rate_card_code}/rate_phases/{code}.
    pub async fn update(
        &self,
        input: &models::RatePhaseUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::RatePhaseObject> {
        let response: models::ContractRatePhase = self.client.request("PUT", "/contracts/{contract_external_id}/applied_rate_cards/{applied_rate_card_code}/rate_phases/{code}", &[("contract_external_id", self.contract_external_id.as_str()), ("applied_rate_card_code", self.applied_rate_card_code.as_str()), ("code", code)], options, Some(super::body("rate_phase", input)?)).await?;
        Ok(*response.rate_phase)
    }

    /// Calls PATCH /contracts/{contract_external_id}/applied_rate_cards/{applied_rate_card_code}/rate_phases/{code}.
    pub async fn patch(
        &self,
        input: &models::RatePhaseUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::RatePhaseObject> {
        let response: models::ContractRatePhase = self.client.request("PATCH", "/contracts/{contract_external_id}/applied_rate_cards/{applied_rate_card_code}/rate_phases/{code}", &[("contract_external_id", self.contract_external_id.as_str()), ("applied_rate_card_code", self.applied_rate_card_code.as_str()), ("code", code)], options, Some(super::body("rate_phase", input)?)).await?;
        Ok(*response.rate_phase)
    }

    /// Calls DELETE /contracts/{contract_external_id}/applied_rate_cards/{applied_rate_card_code}/rate_phases/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::RatePhaseObject> {
        let response: models::ContractRatePhase = self.client.request("DELETE", "/contracts/{contract_external_id}/applied_rate_cards/{applied_rate_card_code}/rate_phases/{code}", &[("contract_external_id", self.contract_external_id.as_str()), ("applied_rate_card_code", self.applied_rate_card_code.as_str()), ("code", code)], options, None).await?;
        Ok(*response.rate_phase)
    }
}
