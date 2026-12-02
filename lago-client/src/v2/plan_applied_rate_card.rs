// Operations from Lago OpenAPI fdb05a70dea2c243467b0dd886416d38a2159e8f.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct PlanAppliedRateCard<'a> {
    pub(super) client: &'a Client,
    pub(super) plan_code: String,
}
impl PlanAppliedRateCard<'_> {
    /// Calls GET /plans/{plan_code}/applied_rate_cards.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::PlanAppliedRateCardsPaginated> {
        self.client
            .request(
                "GET",
                "/plans/{plan_code}/applied_rate_cards",
                &[("plan_code", self.plan_code.as_str())],
                options,
                None,
            )
            .await
    }

    /// Calls POST /plans/{plan_code}/applied_rate_cards.
    pub async fn create(
        &self,
        input: &models::PlanAppliedRateCardCreate,
        options: Option<&Query>,
    ) -> Result<models::PlanAppliedRateCardObject> {
        let response: models::PlanAppliedRateCard = self
            .client
            .request(
                "POST",
                "/plans/{plan_code}/applied_rate_cards",
                &[("plan_code", self.plan_code.as_str())],
                options,
                Some(super::body("applied_rate_card", input)?),
            )
            .await?;
        Ok(*response.applied_rate_card)
    }

    /// Calls GET /plans/{plan_code}/applied_rate_cards/{code}.
    pub async fn get(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanAppliedRateCardObject> {
        let response: models::PlanAppliedRateCard = self
            .client
            .request(
                "GET",
                "/plans/{plan_code}/applied_rate_cards/{code}",
                &[("plan_code", self.plan_code.as_str()), ("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.applied_rate_card)
    }

    /// Calls PUT /plans/{plan_code}/applied_rate_cards/{code}.
    pub async fn update(
        &self,
        input: &models::PlanAppliedRateCardUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanAppliedRateCardObject> {
        let response: models::PlanAppliedRateCard = self
            .client
            .request(
                "PUT",
                "/plans/{plan_code}/applied_rate_cards/{code}",
                &[("plan_code", self.plan_code.as_str()), ("code", code)],
                options,
                Some(super::body("applied_rate_card", input)?),
            )
            .await?;
        Ok(*response.applied_rate_card)
    }

    /// Calls PATCH /plans/{plan_code}/applied_rate_cards/{code}.
    pub async fn patch(
        &self,
        input: &models::PlanAppliedRateCardUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanAppliedRateCardObject> {
        let response: models::PlanAppliedRateCard = self
            .client
            .request(
                "PATCH",
                "/plans/{plan_code}/applied_rate_cards/{code}",
                &[("plan_code", self.plan_code.as_str()), ("code", code)],
                options,
                Some(super::body("applied_rate_card", input)?),
            )
            .await?;
        Ok(*response.applied_rate_card)
    }

    /// Calls DELETE /plans/{plan_code}/applied_rate_cards/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::PlanAppliedRateCardObject> {
        let response: models::PlanAppliedRateCard = self
            .client
            .request(
                "DELETE",
                "/plans/{plan_code}/applied_rate_cards/{code}",
                &[("plan_code", self.plan_code.as_str()), ("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.applied_rate_card)
    }
}
