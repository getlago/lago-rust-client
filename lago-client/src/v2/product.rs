// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct Product<'a> {
    pub(super) client: &'a Client,
}
impl Product<'_> {
    /// Calls GET /products.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::ProductsPaginated> {
        self.client
            .request("GET", "/products", &[], options, None)
            .await
    }

    /// Calls POST /products.
    pub async fn create(
        &self,
        input: &models::ProductCreate,
        options: Option<&Query>,
    ) -> Result<models::ProductObject> {
        let response: models::Product = self
            .client
            .request(
                "POST",
                "/products",
                &[],
                options,
                Some(super::body("product", input)?),
            )
            .await?;
        Ok(*response.product)
    }

    /// Calls GET /products/{code}.
    pub async fn get(&self, code: &str, options: Option<&Query>) -> Result<models::ProductObject> {
        let response: models::Product = self
            .client
            .request("GET", "/products/{code}", &[("code", code)], options, None)
            .await?;
        Ok(*response.product)
    }

    /// Calls PUT /products/{code}.
    pub async fn update(
        &self,
        input: &models::ProductUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ProductObject> {
        let response: models::Product = self
            .client
            .request(
                "PUT",
                "/products/{code}",
                &[("code", code)],
                options,
                Some(super::body("product", input)?),
            )
            .await?;
        Ok(*response.product)
    }

    /// Calls PATCH /products/{code}.
    pub async fn patch(
        &self,
        input: &models::ProductUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ProductObject> {
        let response: models::Product = self
            .client
            .request(
                "PATCH",
                "/products/{code}",
                &[("code", code)],
                options,
                Some(super::body("product", input)?),
            )
            .await?;
        Ok(*response.product)
    }

    /// Calls DELETE /products/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ProductObject> {
        let response: models::Product = self
            .client
            .request(
                "DELETE",
                "/products/{code}",
                &[("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.product)
    }
}
