use neptuna_shared::permission::Permission;
use neptuna_utils::id::generate_id;
use toasty::{Deferred, Json};

use crate::user::User;

#[derive(Debug, toasty::Model)]
pub struct Role {
    #[key]
    #[default(generate_id())]
    pub id: String,

    #[unique]
    pub name: String,
    pub description: Option<String>,

    #[default(false)]
    pub system: bool,

    #[column(type = json)]
    pub permissions: Json<Vec<Permission>>,

    #[has_many]
    pub users: Deferred<Vec<User>>,

    #[auto]
    pub updated_at: jiff::Timestamp,
    #[auto]
    pub created_at: jiff::Timestamp,
}
