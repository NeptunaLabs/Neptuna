use axum::http::StatusCode;
use neptuna_shared::error::ErrorResponse;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Email already in use")]
    EmailAlreadyInUse,

    #[error("Invalid credentials")]
    InvalidCredentials,

    #[error("Invalid session")]
    InvalidSession,

    #[error("Session expired")]
    SessionExpired,

    #[error("{0}")]
    Database(#[from] toasty::Error),

    #[error("{0}")]
    Timestamp(#[from] jiff::Error),

    #[error("could not acquire a hashing permit")]
    PermitAcquisition(#[from] tokio::sync::AcquireError),

    #[error("argon2 error: {0}")]
    Argon2(argon2::Error),

    #[error("blocking task failed")]
    TaskJoin(#[from] tokio::task::JoinError),
}

impl ErrorResponse for AuthError {
    fn status(&self) -> StatusCode {
        match self {
            AuthError::EmailAlreadyInUse => StatusCode::CONFLICT,
            AuthError::InvalidSession
            | AuthError::SessionExpired
            | AuthError::InvalidCredentials => StatusCode::UNAUTHORIZED,
            AuthError::Argon2(_)
            | AuthError::Database(_)
            | AuthError::PermitAcquisition(_)
            | AuthError::TaskJoin(_)
            | AuthError::Timestamp(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn code(&self) -> &'static str {
        match self {
            AuthError::EmailAlreadyInUse => "EMAIL_ALREADY_IN_USE",
            AuthError::InvalidSession | AuthError::SessionExpired => "UNAUTHORIZED",
            AuthError::InvalidCredentials => "INVALID_CREDENTIALS",
            AuthError::Argon2(_)
            | AuthError::Database(_)
            | AuthError::PermitAcquisition(_)
            | AuthError::TaskJoin(_)
            | AuthError::Timestamp(_) => "INTERNAL_SERVER_ERROR",
        }
    }

    fn message(&self) -> String {
        match self {
            AuthError::EmailAlreadyInUse => "Email address is already in use.".to_string(),
            AuthError::InvalidSession | AuthError::SessionExpired => "Unauthorized".to_string(),
            AuthError::InvalidCredentials => "Invalid credentials".to_string(),
            AuthError::Argon2(_)
            | AuthError::Database(_)
            | AuthError::PermitAcquisition(_)
            | AuthError::TaskJoin(_)
            | AuthError::Timestamp(_) => "Internal Server Error.".to_string(),
        }
    }
}
