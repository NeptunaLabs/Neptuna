use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::{
    api::{
        auth::{self, AUTH_TAG},
        organizations::{self, ORGANIZATIONS_TAG},
    },
    state::AppState,
};

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::api::auth::get::registration,
        crate::api::auth::get::me,
        crate::api::auth::post::sign_up,
        crate::api::auth::post::sign_in,
        crate::api::auth::post::sign_out,
        crate::api::organizations::get::get_all,
        crate::api::organizations::get::get_by_id,
        crate::api::organizations::get::get_system,
        crate::api::organizations::post::create,
        crate::api::organizations::post::update,
        crate::api::organizations::delete::delete,
    ),
    components(schemas(
        neptuna_shared::error::ApiResponseError,
        neptuna_shared::error::ApiValidationErrorField
    )),
    tags(
        (name = AUTH_TAG, description = "Authentication related endpoints"),
        (name = ORGANIZATIONS_TAG, description = "Organizations related endpoints"),
    )
)]
pub struct ApiDoc;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .merge(auth::router())
        .merge(organizations::router())
}
