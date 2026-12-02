// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct Payment<'a> {
    pub(super) client: &'a Client,
}
impl Payment<'_> {
    /// Calls GET /payments.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::PaymentsPaginated> {
        self.client
            .request("GET", "/payments", &[], options, None)
            .await
    }

    /// Calls POST /payments.
    pub async fn create(
        &self,
        input: &models::PaymentCreate,
        options: Option<&Query>,
    ) -> Result<models::PaymentObject> {
        let response: models::Payment = self
            .client
            .request(
                "POST",
                "/payments",
                &[],
                options,
                Some(super::body("payment", input)?),
            )
            .await?;
        Ok(*response.payment)
    }

    /// Calls GET /payments/{lago_id}.
    pub async fn get(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::PaymentObject> {
        let response: models::Payment = self
            .client
            .request(
                "GET",
                "/payments/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.payment)
    }
}
