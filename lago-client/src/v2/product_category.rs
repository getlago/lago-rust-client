// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct ProductCategory<'a> {
    pub(super) client: &'a Client,
}
impl ProductCategory<'_> {
    /// Calls GET /product_categories.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::ProductCategoriesPaginated> {
        self.client
            .request("GET", "/product_categories", &[], options, None)
            .await
    }

    /// Calls POST /product_categories.
    pub async fn create(
        &self,
        input: &models::ProductCategoryCreate,
        options: Option<&Query>,
    ) -> Result<models::ProductCategoryObject> {
        let response: models::ProductCategory = self
            .client
            .request(
                "POST",
                "/product_categories",
                &[],
                options,
                Some(super::body("product_category", input)?),
            )
            .await?;
        Ok(*response.product_category)
    }

    /// Calls GET /product_categories/{code}.
    pub async fn get(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ProductCategoryObject> {
        let response: models::ProductCategory = self
            .client
            .request(
                "GET",
                "/product_categories/{code}",
                &[("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.product_category)
    }

    /// Calls PUT /product_categories/{code}.
    pub async fn update(
        &self,
        input: &models::ProductCategoryUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ProductCategoryObject> {
        let response: models::ProductCategory = self
            .client
            .request(
                "PUT",
                "/product_categories/{code}",
                &[("code", code)],
                options,
                Some(super::body("product_category", input)?),
            )
            .await?;
        Ok(*response.product_category)
    }

    /// Calls PATCH /product_categories/{code}.
    pub async fn patch(
        &self,
        input: &models::ProductCategoryUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ProductCategoryObject> {
        let response: models::ProductCategory = self
            .client
            .request(
                "PATCH",
                "/product_categories/{code}",
                &[("code", code)],
                options,
                Some(super::body("product_category", input)?),
            )
            .await?;
        Ok(*response.product_category)
    }

    /// Calls DELETE /product_categories/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::ProductCategoryObject> {
        let response: models::ProductCategory = self
            .client
            .request(
                "DELETE",
                "/product_categories/{code}",
                &[("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.product_category)
    }
}
