// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct Feature<'a> {
    pub(super) client: &'a Client,
}
impl Feature<'_> {
    /// Calls GET /features.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::FeaturesPaginated> {
        self.client
            .request("GET", "/features", &[], options, None)
            .await
    }

    /// Calls POST /features.
    pub async fn create(
        &self,
        input: &models::FeatureCreate,
        options: Option<&Query>,
    ) -> Result<models::FeatureObject> {
        let response: models::Feature = self
            .client
            .request(
                "POST",
                "/features",
                &[],
                options,
                Some(super::body("feature", input)?),
            )
            .await?;
        Ok(*response.feature)
    }

    /// Calls GET /features/{code}.
    pub async fn get(&self, code: &str, options: Option<&Query>) -> Result<models::FeatureObject> {
        let response: models::Feature = self
            .client
            .request("GET", "/features/{code}", &[("code", code)], options, None)
            .await?;
        Ok(*response.feature)
    }

    /// Calls PUT /features/{code}.
    pub async fn update(
        &self,
        input: &models::FeatureUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::FeatureObject> {
        let response: models::Feature = self
            .client
            .request(
                "PUT",
                "/features/{code}",
                &[("code", code)],
                options,
                Some(super::body("feature", input)?),
            )
            .await?;
        Ok(*response.feature)
    }

    /// Calls PATCH /features/{code}.
    pub async fn patch(
        &self,
        input: &models::FeatureUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::FeatureObject> {
        let response: models::Feature = self
            .client
            .request(
                "PATCH",
                "/features/{code}",
                &[("code", code)],
                options,
                Some(super::body("feature", input)?),
            )
            .await?;
        Ok(*response.feature)
    }

    /// Calls DELETE /features/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::FeatureObject> {
        let response: models::Feature = self
            .client
            .request(
                "DELETE",
                "/features/{code}",
                &[("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.feature)
    }
}
