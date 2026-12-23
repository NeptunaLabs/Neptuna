use neptuna_db::user::User as UserModel;
use serde::Serialize;
use utoipa::ToSchema;

use crate::role::Role;

#[derive(Serialize, ToSchema, Clone)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: String,
    pub owner: bool,
    pub role: Option<Role>,
    pub created_at: i64,
}

#[derive(ToSchema, Serialize)]
pub struct UserList {
    pub users: Vec<User>,
    pub total: u64,
}

// todo: probably redo this so Role won't be always required to pull from the database whenever we need user data
impl From<UserModel> for User {
    fn from(user: UserModel) -> Self {
        Self {
            id: user.id,
            username: user.username,
            email: user.email,
            owner: user.owner,
            role: user.role.map(|role| role.into()),
            created_at: user.created_at.as_millisecond(),
        }
    }
}
