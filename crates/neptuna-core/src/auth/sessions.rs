use constant_time_eq::constant_time_eq;
use jiff::{Span, Timestamp};
use neptuna_db::session::Session;
use neptuna_shared::session::SessionWithSecret;
use neptuna_utils::random::{generate_auth_secret, hash_auth_secret};

use crate::auth::error::AuthError;

#[derive(Clone)]
pub struct Sessions {
    db: toasty::Db,
}

impl Sessions {
    pub fn new(db: toasty::Db) -> Self {
        Self { db }
    }

    pub async fn create(&self, user_id: &str) -> Result<SessionWithSecret, AuthError> {
        let secret = generate_auth_secret();

        let secret_hash = hash_auth_secret(&secret);

        let now = Timestamp::now();

        let expires_at = now.checked_add(Span::new().hours(30 * 24))?;

        let result = toasty::create!(Session {
            user_id,
            secret_hash: secret_hash.clone(),
            expires_at,
            updated_at: now,
            created_at: now,
        })
        .exec(&mut self.db.clone())
        .await?;

        Ok(SessionWithSecret {
            id: result.id,
            user_id: user_id.to_string(),
            secret,
            expires_at,
            updated_at: now,
            created_at: now,
        })
    }

    pub async fn get_by_id(&self, id: &str) -> Result<Option<Session>, AuthError> {
        let session = Session::filter_by_id(id)
            .first()
            .exec(&mut self.db.clone())
            .await?;

        Ok(session)
    }

    pub async fn validate(&self, id: &str, secret: &[u8]) -> Result<Option<Session>, AuthError> {
        let mut db = self.db.clone();

        let session = Session::filter_by_id(id).first().exec(&mut db).await?;

        let Some(session) = session else {
            return Ok(None);
        };

        let secret_hash = hash_auth_secret(secret);

        if !constant_time_eq(&session.secret_hash, &secret_hash) {
            return Err(AuthError::InvalidSession);
        }

        if session.expires_at < Timestamp::now() {
            session.delete().exec(&mut db).await.ok();

            return Err(AuthError::SessionExpired);
        }

        Ok(Some(session))
    }

    pub async fn invalidate(&self, id: &str) -> Result<(), AuthError> {
        Session::filter_by_id(id)
            .delete()
            .exec(&mut self.db.clone())
            .await?;

        Ok(())
    }

    pub async fn invalidate_all(&self, user_id: &str) -> Result<(), AuthError> {
        Session::filter_by_user_id(user_id)
            .delete()
            .exec(&mut self.db.clone())
            .await
            .map_err(AuthError::Database)
    }
}
