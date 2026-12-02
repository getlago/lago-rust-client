// Operations from Lago OpenAPI fdb05a70dea2c243467b0dd886416d38a2159e8f.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct SecurityLog<'a> {
    pub(super) client: &'a Client,
}
impl SecurityLog<'_> {
    /// Calls GET /security_logs.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::SecurityLogsPaginated> {
        self.client
            .request("GET", "/security_logs", &[], options, None)
            .await
    }

    /// Calls GET /security_logs/{log_id}.
    pub async fn get(
        &self,
        log_id: &str,
        options: Option<&Query>,
    ) -> Result<models::SecurityLogObject> {
        let response: models::SecurityLog = self
            .client
            .request(
                "GET",
                "/security_logs/{log_id}",
                &[("log_id", log_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.security_log)
    }
}
