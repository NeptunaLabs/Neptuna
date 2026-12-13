use crate::session::Session;
use neptuna_shared::user::User as APIUser;
use neptuna_utils::id::generate_id;

#[derive(Debug, toasty::Model, Clone)]
pub struct User {
    #[key]
    #[default(generate_id())]
    pub id: String,

    #[unique]
    pub email: String,
    pub username: String,

    pub password_hash: Vec<u8>,
    pub password_salt: Vec<u8>,

    #[has_many]
    pub sessions: toasty::Deferred<Vec<Session>>,

    #[auto]
    pub updated_at: jiff::Timestamp,
    #[auto]
    pub created_at: jiff::Timestamp,
}

impl From<User> for APIUser {
    fn from(user: User) -> Self {
        Self {
            id: user.id.to_string(),
            username: user.username,
            email: user.email,
            created_at: user.created_at.as_millisecond(),
        }
    }
}
