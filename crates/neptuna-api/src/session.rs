use neptuna_db::session::Session as SessionModel;

#[derive(Clone)]
pub struct Session {
    pub id: String,
    pub user_id: String,

    pub expires_at: jiff::Timestamp,
    pub updated_at: jiff::Timestamp,
    pub created_at: jiff::Timestamp,
}

impl From<SessionModel> for Session {
    fn from(session: SessionModel) -> Self {
        Self {
            id: session.id,
            user_id: session.user_id,
            expires_at: session.expires_at,
            updated_at: session.updated_at,
            created_at: session.created_at,
        }
    }
}
