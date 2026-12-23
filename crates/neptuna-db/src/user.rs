use crate::{api_key::ApiKey, role::Role, session::Session};
use neptuna_utils::id::generate_id;

#[derive(Debug, toasty::Model)]
pub struct User {
    #[key]
    #[default(generate_id())]
    pub id: String,

    #[index]
    pub role_id: Option<String>,

    #[unique]
    pub email: String,
    pub username: String,

    #[default(false)]
    pub owner: bool,

    pub password_hash: Vec<u8>,
    pub password_salt: Vec<u8>,

    #[has_many]
    pub sessions: toasty::Deferred<Vec<Session>>,

    #[has_many]
    pub api_keys: toasty::Deferred<Vec<ApiKey>>,

    #[belongs_to(key = role_id, references = id)]
    pub role: Option<Role>,

    #[auto]
    pub updated_at: jiff::Timestamp,
    #[auto]
    pub created_at: jiff::Timestamp,
}
