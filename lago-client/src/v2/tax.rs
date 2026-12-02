// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct Tax<'a> {
    pub(super) client: &'a Client,
}
impl Tax<'_> {
    /// Calls GET /taxes.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::TaxesPaginated> {
        self.client
            .request("GET", "/taxes", &[], options, None)
            .await
    }

    /// Calls POST /taxes.
    pub async fn create(
        &self,
        input: &models::TaxCreate,
        options: Option<&Query>,
    ) -> Result<models::TaxObject> {
        let response: models::Tax = self
            .client
            .request(
                "POST",
                "/taxes",
                &[],
                options,
                Some(super::body("tax", input)?),
            )
            .await?;
        Ok(*response.tax)
    }

    /// Calls GET /taxes/{code}.
    pub async fn get(&self, code: &str, options: Option<&Query>) -> Result<models::TaxObject> {
        let response: models::Tax = self
            .client
            .request("GET", "/taxes/{code}", &[("code", code)], options, None)
            .await?;
        Ok(*response.tax)
    }

    /// Calls PUT /taxes/{code}.
    pub async fn update(
        &self,
        input: &models::TaxUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::TaxObject> {
        let response: models::Tax = self
            .client
            .request(
                "PUT",
                "/taxes/{code}",
                &[("code", code)],
                options,
                Some(super::body("tax", input)?),
            )
            .await?;
        Ok(*response.tax)
    }

    /// Calls PATCH /taxes/{code}.
    pub async fn patch(
        &self,
        input: &models::TaxUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::TaxObject> {
        let response: models::Tax = self
            .client
            .request(
                "PATCH",
                "/taxes/{code}",
                &[("code", code)],
                options,
                Some(super::body("tax", input)?),
            )
            .await?;
        Ok(*response.tax)
    }

    /// Calls DELETE /taxes/{code}.
    pub async fn delete(&self, code: &str, options: Option<&Query>) -> Result<models::TaxObject> {
        let response: models::Tax = self
            .client
            .request("DELETE", "/taxes/{code}", &[("code", code)], options, None)
            .await?;
        Ok(*response.tax)
    }
}
