use axum::http::StatusCode;
use neptuna_api::error::ErrorResponse;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiKeysError {
    #[error("API key with id {0} not found")]
    NotFound(String),

    #[error("Invalid api key")]
    Invalid,

    #[error("API key expired")]
    Expired,

    #[error(transparent)]
    Database(#[from] toasty::Error),
}

impl ErrorResponse for ApiKeysError {
    fn status(&self) -> StatusCode {
        match self {
            ApiKeysError::NotFound(_) => StatusCode::NOT_FOUND,
            ApiKeysError::Invalid | ApiKeysError::Expired => StatusCode::UNAUTHORIZED,
            ApiKeysError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn code(&self) -> &'static str {
        match self {
            ApiKeysError::NotFound(_) => "NOT_FOUND",
            ApiKeysError::Invalid | ApiKeysError::Expired => "UNAUTHORIZED",
            ApiKeysError::Database(_) => "INTERNAL_SERVER_ERROR",
        }
    }

    fn message(&self) -> String {
        match self {
            ApiKeysError::NotFound(id) => format!("API key with {id} not found"),
            ApiKeysError::Invalid | ApiKeysError::Expired => "Unauthorized".to_string(),
            ApiKeysError::Database(_) => "Internal server error".to_string(),
        }
    }
}
