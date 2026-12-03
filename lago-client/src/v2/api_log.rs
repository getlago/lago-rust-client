// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct ApiLog<'a> {
    pub(super) client: &'a Client,
}
impl ApiLog<'_> {
    /// Calls GET /api_logs.
    pub async fn get_all(&self, options: Option<&Query>) -> Result<models::ApiLogsPaginated> {
        self.client
            .request("GET", "/api_logs", &[], options, None)
            .await
    }

    /// Calls GET /api_logs/{request_id}.
    pub async fn get(
        &self,
        request_id: &str,
        options: Option<&Query>,
    ) -> Result<models::ApiLogObject> {
        let response: models::ApiLog = self
            .client
            .request(
                "GET",
                "/api_logs/{request_id}",
                &[("request_id", request_id)],
                options,
                None,
            )
            .await?;
        Ok(*response.api_log)
    }
}
