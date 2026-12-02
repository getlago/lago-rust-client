// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct CatalogPlan<'a> {
    pub(super) client: &'a Client,
}
impl CatalogPlan<'_> {
    /// Calls GET /plans.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::CatalogPlansPaginated> {
        self.client
            .request("GET", "/plans", &[], options, None)
            .await
    }

    /// Calls POST /plans.
    pub async fn create(
        &self,
        input: &models::CatalogPlanCreate,
        options: Option<&Query>,
    ) -> Result<models::CatalogPlanObject> {
        let response: models::CatalogPlan = self
            .client
            .request(
                "POST",
                "/plans",
                &[],
                options,
                Some(super::body("plan", input)?),
            )
            .await?;
        Ok(*response.plan)
    }

    /// Calls GET /plans/{code}.
    pub async fn get(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::CatalogPlanObject> {
        let response: models::CatalogPlan = self
            .client
            .request("GET", "/plans/{code}", &[("code", code)], options, None)
            .await?;
        Ok(*response.plan)
    }

    /// Calls PUT /plans/{code}.
    pub async fn update(
        &self,
        input: &models::CatalogPlanUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::CatalogPlanObject> {
        let response: models::CatalogPlan = self
            .client
            .request(
                "PUT",
                "/plans/{code}",
                &[("code", code)],
                options,
                Some(super::body("plan", input)?),
            )
            .await?;
        Ok(*response.plan)
    }

    /// Calls PATCH /plans/{code}.
    pub async fn patch(
        &self,
        input: &models::CatalogPlanUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::CatalogPlanObject> {
        let response: models::CatalogPlan = self
            .client
            .request(
                "PATCH",
                "/plans/{code}",
                &[("code", code)],
                options,
                Some(super::body("plan", input)?),
            )
            .await?;
        Ok(*response.plan)
    }
}
