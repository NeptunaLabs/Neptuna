use neptuna_utils::id::generate_id;

use crate::user::User;

#[derive(Debug, toasty::Model, Clone)]
pub struct Session {
    #[key]
    #[default(generate_id())]
    pub id: String,

    #[index]
    pub user_id: String,
    pub secret_hash: Vec<u8>,

    #[belongs_to(key = user_id, references = id)]
    pub user: toasty::Deferred<User>,

    pub expires_at: jiff::Timestamp,
    #[auto]
    pub updated_at: jiff::Timestamp,
    #[auto]
    pub created_at: jiff::Timestamp,
}
