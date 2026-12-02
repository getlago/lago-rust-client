// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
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
