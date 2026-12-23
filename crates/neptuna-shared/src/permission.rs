use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;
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

    #[serde(rename = "roles:read")]
    RolesRead,
    #[serde(rename = "roles:create")]
    RolesCreate,
    #[serde(rename = "roles:update")]
    RolesUpdate,
    #[serde(rename = "roles:delete")]
    RolesDelete,

    #[serde(rename = "apikeys:read")]
    ApiKeysRead,
    #[serde(rename = "apikeys:create")]
    ApiKeysCreate,
    #[serde(rename = "apikeys:update")]
    ApiKeysUpdate,
    #[serde(rename = "apikeys:delete")]
    ApiKeysDelete,

    #[serde(rename = "users:read")]
    UsersRead,
    #[serde(rename = "users:create")]
    UsersCreate,
    #[serde(rename = "users:update")]
    UsersUpdate,
    #[serde(rename = "users:delete")]
    UsersDelete,
}

impl Permission {
    pub fn owner() -> HashSet<Permission> {
        Permission::iter().collect()
    }

    pub fn member() -> HashSet<Permission> {
        HashSet::from([Permission::OrganizationsRead])
    }

    pub fn group(&self) -> &'static str {
        match self {
            Permission::OrganizationsRead
            | Permission::OrganizationsCreate
            | Permission::OrganizationsUpdate
            | Permission::OrganizationsDelete => "Organizations",

            Permission::RolesRead
            | Permission::RolesCreate
            | Permission::RolesUpdate
            | Permission::RolesDelete => "Access control",

            Permission::ApiKeysRead
            | Permission::ApiKeysCreate
            | Permission::ApiKeysUpdate
            | Permission::ApiKeysDelete => "API",

            Permission::UsersRead
            | Permission::UsersCreate
            | Permission::UsersUpdate
            | Permission::UsersDelete => "Users",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Permission::OrganizationsRead => "View organizations",
            Permission::OrganizationsCreate => "Create organizations",
            Permission::OrganizationsUpdate => "Update organizations",
            Permission::OrganizationsDelete => "Delete organizations",

            Permission::RolesRead => "View roles",
            Permission::RolesCreate => "Create roles",
            Permission::RolesUpdate => "Update roles",
            Permission::RolesDelete => "Delete roles",

            Permission::ApiKeysRead => "View API keys",
            Permission::ApiKeysCreate => "Create API keys",
            Permission::ApiKeysUpdate => "Update API keys",
            Permission::ApiKeysDelete => "Delete API keys",

            Permission::UsersRead => "View users",
            Permission::UsersCreate => "Create users",
            Permission::UsersUpdate => "Update users",
            Permission::UsersDelete => "Delete users",
        }
    }
}
