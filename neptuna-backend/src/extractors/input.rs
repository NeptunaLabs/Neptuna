use axum::{
    Json,
    extract::{FromRequest, Request, rejection::JsonRejection},
};
use serde::de::DeserializeOwned;
use validator::Validate;

use crate::error::AppError;

pub struct Input<T>(pub T);

impl<T, S> FromRequest<S> for Input<T>
where
    T: DeserializeOwned + Validate,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(req, state)
            .await
            .map_err(|rejection| match rejection {
                JsonRejection::MissingJsonContentType(rejection) => {
                    AppError::UnsupportedMediaType(rejection.body_text())
                }
                JsonRejection::JsonDataError(rejection) => {
                    AppError::BadRequest(rejection.body_text())
                }
                JsonRejection::JsonSyntaxError(rejection) => {
                    AppError::BadRequest(rejection.body_text())
                }
                JsonRejection::BytesRejection(rejection) => {
                    AppError::BadRequest(rejection.body_text())
                }
                rejection => AppError::BadRequest(rejection.body_text()),
            })?;

        value.validate()?;

        Ok(Self(value))
    }
}
