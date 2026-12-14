use std::collections::HashSet;

use neptuna_db::role::Role as RoleModel;
use neptuna_shared::permission::Permission;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Role {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub system: bool,
    pub permissions: HashSet<Permission>,
    pub created_at: i64,
}

impl From<RoleModel> for Role {
    fn from(role: RoleModel) -> Self {
        Self {
            id: role.id,
            name: role.name,
            description: role.description,
            system: role.system,
            permissions: role.permissions.0.into_iter().collect(),
            created_at: role.created_at.as_millisecond(),
        }
    }
}
