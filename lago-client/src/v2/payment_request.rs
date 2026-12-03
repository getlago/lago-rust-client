// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct PaymentRequest<'a> {
    pub(super) client: &'a Client,
}
impl PaymentRequest<'_> {
    /// Calls GET /payment_requests.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::PaymentRequestsPaginated> {
        self.client
            .request("GET", "/payment_requests", &[], options, None)
            .await
    }

    /// Calls POST /payment_requests.
    pub async fn create(
        &self,
        input: &models::PaymentRequestCreate,
        options: Option<&Query>,
    ) -> Result<models::PaymentRequestObject> {
        let response: models::PaymentRequest = self
            .client
            .request(
                "POST",
                "/payment_requests",
                &[],
                options,
                Some(super::body("payment_request", input)?),
            )
            .await?;
        Ok(*response.payment_request)
    }

    /// Calls GET /payment_requests/{lago_id}.
    pub async fn get(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::PaymentRequestObject> {
        let response: models::PaymentRequest = self
            .client
            .request(
                "GET",
                "/payment_requests/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.payment_request)
    }
}
