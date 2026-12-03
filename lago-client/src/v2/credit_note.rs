// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct CreditNote<'a> {
    pub(super) client: &'a Client,
}
impl CreditNote<'_> {
    /// Calls GET /credit_notes.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::CreditNotesPaginated> {
        self.client
            .request("GET", "/credit_notes", &[], options, None)
            .await
    }

    /// Calls POST /credit_notes.
    pub async fn create(
        &self,
        input: &models::CreditNoteCreate,
        options: Option<&Query>,
    ) -> Result<models::CreditNoteObject> {
        let response: models::CreditNote = self
            .client
            .request(
                "POST",
                "/credit_notes",
                &[],
                options,
                Some(super::body("credit_note", input)?),
            )
            .await?;
        Ok(*response.credit_note)
    }

    /// Calls GET /credit_notes/{lago_id}.
    pub async fn get(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::CreditNoteObject> {
        let response: models::CreditNote = self
            .client
            .request(
                "GET",
                "/credit_notes/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.credit_note)
    }

    /// Calls PUT /credit_notes/{lago_id}.
    pub async fn update(
        &self,
        input: &models::CreditNoteUpdate,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::CreditNoteObject> {
        let response: models::CreditNote = self
            .client
            .request(
                "PUT",
                "/credit_notes/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                Some(super::body("credit_note", input)?),
            )
            .await?;
        Ok(*response.credit_note)
    }

    /// Calls PATCH /credit_notes/{lago_id}.
    pub async fn patch(
        &self,
        input: &models::CreditNoteUpdate,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::CreditNoteObject> {
        let response: models::CreditNote = self
            .client
            .request(
                "PATCH",
                "/credit_notes/{lago_id}",
                &[("lago_id", lago_id)],
                options,
                Some(super::body("credit_note", input)?),
            )
            .await?;
        Ok(*response.credit_note)
    }

    /// Calls POST /credit_notes/estimate.
    pub async fn estimate(
        &self,
        input: &models::CreditNoteEstimate,
        options: Option<&Query>,
    ) -> Result<models::EstimatedCreditNoteObject> {
        let response: models::EstimatedCreditNote = self
            .client
            .request(
                "POST",
                "/credit_notes/estimate",
                &[],
                options,
                Some(super::body("credit_note", input)?),
            )
            .await?;
        Ok(*response.estimated_credit_note)
    }

    /// Calls POST /credit_notes/{lago_id}/download_pdf.
    pub async fn download_pdf(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<Option<models::CreditNoteObject>> {
        let response: Option<models::CreditNote> = self
            .client
            .request(
                "POST",
                "/credit_notes/{lago_id}/download_pdf",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(response.map(|response| *response.credit_note))
    }

    /// Calls POST /credit_notes/{lago_id}/download_xml.
    pub async fn download_xml(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<Option<models::CreditNoteObject>> {
        let response: Option<models::CreditNote> = self
            .client
            .request(
                "POST",
                "/credit_notes/{lago_id}/download_xml",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(response.map(|response| *response.credit_note))
    }

    /// Calls POST /credit_notes/{lago_id}/resend_email.
    pub async fn resend_email(
        &self,
        lago_id: &str,
        input: &models::ResendEmailInput,
        options: Option<&Query>,
    ) -> Result<()> {
        self.client
            .request(
                "POST",
                "/credit_notes/{lago_id}/resend_email",
                &[("lago_id", lago_id)],
                options,
                Some(serde_json::to_value(input)?),
            )
            .await
    }

    /// Calls PUT /credit_notes/{lago_id}/void.
    pub async fn void(
        &self,
        lago_id: &str,
        options: Option<&Query>,
    ) -> Result<models::CreditNoteObject> {
        let response: models::CreditNote = self
            .client
            .request(
                "PUT",
                "/credit_notes/{lago_id}/void",
                &[("lago_id", lago_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.credit_note)
    }

    /// Calls POST /credit_notes/{credit_note_id}/metadata.
    pub async fn replace_metadata(
        &self,
        credit_note_id: &str,
        input: &std::collections::BTreeMap<String, Option<String>>,
        options: Option<&Query>,
    ) -> Result<Option<std::collections::BTreeMap<String, serde_json::Value>>> {
        let response: models::Metadata = self
            .client
            .request(
                "POST",
                "/credit_notes/{credit_note_id}/metadata",
                &[("credit_note_id", credit_note_id)],
                options,
                Some(super::body("metadata", input)?),
            )
            .await?;
        Ok(response.metadata)
    }

    /// Calls PUT /credit_notes/{credit_note_id}/metadata.
    pub async fn update_metadata(
        &self,
        credit_note_id: &str,
        input: &std::collections::BTreeMap<String, Option<String>>,
        options: Option<&Query>,
    ) -> Result<Option<std::collections::BTreeMap<String, serde_json::Value>>> {
        let response: models::Metadata = self
            .client
            .request(
                "PUT",
                "/credit_notes/{credit_note_id}/metadata",
                &[("credit_note_id", credit_note_id)],
                options,
                Some(super::body("metadata", input)?),
            )
            .await?;
        Ok(response.metadata)
    }

    /// Calls PATCH /credit_notes/{credit_note_id}/metadata.
    pub async fn patch_metadata(
        &self,
        credit_note_id: &str,
        input: &std::collections::BTreeMap<String, Option<String>>,
        options: Option<&Query>,
    ) -> Result<Option<std::collections::BTreeMap<String, serde_json::Value>>> {
        let response: models::Metadata = self
            .client
            .request(
                "PATCH",
                "/credit_notes/{credit_note_id}/metadata",
                &[("credit_note_id", credit_note_id)],
                options,
                Some(super::body("metadata", input)?),
            )
            .await?;
        Ok(response.metadata)
    }

    /// Calls DELETE /credit_notes/{credit_note_id}/metadata.
    pub async fn destroy_metadata(
        &self,
        credit_note_id: &str,
        options: Option<&Query>,
    ) -> Result<Option<std::collections::BTreeMap<String, serde_json::Value>>> {
        let response: models::Metadata = self
            .client
            .request(
                "DELETE",
                "/credit_notes/{credit_note_id}/metadata",
                &[("credit_note_id", credit_note_id)],
                options,
                None,
            )
            .await?;
        Ok(response.metadata)
    }

    /// Calls DELETE /credit_notes/{credit_note_id}/metadata/{key}.
    pub async fn destroy_metadata_key(
        &self,
        credit_note_id: &str,
        key: &str,
        options: Option<&Query>,
    ) -> Result<Option<std::collections::BTreeMap<String, serde_json::Value>>> {
        let response: models::Metadata = self
            .client
            .request(
                "DELETE",
                "/credit_notes/{credit_note_id}/metadata/{key}",
                &[("credit_note_id", credit_note_id), ("key", key)],
                options,
                None,
            )
            .await?;
        Ok(response.metadata)
    }
}
