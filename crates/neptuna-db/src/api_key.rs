use neptuna_shared::permission::Permission;
use neptuna_utils::id::generate_id;
use toasty::{Deferred, Json};

use crate::user::User;

#[derive(Debug, toasty::Model)]
pub struct ApiKey {
    #[key]
    #[default(generate_id())]
    pub id: String,

    #[index]
    pub user_id: String,

    pub secret_hash: Vec<u8>,

    pub name: String,
    pub description: Option<String>,

    #[column(type = json)]
    pub permissions: Json<Vec<Permission>>,

    #[belongs_to(key = user_id, references = id)]
    pub user: Deferred<User>,

    pub expires_at: Option<jiff::Timestamp>,
    #[auto]
    pub updated_at: jiff::Timestamp,
    #[auto]
    pub created_at: jiff::Timestamp,
}
