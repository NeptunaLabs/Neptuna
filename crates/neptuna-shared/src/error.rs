use reqwest::StatusCode;
use serde::Serialize;
use utoipa::ToSchema;

pub trait ErrorResponse {
    fn status(&self) -> StatusCode;
    fn code(&self) -> &'static str;
    fn message(&self) -> String;
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApiResponseError {
    pub code: &'static str,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<ApiValidationErrorField>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_id: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ApiValidationErrorField {
    pub field: String,
    pub message: String,
}
