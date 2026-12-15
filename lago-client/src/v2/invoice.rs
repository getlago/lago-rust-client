// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct Invoice<'a> {
    pub(super) client: &'a Client,
}
impl Invoice<'_> {
    /// Calls GET /invoices.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::InvoicesPaginated> {
        self.client
            .request("GET", "/invoices", &[], options, None)
            .await
    }

    /// Calls GET /invoices/{lago_id}.
    pub async fn get(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::InvoiceObject> {
        let response: models::Invoice = self
            .client
            .request(
                "GET",
                "/invoices/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.invoice)
    }

    /// Calls PUT /invoices/{lago_id}.
    pub async fn update(
        &self,
        input: &models::InvoiceUpdate,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::InvoiceObject> {
        let response: models::Invoice = self
            .client
            .request(
                "PUT",
                "/invoices/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                Some(super::body("invoice", input)?),
            )
            .await?;
        Ok(*response.invoice)
    }

    /// Calls PATCH /invoices/{lago_id}.
    pub async fn patch(
        &self,
        input: &models::InvoiceUpdate,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::InvoiceObject> {
        let response: models::Invoice = self
            .client
            .request(
                "PATCH",
                "/invoices/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                Some(super::body("invoice", input)?),
            )
            .await?;
        Ok(*response.invoice)
    }

    /// Calls DELETE /invoices/{lago_id}.
    pub async fn delete(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::InvoiceObject> {
        let response: models::Invoice = self
            .client
            .request(
                "DELETE",
                "/invoices/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.invoice)
    }

    /// Calls POST /invoices/{lago_id}/void.
    pub async fn void(
        &self,
        lago_id: &str,
        input: &models::VoidInvoiceInput,
        options: Option<&Query>,
    ) -> Result<models::InvoiceObject> {
        let response: models::Invoice = self
            .client
            .request(
                "POST",
                "/invoices/{lago_id}/void",
                &[("lago_id", lago_id)],
                options,
                Some(serde_json::to_value(input)?),
            )
            .await?;
        Ok(*response.invoice)
    }

    /// Calls POST /invoices/{lago_id}/lose_dispute.
    pub async fn lose_dispute(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::InvoiceObject> {
        let response: models::Invoice = self
            .client
            .request(
                "POST",
                "/invoices/{lago_id}/lose_dispute",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.invoice)
    }

    /// Calls POST /invoices/{lago_id}/download_pdf.
    pub async fn download_pdf(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<Option<models::InvoiceObject>> {
        let response: Option<models::Invoice> = self
            .client
            .request(
                "POST",
                "/invoices/{lago_id}/download_pdf",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(response.map(|response| *response.invoice))
    }

    /// Calls POST /invoices/{lago_id}/resend_email.
    pub async fn resend_email(
        &self,
        lago_id: &str,
        input: &models::ResendEmailInput,
        options: Option<&Query>,
    ) -> Result<()> {
        self.client
            .request(
                "POST",
                "/invoices/{lago_id}/resend_email",
                &[("lago_id", lago_id)],
                options,
                Some(serde_json::to_value(input)?),
            )
            .await
    }

    /// Calls POST /invoices/{lago_id}/retry_taxes.
    pub async fn retry_taxes(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::InvoiceObject> {
        let response: models::Invoice = self
            .client
            .request(
                "POST",
                "/invoices/{lago_id}/retry_taxes",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.invoice)
    }

    /// Calls POST /invoices/{lago_id}/retry_payment.
    pub async fn retry_payment(
        &self,
        lago_id: &str,
        input: &models::RetryInvoicePaymentInput,
        options: Option<&Query>,
    ) -> Result<()> {
        self.client
            .request(
                "POST",
                "/invoices/{lago_id}/retry_payment",
                &[("lago_id", lago_id)],
                options,
                Some(serde_json::to_value(input)?),
            )
            .await
    }

    /// Calls PUT /invoices/{lago_id}/finalize.
    pub async fn finalize(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::InvoiceObject> {
        let response: models::Invoice = self
            .client
            .request(
                "PUT",
                "/invoices/{lago_id}/finalize",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.invoice)
    }

    /// Calls PUT /invoices/{lago_id}/refresh.
    pub async fn refresh(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::InvoiceObject> {
        let response: models::Invoice = self
            .client
            .request(
                "PUT",
                "/invoices/{lago_id}/refresh",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.invoice)
    }

    /// Calls POST /invoices/{lago_id}/payment_url.
    pub async fn payment_url(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::InvoicePaymentUrlObject> {
        let response: models::InvoicePaymentUrl = self
            .client
            .request(
                "POST",
                "/invoices/{lago_id}/payment_url",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.payment_url)
    }
}
