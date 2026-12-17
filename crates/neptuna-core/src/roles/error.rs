use axum::http::StatusCode;
use neptuna_api::error::ErrorResponse;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RolesError {
    #[error("Role with id {0} not found")]
    RoleNotFound(String),

    #[error("{0}")]
    Database(#[from] toasty::Error),
}

impl ErrorResponse for RolesError {
    fn status(&self) -> StatusCode {
        match self {
            RolesError::RoleNotFound(_) => StatusCode::NOT_FOUND,
            RolesError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn code(&self) -> &'static str {
        match self {
            RolesError::RoleNotFound(_) => "NOT_FOUND",
            RolesError::Database(_) => "INTERNAL_SERVER_ERROR",
        }
    }

    fn message(&self) -> String {
        match self {
            RolesError::RoleNotFound(id) => format!("Project with id {id} not found"),
            RolesError::Database(_) => "Internal server error".to_string(),
        }
    }
}
