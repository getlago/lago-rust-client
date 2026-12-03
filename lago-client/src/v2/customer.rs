// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct Customer<'a> {
    pub(super) client: &'a Client,
}
impl Customer<'_> {
    /// Calls GET /customers.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::CustomersPaginated> {
        self.client
            .request("GET", "/customers", &[], options, None)
            .await
    }

    /// Calls POST /customers.
    pub async fn create(
        &self,
        input: &models::CustomerCreate,
        options: Option<&Query>,
    ) -> Result<models::CustomerEndpointObject> {
        let response: models::Customer = self
            .client
            .request(
                "POST",
                "/customers",
                &[],
                options,
                Some(super::body("customer", input)?),
            )
            .await?;
        Ok(*response.customer)
    }

    /// Calls GET /customers/{external_id}.
    pub async fn get(
        &self,
        external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::CustomerEndpointObject> {
        let response: models::Customer = self
            .client
            .request(
                "GET",
                "/customers/{external_id}",
                &[("external_id", external_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.customer)
    }

    /// Calls PUT /customers/{external_id}.
    pub async fn update(
        &self,
        input: &models::CustomerUpdate,
        external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::CustomerEndpointObject> {
        let response: models::Customer = self
            .client
            .request(
                "PUT",
                "/customers/{external_id}",
                &[("external_id", external_id)],
                options,
                Some(super::body("customer", input)?),
            )
            .await?;
        Ok(*response.customer)
    }

    /// Calls PATCH /customers/{external_id}.
    pub async fn patch(
        &self,
        input: &models::CustomerUpdate,
        external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::CustomerEndpointObject> {
        let response: models::Customer = self
            .client
            .request(
                "PATCH",
                "/customers/{external_id}",
                &[("external_id", external_id)],
                options,
                Some(super::body("customer", input)?),
            )
            .await?;
        Ok(*response.customer)
    }

    /// Calls DELETE /customers/{external_id}.
    pub async fn delete(
        &self,
        external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::CustomerEndpointObject> {
        let response: models::Customer = self
            .client
            .request(
                "DELETE",
                "/customers/{external_id}",
                &[("external_id", external_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.customer)
    }

    /// Calls POST /customers/{customer_external_id}/checkout_url.
    pub async fn checkout_url(
        &self,
        customer_external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::CheckoutUrlObject> {
        let response: models::CheckoutUrl = self
            .client
            .request(
                "POST",
                "/customers/{customer_external_id}/checkout_url",
                &[("customer_external_id", customer_external_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.checkout_url)
    }

    /// Calls GET /customers/{customer_external_id}/invoices.
    pub async fn invoices(
        &self,
        customer_external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::InvoicesPaginated> {
        self.client
            .request(
                "GET",
                "/customers/{customer_external_id}/invoices",
                &[("customer_external_id", customer_external_id)],
                options,
                None,
            )
            .await
    }

    /// Calls GET /customers/{customer_external_id}/credit_notes.
    pub async fn credit_notes(
        &self,
        customer_external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::CreditNotesPaginated> {
        self.client
            .request(
                "GET",
                "/customers/{customer_external_id}/credit_notes",
                &[("customer_external_id", customer_external_id)],
                options,
                None,
            )
            .await
    }

    /// Calls GET /customers/{customer_external_id}/payments.
    pub async fn payments(
        &self,
        customer_external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::PaymentsPaginated> {
        self.client
            .request(
                "GET",
                "/customers/{customer_external_id}/payments",
                &[("customer_external_id", customer_external_id)],
                options,
                None,
            )
            .await
    }

    /// Calls GET /customers/{customer_external_id}/payment_requests.
    pub async fn payment_requests(
        &self,
        customer_external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::PaymentRequestsPaginated> {
        self.client
            .request(
                "GET",
                "/customers/{customer_external_id}/payment_requests",
                &[("customer_external_id", customer_external_id)],
                options,
                None,
            )
            .await
    }

    /// Calls GET /customers/{customer_external_id}/payment_methods.
    pub async fn payment_methods(
        &self,
        customer_external_id: &str,
        options: Option<&Query>,
    ) -> Result<models::PaymentMethodsPaginated> {
        self.client
            .request(
                "GET",
                "/customers/{customer_external_id}/payment_methods",
                &[("customer_external_id", customer_external_id)],
                options,
                None,
            )
            .await
    }

    /// Calls DELETE /customers/{customer_external_id}/payment_methods/{lago_id}.
    pub async fn destroy_payment_method(
        &self,
        customer_external_id: &str,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::PaymentMethodObject> {
        let response: models::PaymentMethod = self
            .client
            .request(
                "DELETE",
                "/customers/{customer_external_id}/payment_methods/{lago_id}",
                &[
                    ("customer_external_id", customer_external_id),
                    ("lago_id", lago_id),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.payment_method)
    }

    /// Calls PUT /customers/{customer_external_id}/payment_methods/{lago_id}/set_as_default.
    pub async fn set_default_payment_method(
        &self,
        customer_external_id: &str,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::PaymentMethodObject> {
        let response: models::PaymentMethod = self
            .client
            .request(
                "PUT",
                "/customers/{customer_external_id}/payment_methods/{lago_id}/set_as_default",
                &[
                    ("customer_external_id", customer_external_id),
                    ("lago_id", lago_id),
                ],
                options,
                None,
            )
            .await?;
        Ok(*response.payment_method)
    }
}
