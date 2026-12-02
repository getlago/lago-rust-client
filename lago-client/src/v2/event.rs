// Operations from Lago OpenAPI fdb05a70dea2c243467b0dd886416d38a2159e8f.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct Event<'a> {
    pub(super) client: &'a Client,
}
impl Event<'_> {
    /// Calls GET /events.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::EventsPaginated> {
        self.client
            .request("GET", "/events", &[], options, None)
            .await
    }

    /// Calls POST /events.
    pub async fn create(
        &self,
        input: &models::EventCreate,
        options: Option<&Query>,
    ) -> Result<models::EventObject> {
        let response: models::Event = self
            .client
            .request(
                "POST",
                "/events",
                &[],
                options,
                Some(super::body("event", input)?),
            )
            .await?;
        Ok(*response.event)
    }

    /// Calls POST /events/batch.
    pub async fn create_batch(
        &self,
        input: &[models::EventInput],
        options: Option<&Query>,
    ) -> Result<Vec<models::EventObject>> {
        let response: models::EventsCollection = self
            .client
            .request(
                "POST",
                "/events/batch",
                &[],
                options,
                Some(super::body("events", input)?),
            )
            .await?;
        Ok(response.events)
    }
}
