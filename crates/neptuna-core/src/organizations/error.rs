use axum::http::StatusCode;
use neptuna_shared::error::ErrorResponse;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrganizationsError {
    #[error("Organization with id {0} not found")]
    OrganizationNotFound(String),

    #[error("System organization was not found")]
    SystemOrganizationNotFound,

    #[error("{0}")]
    Database(#[from] toasty::Error),
}

impl ErrorResponse for OrganizationsError {
    fn status(&self) -> StatusCode {
        match self {
            OrganizationsError::OrganizationNotFound(_) => StatusCode::NOT_FOUND,
            OrganizationsError::Database(_) | OrganizationsError::SystemOrganizationNotFound => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }

    fn code(&self) -> &'static str {
        match self {
            OrganizationsError::OrganizationNotFound(_) => "ORGANIZATION_NOT_FOUND",
            OrganizationsError::Database(_) | OrganizationsError::SystemOrganizationNotFound => {
                "INTERNAL_SERVER_ERROR"
            }
        }
    }

    fn message(&self) -> String {
        match self {
            OrganizationsError::OrganizationNotFound(id) => {
                format!("Organization with id {id} not found")
            }
            OrganizationsError::Database(_) | OrganizationsError::SystemOrganizationNotFound => {
                "Internal server error".to_string()
            }
        }
    }
}
