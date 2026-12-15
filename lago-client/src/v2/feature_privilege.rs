// Operations from Lago OpenAPI 7991669dbcb1b97b6fa841b1e8114efe97d0a9b3.
use super::{Client, Query};
use lago_types::v2::{error::Result, models};

pub struct FeaturePrivilege<'a> {
    pub(super) client: &'a Client,
    pub(super) feature_code: String,
}
impl FeaturePrivilege<'_> {
    /// Calls GET /features/{feature_code}/privileges.
    pub async fn get_all(
        &self,
        options: Option<&Query>,
    ) -> Result<models::FeaturePrivilegesCollection> {
        self.client
            .request(
                "GET",
                "/features/{feature_code}/privileges",
                &[("feature_code", self.feature_code.as_str())],
                options,
                None,
            )
            .await
    }

    /// Calls POST /features/{feature_code}/privileges.
    pub async fn create(
        &self,
        input: &models::FeaturePrivilegeCreate,
        options: Option<&Query>,
    ) -> Result<models::FeaturePrivilegeObject> {
        let response: models::FeaturePrivilege = self
            .client
            .request(
                "POST",
                "/features/{feature_code}/privileges",
                &[("feature_code", self.feature_code.as_str())],
                options,
                Some(super::body("privilege", input)?),
            )
            .await?;
        Ok(*response.privilege)
    }

    /// Calls GET /features/{feature_code}/privileges/{code}.
    pub async fn get(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::FeaturePrivilegeObject> {
        let response: models::FeaturePrivilege = self
            .client
            .request(
                "GET",
                "/features/{feature_code}/privileges/{code}",
                &[("feature_code", self.feature_code.as_str()), ("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.privilege)
    }

    /// Calls PUT /features/{feature_code}/privileges/{code}.
    pub async fn update(
        &self,
        input: &models::FeaturePrivilegeUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::FeaturePrivilegeObject> {
        let response: models::FeaturePrivilege = self
            .client
            .request(
                "PUT",
                "/features/{feature_code}/privileges/{code}",
                &[("feature_code", self.feature_code.as_str()), ("code", code)],
                options,
                Some(super::body("privilege", input)?),
            )
            .await?;
        Ok(*response.privilege)
    }

    /// Calls PATCH /features/{feature_code}/privileges/{code}.
    pub async fn patch(
        &self,
        input: &models::FeaturePrivilegeUpdate,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::FeaturePrivilegeObject> {
        let response: models::FeaturePrivilege = self
            .client
            .request(
                "PATCH",
                "/features/{feature_code}/privileges/{code}",
                &[("feature_code", self.feature_code.as_str()), ("code", code)],
                options,
                Some(super::body("privilege", input)?),
            )
            .await?;
        Ok(*response.privilege)
    }

    /// Calls DELETE /features/{feature_code}/privileges/{code}.
    pub async fn delete(
        &self,
        code: &str,
        options: Option<&Query>,
    ) -> Result<models::FeaturePrivilegeObject> {
        let response: models::FeaturePrivilege = self
            .client
            .request(
                "DELETE",
                "/features/{feature_code}/privileges/{code}",
                &[("feature_code", self.feature_code.as_str()), ("code", code)],
                options,
                None,
            )
            .await?;
        Ok(*response.privilege)
    }
}
