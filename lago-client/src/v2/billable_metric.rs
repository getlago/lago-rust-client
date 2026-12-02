// Operations from Lago OpenAPI a63d2a81b6302d2539b64acec9dc94b1f57e1af0.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct BillableMetric<'a> {
    pub(super) client: &'a Client,
}
impl BillableMetric<'_> {
    /// Calls GET /billable_metrics.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::BillableMetricsPaginated> {
        self.client
            .request("GET", "/billable_metrics", &[], options, None)
            .await
    }

    /// Calls POST /billable_metrics.
    pub async fn create(
        &self,
        input: &models::BillableMetricCreate,
        options: Option<&Query>,
    ) -> Result<models::BillableMetricEndpointObject> {
        let response: models::BillableMetric = self
            .client
            .request(
                "POST",
                "/billable_metrics",
                &[],
                options,
                Some(super::body("billable_metric", input)?),
            )
            .await?;
        Ok(*response.billable_metric)
    }

    /// Calls GET /billable_metrics/{code}.
    pub async fn get(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::BillableMetricEndpointObject> {
        let response: models::BillableMetric = self
            .client
            .request(
                "GET",
                "/billable_metrics/{code}",
                &[("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.billable_metric)
    }

    /// Calls PUT /billable_metrics/{code}.
    pub async fn update(
        &self,
        input: &models::BillableMetricUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::BillableMetricEndpointObject> {
        let response: models::BillableMetric = self
            .client
            .request(
                "PUT",
                "/billable_metrics/{code}",
                &[("code", code)],
                options,
                Some(super::body("billable_metric", input)?),
            )
            .await?;
        Ok(*response.billable_metric)
    }

    /// Calls PATCH /billable_metrics/{code}.
    pub async fn patch(
        &self,
        input: &models::BillableMetricUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::BillableMetricEndpointObject> {
        let response: models::BillableMetric = self
            .client
            .request(
                "PATCH",
                "/billable_metrics/{code}",
                &[("code", code)],
                options,
                Some(super::body("billable_metric", input)?),
            )
            .await?;
        Ok(*response.billable_metric)
    }

    /// Calls DELETE /billable_metrics/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::BillableMetricEndpointObject> {
        let response: models::BillableMetric = self
            .client
            .request(
                "DELETE",
                "/billable_metrics/{code}",
                &[("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.billable_metric)
    }
}
