use neptuna_db::{role::Role as RoleModel, user::User as UserModel};
use serde::Serialize;
use utoipa::ToSchema;

use crate::role::Role;

#[derive(Serialize, ToSchema, Clone)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: String,
    pub role: Role,
    pub created_at: i64,
}

impl From<(UserModel, RoleModel)> for User {
    fn from((user, role): (UserModel, RoleModel)) -> Self {
        Self {
            id: user.id,
            username: user.username,
            email: user.email,
            role: role.into(),
            created_at: user.created_at.as_millisecond(),
        }
    }
}

// todo: probably redo this so Role won't be always required to pull from the database whenever we need user data
impl From<UserModel> for User {
    fn from(user: UserModel) -> Self {
        Self {
            id: user.id,
            username: user.username,
            email: user.email,
            role: user.role.into(),
            created_at: user.created_at.as_millisecond(),
        }
    }
}
