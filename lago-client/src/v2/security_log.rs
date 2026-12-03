// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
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
