//! Types for the native API v2 endpoints.

pub mod error;
pub mod models;
mod optional;

pub use optional::Optional;

/// OpenAPI revision used for the v2 models.
pub const OPENAPI_REVISION: &str = "7991669dbcb1b97b6fa841b1e8114efe97d0a9b3";

fn required_nullable<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    Option::deserialize(deserializer)
}

mod rate_properties {
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeMap;

    pub fn deserialize<'de, D>(
        deserializer: D,
    ) -> Result<BTreeMap<String, serde_json::Value>, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let fields = BTreeMap::<String, serde_json::Value>::deserialize(deserializer)?;
        if fields.contains_key("pricing_group_keys") {
            return Err(serde::de::Error::custom(
                "pricing_group_keys is not supported in rate_properties",
            ));
        }
        Ok(fields)
    }

    pub fn serialize<S>(
        fields: &BTreeMap<String, serde_json::Value>,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        if fields.contains_key("pricing_group_keys") {
            return Err(serde::ser::Error::custom(
                "pricing_group_keys is not supported in rate_properties",
            ));
        }
        fields.serialize(serializer)
    }
}

use serde::Deserialize;
