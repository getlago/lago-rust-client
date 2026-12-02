// Operations from Lago OpenAPI fdb05a70dea2c243467b0dd886416d38a2159e8f.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct PaymentReceipt<'a> {
    pub(super) client: &'a Client,
}
impl PaymentReceipt<'_> {
    /// Calls GET /payment_receipts.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::PaymentReceiptsPaginated> {
        self.client
            .request("GET", "/payment_receipts", &[], options, None)
            .await
    }

    /// Calls GET /payment_receipts/{lago_id}.
    pub async fn get(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::PaymentReceiptObject> {
        let response: models::PaymentReceipt = self
            .client
            .request(
                "GET",
                "/payment_receipts/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.payment_receipt)
    }

    /// Calls POST /payment_receipts/{lago_id}/resend_email.
    pub async fn resend_email(
        &self,
        lago_id: &str,
        input: &models::ResendEmailInput,
        options: Option<&Query>,
    ) -> Result<()> {
        self.client
            .request(
                "POST",
                "/payment_receipts/{lago_id}/resend_email",
                &[("lago_id", lago_id)],
                options,
                Some(serde_json::to_value(input)?),
            )
            .await
    }
}
