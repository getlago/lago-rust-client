// Operations from Lago OpenAPI fdb05a70dea2c243467b0dd886416d38a2159e8f.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct ProductFilter<'a> {
    pub(super) client: &'a Client,
    pub(super) product_code: String,
}
impl ProductFilter<'_> {
    /// Calls GET /products/{product_code}/filters.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::ProductFiltersPaginated> {
        self.client
            .request(
                "GET",
                "/products/{product_code}/filters",
                &[("product_code", self.product_code.as_str())],
                options,
                None,
            )
            .await
    }

    /// Calls POST /products/{product_code}/filters.
    pub async fn create(
        &self,
        input: &models::ProductFilterCreate,
        options: Option<&Query>,
    ) -> Result<models::ProductFilterObject> {
        let response: models::ProductFilter = self
            .client
            .request(
                "POST",
                "/products/{product_code}/filters",
                &[("product_code", self.product_code.as_str())],
                options,
                Some(super::body("filter", input)?),
            )
            .await?;
        Ok(*response.filter)
    }

    /// Calls GET /products/{product_code}/filters/{code}.
    pub async fn get(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ProductFilterObject> {
        let response: models::ProductFilter = self
            .client
            .request(
                "GET",
                "/products/{product_code}/filters/{code}",
                &[("product_code", self.product_code.as_str()), ("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.filter)
    }

    /// Calls PUT /products/{product_code}/filters/{code}.
    pub async fn update(
        &self,
        input: &models::ProductFilterUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ProductFilterObject> {
        let response: models::ProductFilter = self
            .client
            .request(
                "PUT",
                "/products/{product_code}/filters/{code}",
                &[("product_code", self.product_code.as_str()), ("code", code)],
                options,
                Some(super::body("filter", input)?),
            )
            .await?;
        Ok(*response.filter)
    }

    /// Calls PATCH /products/{product_code}/filters/{code}.
    pub async fn patch(
        &self,
        input: &models::ProductFilterUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ProductFilterObject> {
        let response: models::ProductFilter = self
            .client
            .request(
                "PATCH",
                "/products/{product_code}/filters/{code}",
                &[("product_code", self.product_code.as_str()), ("code", code)],
                options,
                Some(super::body("filter", input)?),
            )
            .await?;
        Ok(*response.filter)
    }

    /// Calls DELETE /products/{product_code}/filters/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ProductFilterObject> {
        let response: models::ProductFilter = self
            .client
            .request(
                "DELETE",
                "/products/{product_code}/filters/{code}",
                &[("product_code", self.product_code.as_str()), ("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.filter)
    }
}
