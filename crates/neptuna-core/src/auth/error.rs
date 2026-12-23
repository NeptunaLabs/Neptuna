use axum::http::StatusCode;
use neptuna_api::error::ErrorResponse;
use neptuna_shared::permission::Permission;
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

    #[error("This endpoint requires a different authentication method")]
    InvalidAuthMethod,

    #[error("You are already authenticated")]
    AlreadyAuthenticated,

    #[error("Missing permission {0:?}")]
    MissingPermission(Permission),

    #[error(transparent)]
    Database(#[from] toasty::Error),

    #[error(transparent)]
    Timestamp(#[from] jiff::Error),

    #[error("Could not acquire a hashing permit")]
    PermitAcquisition(#[from] tokio::sync::AcquireError),

    #[error("argon2 error")]
    Argon2(argon2::Error),

    #[error("Blocking task failed")]
    TaskJoin(#[from] tokio::task::JoinError),
}

impl ErrorResponse for AuthError {
    fn status(&self) -> StatusCode {
        match self {
            AuthError::EmailAlreadyInUse => StatusCode::CONFLICT,
            AuthError::InvalidSession
            | AuthError::SessionExpired
            | AuthError::InvalidCredentials => StatusCode::UNAUTHORIZED,
            AuthError::MissingPermission(_)
            | AuthError::InvalidAuthMethod
            | AuthError::AlreadyAuthenticated => StatusCode::FORBIDDEN,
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
            AuthError::MissingPermission(_)
            | AuthError::InvalidAuthMethod
            | AuthError::AlreadyAuthenticated => "FORBIDDEN",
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
            AuthError::InvalidAuthMethod => {
                "This endpoint requires a different authentication method".to_string()
            }
            AuthError::AlreadyAuthenticated => "You are already authenticated".to_string(),
            AuthError::MissingPermission(_) => {
                "You do not have permission to perform this action".to_string()
            }
            AuthError::Argon2(_)
            | AuthError::Database(_)
            | AuthError::PermitAcquisition(_)
            | AuthError::TaskJoin(_)
            | AuthError::Timestamp(_) => "Internal Server Error.".to_string(),
        }
    }
}
