// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct ActivityLog<'a> {
    pub(super) client: &'a Client,
}
impl ActivityLog<'_> {
    /// Calls GET /activity_logs.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::ActivityLogsPaginated> {
        self.client
            .request("GET", "/activity_logs", &[], options, None)
            .await
    }

    /// Calls GET /activity_logs/{activity_id}.
    pub async fn get(
        &self,
        activity_id: &str,
        options: Option<&Query>,
    ) -> Result<models::ActivityLogObject> {
        let response: models::ActivityLog = self
            .client
            .request(
                "GET",
                "/activity_logs/{activity_id}",
                &[("activity_id", activity_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.activity_log)
    }
}
