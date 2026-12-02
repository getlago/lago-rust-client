// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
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
