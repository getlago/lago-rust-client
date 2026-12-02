// Operations from Lago OpenAPI fdb05a70dea2c243467b0dd886416d38a2159e8f.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct WebhookEndpoint<'a> {
    pub(super) client: &'a Client,
}
impl WebhookEndpoint<'_> {
    /// Calls GET /webhook_endpoints.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::WebhookEndpointsPaginated> {
        self.client
            .request("GET", "/webhook_endpoints", &[], options, None)
            .await
    }

    /// Calls POST /webhook_endpoints.
    pub async fn create(
        &self,
        input: &models::WebhookEndpointCreate,
        options: Option<&Query>,
    ) -> Result<models::WebhookEndpointObject> {
        let response: models::WebhookEndpoint = self
            .client
            .request(
                "POST",
                "/webhook_endpoints",
                &[],
                options,
                Some(super::body("webhook_endpoint", input)?),
            )
            .await?;
        Ok(*response.webhook_endpoint)
    }

    /// Calls GET /webhook_endpoints/{lago_id}.
    pub async fn get(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::WebhookEndpointObject> {
        let response: models::WebhookEndpoint = self
            .client
            .request(
                "GET",
                "/webhook_endpoints/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.webhook_endpoint)
    }

    /// Calls PUT /webhook_endpoints/{lago_id}.
    pub async fn update(
        &self,
        input: &models::WebhookEndpointUpdate,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::WebhookEndpointObject> {
        let response: models::WebhookEndpoint = self
            .client
            .request(
                "PUT",
                "/webhook_endpoints/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                Some(super::body("webhook_endpoint", input)?),
            )
            .await?;
        Ok(*response.webhook_endpoint)
    }

    /// Calls PATCH /webhook_endpoints/{lago_id}.
    pub async fn patch(
        &self,
        input: &models::WebhookEndpointUpdate,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::WebhookEndpointObject> {
        let response: models::WebhookEndpoint = self
            .client
            .request(
                "PATCH",
                "/webhook_endpoints/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                Some(super::body("webhook_endpoint", input)?),
            )
            .await?;
        Ok(*response.webhook_endpoint)
    }

    /// Calls DELETE /webhook_endpoints/{lago_id}.
    pub async fn delete(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::WebhookEndpointObject> {
        let response: models::WebhookEndpoint = self
            .client
            .request(
                "DELETE",
                "/webhook_endpoints/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.webhook_endpoint)
    }
}
