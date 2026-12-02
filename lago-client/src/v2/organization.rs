// Operations from Lago OpenAPI fdb05a70dea2c243467b0dd886416d38a2159e8f.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct Organization<'a> {
    pub(super) client: &'a Client,
}
impl Organization<'_> {
    /// Calls GET /organizations.
    pub async fn get(&self, options: Option<&Query>) -> Result<models::OrganizationObject> {
        let response: models::Organization = self
            .client
            .request("GET", "/organizations", &[], options, None)
            .await?;
        Ok(*response.organization)
    }

    /// Calls PUT /organizations.
    pub async fn update(
        &self,
        input: &models::OrganizationUpdate,
        options: Option<&Query>,
    ) -> Result<models::OrganizationObject> {
        let response: models::Organization = self
            .client
            .request(
                "PUT",
                "/organizations",
                &[],
                options,
                Some(super::body("organization", input)?),
            )
            .await?;
        Ok(*response.organization)
    }
}
