// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct RateCard<'a> {
    pub(super) client: &'a Client,
}
impl RateCard<'_> {
    /// Calls GET /rate_cards.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::RateCardsPaginated> {
        self.client
            .request("GET", "/rate_cards", &[], options, None)
            .await
    }

    /// Calls POST /rate_cards.
    pub async fn create(
        &self,
        input: &models::RateCardCreate,
        options: Option<&Query>,
    ) -> Result<models::RateCardObject> {
        let response: models::RateCard = self
            .client
            .request(
                "POST",
                "/rate_cards",
                &[],
                options,
                Some(super::body("rate_card", input)?),
            )
            .await?;
        Ok(*response.rate_card)
    }

    /// Calls GET /rate_cards/{code}.
    pub async fn get(&self, code: &str, options: Option<&Query>) -> Result<models::RateCardObject> {
        let response: models::RateCard = self
            .client
            .request(
                "GET",
                "/rate_cards/{code}",
                &[("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.rate_card)
    }

    /// Calls PUT /rate_cards/{code}.
    pub async fn update(
        &self,
        input: &models::RateCardUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::RateCardObject> {
        let response: models::RateCard = self
            .client
            .request(
                "PUT",
                "/rate_cards/{code}",
                &[("code", code)],
                options,
                Some(super::body("rate_card", input)?),
            )
            .await?;
        Ok(*response.rate_card)
    }

    /// Calls PATCH /rate_cards/{code}.
    pub async fn patch(
        &self,
        input: &models::RateCardUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::RateCardObject> {
        let response: models::RateCard = self
            .client
            .request(
                "PATCH",
                "/rate_cards/{code}",
                &[("code", code)],
                options,
                Some(super::body("rate_card", input)?),
            )
            .await?;
        Ok(*response.rate_card)
    }

    /// Calls DELETE /rate_cards/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::RateCardObject> {
        let response: models::RateCard = self
            .client
            .request(
                "DELETE",
                "/rate_cards/{code}",
                &[("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.rate_card)
    }
}
