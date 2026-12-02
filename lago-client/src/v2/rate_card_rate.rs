// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct RateCardRate<'a> {
    pub(super) client: &'a Client,
    pub(super) rate_card_code: String,
}
impl RateCardRate<'_> {
    /// Calls GET /rate_cards/{rate_card_code}/rates.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::RateCardRatesCollection> {
        self.client
            .request(
                "GET",
                "/rate_cards/{rate_card_code}/rates",
                &[("rate_card_code", self.rate_card_code.as_str())],
                options,
                None,
            )
            .await
    }

    /// Calls POST /rate_cards/{rate_card_code}/rates.
    pub async fn create(
        &self,
        input: &models::RateCardRateCreate,
        options: Option<&Query>,
    ) -> Result<models::RateCardRateObject> {
        let response: models::RateCardRate = self
            .client
            .request(
                "POST",
                "/rate_cards/{rate_card_code}/rates",
                &[("rate_card_code", self.rate_card_code.as_str())],
                options,
                Some(super::body("rate", input)?),
            )
            .await?;
        Ok(*response.rate)
    }

    /// Calls GET /rate_cards/{rate_card_code}/rates/{code}.
    pub async fn get(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::RateCardRateObject> {
        let response: models::RateCardRate = self
            .client
            .request(
                "GET",
                "/rate_cards/{rate_card_code}/rates/{code}",
                &[
                    ("rate_card_code", self.rate_card_code.as_str()),
                    ("code", code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.rate)
    }

    /// Calls PUT /rate_cards/{rate_card_code}/rates/{code}.
    pub async fn update(
        &self,
        input: &models::RateCardRateUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::RateCardRateObject> {
        let response: models::RateCardRate = self
            .client
            .request(
                "PUT",
                "/rate_cards/{rate_card_code}/rates/{code}",
                &[
                    ("rate_card_code", self.rate_card_code.as_str()),
                    ("code", code),
                ],
                options,
                Some(super::body("rate", input)?),
            )
            .await?;
        Ok(*response.rate)
    }

    /// Calls PATCH /rate_cards/{rate_card_code}/rates/{code}.
    pub async fn patch(
        &self,
        input: &models::RateCardRateUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::RateCardRateObject> {
        let response: models::RateCardRate = self
            .client
            .request(
                "PATCH",
                "/rate_cards/{rate_card_code}/rates/{code}",
                &[
                    ("rate_card_code", self.rate_card_code.as_str()),
                    ("code", code),
                ],
                options,
                Some(super::body("rate", input)?),
            )
            .await?;
        Ok(*response.rate)
    }

    /// Calls DELETE /rate_cards/{rate_card_code}/rates/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::RateCardRateObject> {
        let response: models::RateCardRate = self
            .client
            .request(
                "DELETE",
                "/rate_cards/{rate_card_code}/rates/{code}",
                &[
                    ("rate_card_code", self.rate_card_code.as_str()),
                    ("code", code),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.rate)
    }
}
