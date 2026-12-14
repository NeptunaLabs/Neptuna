use neptuna_api::searchparams::SearchParams;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::{
    api::{
        auth::{self, AUTH_TAG},
        organizations::{self, ORGANIZATIONS_TAG},
        roles::{self, ROLES_TAG},
        users::{self, USERS_TAG},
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
        crate::api::organizations::patch::update,
        crate::api::organizations::delete::delete,
        crate::api::users::get::get_all,
        crate::api::users::get::get_by_id,
        crate::api::users::post::create,
        crate::api::users::patch::update,
        crate::api::users::delete::delete,
        crate::api::roles::get::get_all,
        crate::api::roles::get::get_by_id,
        crate::api::roles::get::permissions,
        crate::api::roles::post::create,
        crate::api::roles::patch::update,
        crate::api::roles::delete::delete,
    ),
    components(schemas(
        neptuna_api::error::ApiResponseError,
        neptuna_api::error::ApiValidationErrorField,
        SearchParams,
    )),
    tags(
        (name = AUTH_TAG, description = "Authentication related endpoints"),
        (name = ORGANIZATIONS_TAG, description = "Organizations related endpoints"),
        (name = USERS_TAG, description = "Users related endpoints"),
        (name = ROLES_TAG, description = "Roles related endpoints"),
    )
)]
pub struct ApiDoc;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .merge(auth::router())
        .merge(organizations::router())
        .merge(users::router())
        .merge(roles::router())
}
