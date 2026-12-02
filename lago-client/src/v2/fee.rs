// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct Fee<'a> {
    pub(super) client: &'a Client,
}
impl Fee<'_> {
    /// Calls GET /fees.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::FeesPaginated> {
        self.client
            .request("GET", "/fees", &[], options, None)
            .await
    }

    /// Calls GET /fees/{lago_id}.
    pub async fn get(&self, lago_id: &str, options: Option<&Query>) -> Result<models::FeeObject> {
        let response: models::Fee = self
            .client
            .request(
                "GET",
                "/fees/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.fee)
    }

    /// Calls PUT /fees/{lago_id}.
    pub async fn update(
        &self,
        input: &models::FeeUpdate,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::FeeObject> {
        let response: models::Fee = self
            .client
            .request(
                "PUT",
                "/fees/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                Some(super::body("fee", input)?),
            )
            .await?;
        Ok(*response.fee)
    }

    /// Calls PATCH /fees/{lago_id}.
    pub async fn patch(
        &self,
        input: &models::FeeUpdate,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::FeeObject> {
        let response: models::Fee = self
            .client
            .request(
                "PATCH",
                "/fees/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                Some(super::body("fee", input)?),
            )
            .await?;
        Ok(*response.fee)
    }

    /// Calls DELETE /fees/{lago_id}.
    pub async fn delete(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::FeeObject> {
        let response: models::Fee = self
            .client
            .request(
                "DELETE",
                "/fees/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.fee)
    }
}
