use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use strum_macros::EnumIter;
use utoipa::ToSchema;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    ToSchema,
    EnumIter,
)]
pub enum Permission {
    #[serde(rename = "organizations:read")]
    OrganizationsRead,
    #[serde(rename = "organizations:create")]
    OrganizationsCreate,
    #[serde(rename = "organizations:update")]
    OrganizationsUpdate,
    #[serde(rename = "organizations:delete")]
    OrganizationsDelete,
}

impl Permission {
    pub fn new(permissions: serde_json::Value) -> HashSet<Self> {
        serde_json::from_value::<Vec<serde_json::Value>>(permissions)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|permission| serde_json::from_value(permission).ok())
            .collect()
    }

    pub fn group(&self) -> &'static str {
        match self {
            Permission::OrganizationsRead
            | Permission::OrganizationsCreate
            | Permission::OrganizationsUpdate
            | Permission::OrganizationsDelete => "Organizations",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Permission::OrganizationsRead => "View organizations",
            Permission::OrganizationsCreate => "Create organizations",
            Permission::OrganizationsUpdate => "Update organizations",
            Permission::OrganizationsDelete => "Delete organizations",
        }
    }
}
