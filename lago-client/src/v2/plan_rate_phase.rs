// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct PlanRatePhase<'a> {
    pub(super) client: &'a Client,
    pub(super) plan_code: String,
    pub(super) applied_rate_card_code: String,
}
impl PlanRatePhase<'_> {
    /// Calls GET /plans/{plan_code}/applied_rate_cards/{applied_rate_card_code}/rate_phases.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::PlanRatePhasesCollection> {
        self.client
            .request(
                "GET",
                "/plans/{plan_code}/applied_rate_cards/{applied_rate_card_code}/rate_phases",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    (
                        "applied_rate_card_code",
                        self.applied_rate_card_code.as_str(),
                    ),
                ],
                options,
                None,
            )
            .await
    }

    /// Calls POST /plans/{plan_code}/applied_rate_cards/{applied_rate_card_code}/rate_phases.
    pub async fn create(
        &self,
        input: &models::RatePhaseCreate,
        options: Option<&Query>,
    ) -> Result<models::RatePhaseObject> {
        let response: models::PlanRatePhase = self
            .client
            .request(
                "POST",
                "/plans/{plan_code}/applied_rate_cards/{applied_rate_card_code}/rate_phases",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    (
                        "applied_rate_card_code",
                        self.applied_rate_card_code.as_str(),
                    ),
                ],
                options,
                Some(super::body("rate_phase", input)?),
            )
            .await?;
        Ok(*response.rate_phase)
    }

    /// Calls PUT /plans/{plan_code}/applied_rate_cards/{applied_rate_card_code}/rate_phases/{code}.
    pub async fn update(
        &self,
        input: &models::RatePhaseUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::RatePhaseObject> {
        let response: models::PlanRatePhase = self
            .client
            .request(
                "PUT",
                "/plans/{plan_code}/applied_rate_cards/{applied_rate_card_code}/rate_phases/{code}",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    (
                        "applied_rate_card_code",
                        self.applied_rate_card_code.as_str(),
                    ),
                    ("code", code),
                ],
                options,
                Some(super::body("rate_phase", input)?),
            )
            .await?;
        Ok(*response.rate_phase)
    }

    /// Calls PATCH /plans/{plan_code}/applied_rate_cards/{applied_rate_card_code}/rate_phases/{code}.
    pub async fn patch(
        &self,
        input: &models::RatePhaseUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::RatePhaseObject> {
        let response: models::PlanRatePhase = self
            .client
            .request(
                "PATCH",
                "/plans/{plan_code}/applied_rate_cards/{applied_rate_card_code}/rate_phases/{code}",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    (
                        "applied_rate_card_code",
                        self.applied_rate_card_code.as_str(),
                    ),
                    ("code", code),
                ],
                options,
                Some(super::body("rate_phase", input)?),
            )
            .await?;
        Ok(*response.rate_phase)
    }

    /// Calls DELETE /plans/{plan_code}/applied_rate_cards/{applied_rate_card_code}/rate_phases/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::RatePhaseObject> {
        let response: models::PlanRatePhase = self
            .client
            .request(
                "DELETE",
                "/plans/{plan_code}/applied_rate_cards/{applied_rate_card_code}/rate_phases/{code}",
                &[
                    ("plan_code", self.plan_code.as_str()),
                    (
                        "applied_rate_card_code",
                        self.applied_rate_card_code.as_str(),
                    ),
                    ("code", code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.rate_phase)
    }
}
