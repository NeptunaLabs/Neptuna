use axum::{extract::FromRequestParts, http::request::Parts};
use neptuna_core::auth::error::AuthError;
use neptuna_db::{session::Session, user::User};

use crate::error::AppError;

#[derive(Clone)]
pub struct AuthSession {
    pub user: Option<User>,
    pub session: Option<Session>,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
}

pub struct ProtectedAuthSession {
    pub user: User,
    pub session: Session,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
}

impl<S> FromRequestParts<S> for ProtectedAuthSession
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth = parts
            .extensions
            .get::<AuthSession>()
            .cloned()
            .ok_or(AuthError::InvalidSession)?;

        let (Some(user), Some(session)) = (auth.user, auth.session) else {
            return Err(AuthError::InvalidSession.into());
        };

        Ok(Self {
            user,
            session,
            ip: auth.ip,
            user_agent: auth.user_agent,
        })
    }
}
