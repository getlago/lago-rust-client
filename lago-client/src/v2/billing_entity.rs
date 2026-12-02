// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct BillingEntity<'a> {
    pub(super) client: &'a Client,
}
impl BillingEntity<'_> {
    /// Calls GET /billing_entities.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::BillingEntitiesPaginated> {
        self.client
            .request("GET", "/billing_entities", &[], options, None)
            .await
    }

    /// Calls POST /billing_entities.
    pub async fn create(
        &self,
        input: &models::BillingEntityCreate,
        options: Option<&Query>,
    ) -> Result<models::BillingEntityObject> {
        let response: models::BillingEntity = self
            .client
            .request(
                "POST",
                "/billing_entities",
                &[],
                options,
                Some(super::body("billing_entity", input)?),
            )
            .await?;
        Ok(*response.billing_entity)
    }

    /// Calls GET /billing_entities/{code}.
    pub async fn get(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::BillingEntityObject> {
        let response: models::BillingEntity = self
            .client
            .request(
                "GET",
                "/billing_entities/{code}",
                &[("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.billing_entity)
    }

    /// Calls PUT /billing_entities/{code}.
    pub async fn update(
        &self,
        input: &models::BillingEntityUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::BillingEntityObject> {
        let response: models::BillingEntity = self
            .client
            .request(
                "PUT",
                "/billing_entities/{code}",
                &[("code", code)],
                options,
                Some(super::body("billing_entity", input)?),
            )
            .await?;
        Ok(*response.billing_entity)
    }

    /// Calls PATCH /billing_entities/{code}.
    pub async fn patch(
        &self,
        input: &models::BillingEntityUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::BillingEntityObject> {
        let response: models::BillingEntity = self
            .client
            .request(
                "PATCH",
                "/billing_entities/{code}",
                &[("code", code)],
                options,
                Some(super::body("billing_entity", input)?),
            )
            .await?;
        Ok(*response.billing_entity)
    }
}
