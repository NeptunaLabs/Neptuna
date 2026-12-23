use std::fmt::Display;

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use data_encoding::HEXLOWER;
use neptuna_api::error::{ApiResponseError, ApiValidationErrorField, ErrorResponse};
use neptuna_core::{
    api_keys::error::ApiKeysError, auth::error::AuthError,
    organizations::error::OrganizationsError, roles::error::RolesError,
};
use neptuna_utils::random::generate_random_secure_bytes;
use thiserror::Error;
use time::error::ComponentRange;
use validator::ValidationErrors;

use crate::utils::error::error_chain;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    NotFound(String),

    #[error("{0}")]
    BadRequest(String),

    #[error("{0}")]
    Forbidden(String),

    #[error("{0}")]
    UnsupportedMediaType(String),

    #[error("{0}")]
    Conflict(String),

    #[error("{0}")]
    Internal(String),

    #[error("Timestamp is out of range")]
    TimestampOutOfRange(#[from] ComponentRange),

    #[error("Validation failed")]
    Validation(#[from] ValidationErrors),

    #[error(transparent)]
    Auth(#[from] AuthError),

    #[error(transparent)]
    Roles(#[from] RolesError),

    #[error(transparent)]
    ApiKeys(#[from] ApiKeysError),

    #[error(transparent)]
    Organizations(#[from] OrganizationsError),

    #[error(transparent)]
    Database(#[from] toasty::Error),
}

impl AppError {
    pub fn not_found(resource: &str, id: impl Display) -> Self {
        Self::NotFound(format!("{resource} with id {id} not found"))
    }

    pub fn render(&self) -> (StatusCode, ApiResponseError) {
        let status = self.status();
        let code = self.code();

        let error_id = if status.is_server_error() {
            Some(HEXLOWER.encode(&generate_random_secure_bytes(8)))
        } else {
            None
        };

        self.log(status, code, error_id.as_deref());

        let errors = match self {
            AppError::Validation(errors) => Some(
                errors
                    .field_errors()
                    .iter()
                    .flat_map(|(field, field_errors)| {
                        field_errors.iter().map(|error| ApiValidationErrorField {
                            field: field.to_string(),
                            message: error
                                .message
                                .as_ref()
                                .map(ToString::to_string)
                                .unwrap_or_else(|| error.code.to_string()),
                        })
                    })
                    .collect(),
            ),
            _ => None,
        };

        (
            status,
            ApiResponseError {
                code,
                message: self.message(),
                errors,
                error_id,
            },
        )
    }

    fn log(&self, status: StatusCode, code: &'static str, error_id: Option<&str>) {
        let error_id = error_id.unwrap_or("-");

        if status.is_server_error() {
            tracing::error!(
                error.id = error_id,
                error.code = code,
                error.status = status.as_u16(),
                error = error_chain(self),
                "request failed"
            );
        } else if matches!(status, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) {
            tracing::warn!(
                error.code = code,
                error.status = status.as_u16(),
                error = error_chain(self),
                "request rejected"
            );
        } else {
            tracing::debug!(
                error.code = code,
                error.status = status.as_u16(),
                error = error_chain(self),
                "request rejected"
            );
        }
    }
}

impl ErrorResponse for AppError {
    fn status(&self) -> StatusCode {
        match self {
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Forbidden(_) => StatusCode::FORBIDDEN,
            AppError::Conflict(_) => StatusCode::CONFLICT,
            AppError::UnsupportedMediaType(_) => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            AppError::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::TimestampOutOfRange(_) | AppError::Database(_) | AppError::Internal(_) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
            AppError::Auth(error) => error.status(),
            AppError::Organizations(error) => error.status(),
            AppError::Roles(error) => error.status(),
            AppError::ApiKeys(error) => error.status(),
        }
    }

    fn code(&self) -> &'static str {
        match self {
            AppError::NotFound(_) => "NOT_FOUND",
            AppError::BadRequest(_) => "BAD_REQUEST",
            AppError::Forbidden(_) => "FORBIDDEN",
            AppError::Conflict(_) => "CONFLICT",
            AppError::UnsupportedMediaType(_) => "UNSUPPORTED_MEDIA_TYPE",
            AppError::Validation(_) => "VALIDATION_ERROR",
            AppError::TimestampOutOfRange(_) | AppError::Database(_) | AppError::Internal(_) => {
                "INTERNAL_SERVER_ERROR"
            }
            AppError::Auth(error) => error.code(),
            AppError::Organizations(error) => error.code(),
            AppError::Roles(error) => error.code(),
            AppError::ApiKeys(error) => error.code(),
        }
    }

    fn message(&self) -> String {
        match self {
            AppError::BadRequest(message)
            | AppError::UnsupportedMediaType(message)
            | AppError::NotFound(message)
            | AppError::Forbidden(message)
            | AppError::Conflict(message) => message.clone(),
            AppError::Validation(_) => "Validation failed".to_string(),
            AppError::TimestampOutOfRange(_) | AppError::Database(_) | AppError::Internal(_) => {
                "Internal server error".to_string()
            }
            AppError::Auth(error) => error.message(),
            AppError::Organizations(error) => error.message(),
            AppError::Roles(error) => error.message(),
            AppError::ApiKeys(error) => error.message(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, body) = self.render();

        (status, Json(body)).into_response()
    }
}
