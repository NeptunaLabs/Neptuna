use axum::routing::get as get_route;
use utoipa_axum::router::OpenApiRouter;

use crate::state::AppState;

pub const ORGANIZATIONS_TAG: &str = "organizations";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .route("/organizations", get_route(get::get_all).post(post::create))
        .route(
            "/organizations/{organization_id}",
            get_route(get::get_by_id)
                .patch(patch::update)
                .delete(delete::delete),
        )
        .route("/organizations/system", get_route(get::get_system))
}

pub mod get {
    use axum::{Json, extract::State, response::IntoResponse};
    use neptuna_api::{error::ApiResponseError, organization::Organization};
    use neptuna_shared::permission::Permission;

    use crate::{
        api::organizations::ORGANIZATIONS_TAG,
        error::AppError,
        extractors::{auth::ProtectedAuthSession, path::Path},
        state::AppState,
    };

    #[utoipa::path(
        get,
        path = "/api/organizations",
        operation_id = "organizationsGetAll",
        responses(
            (status = OK, body = Vec<Organization>),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
        ),
        tag = ORGANIZATIONS_TAG,
    )]
    pub async fn get_all(
        State(state): State<AppState>,
        session: ProtectedAuthSession,
    ) -> Result<impl IntoResponse, AppError> {
        session.require(Permission::OrganizationsRead)?;

        let organizations = state.organizations.get_all().await?;

        Ok(Json(
            organizations
                .into_iter()
                .map(Organization::from)
                .collect::<Vec<_>>(),
        ))
    }

    #[utoipa::path(
        get,
        path = "/api/organizations/{organization_id}",
        operation_id = "organizationsGetById",
        params(
            ("organization_id" = String, description = "The organization ID"),
        ),
        responses(
            (status = OK, body = Organization),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = NOT_FOUND, body = ApiResponseError),
        ),
        tag = ORGANIZATIONS_TAG,
    )]
    pub async fn get_by_id(
        State(state): State<AppState>,
        session: ProtectedAuthSession,
        Path(organization_id): Path<String>,
    ) -> Result<impl IntoResponse, AppError> {
        session.require(Permission::OrganizationsRead)?;

        let organization = state
            .organizations
            .get_by_id(&organization_id)
            .await?
            .ok_or(AppError::not_found("Organization", organization_id))?;

        Ok(Json(Organization::from(organization)))
    }

    #[utoipa::path(
        get,
        path = "/api/organizations/system",
        operation_id = "organizationsGetSystem",
        responses(
            (status = OK, body = Organization),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
        ),
        tag = ORGANIZATIONS_TAG,
    )]
    pub async fn get_system(
        State(state): State<AppState>,
        session: ProtectedAuthSession,
    ) -> Result<impl IntoResponse, AppError> {
        session.require(Permission::OrganizationsRead)?;

        let system_organization = state.organizations.get_system().await?;

        Ok(Json(Organization::from(system_organization)))
    }
}

pub mod post {
    use axum::{Json, extract::State, response::IntoResponse};
    use neptuna_api::{error::ApiResponseError, organization::Organization};
    use neptuna_shared::permission::Permission;
    use serde::Deserialize;
    use utoipa::ToSchema;
    use validator::Validate;

    use crate::{
        api::organizations::ORGANIZATIONS_TAG,
        error::AppError,
        extractors::{auth::ProtectedAuthSession, input::Input},
        state::AppState,
    };

    #[derive(Deserialize, ToSchema, Validate)]
    pub struct OrganizationCreateRequest {
        #[validate(length(min = 1, max = 20, message = "Organization name is required"))]
        #[schema(min_length = 1, max_length = 20)]
        pub name: String,
    }

    #[utoipa::path(
        post,
        path = "/api/organizations",
        operation_id = "organizationsCreate",
        request_body = OrganizationCreateRequest,
        responses(
            (status = OK, body = Organization),
            (status = BAD_REQUEST, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNSUPPORTED_MEDIA_TYPE, body = ApiResponseError),
            (status = UNPROCESSABLE_ENTITY, body = ApiResponseError),
        ),
        tag = ORGANIZATIONS_TAG,
    )]
    pub async fn create(
        State(state): State<AppState>,
        session: ProtectedAuthSession,
        Input(input): Input<OrganizationCreateRequest>,
    ) -> Result<impl IntoResponse, AppError> {
        session.require(Permission::OrganizationsCreate)?;

        let organization = state.organizations.create(&input.name).await?;

        Ok(Json(Organization::from(organization)))
    }
}

pub mod patch {
    use axum::{Json, extract::State, response::IntoResponse};
    use neptuna_api::{error::ApiResponseError, organization::Organization};
    use neptuna_shared::permission::Permission;
    use serde::Deserialize;
    use utoipa::ToSchema;
    use validator::Validate;

    use crate::{
        api::organizations::ORGANIZATIONS_TAG,
        error::AppError,
        extractors::{auth::ProtectedAuthSession, input::Input, path::Path},
        state::AppState,
    };

    #[derive(Deserialize, ToSchema, Validate)]
    pub struct OrganizationUpdateRequest {
        #[validate(length(
            max = 20,
            message = "Organization name cannot be longer than 20 characters."
        ))]
        #[schema(max_length = 20)]
        pub name: Option<String>,
    }

    #[utoipa::path(
        post,
        path = "/api/organizations/{organization_id}",
        operation_id = "organizationsUpdate",
        request_body = OrganizationUpdateRequest,
        params(
            ("organization_id" = String, description = "The organization ID"),
        ),
        responses(
            (status = OK, body = Organization),
            (status = BAD_REQUEST, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = NOT_FOUND, body = ApiResponseError),
            (status = UNSUPPORTED_MEDIA_TYPE, body = ApiResponseError),
            (status = UNPROCESSABLE_ENTITY, body = ApiResponseError),
        ),
        tag = ORGANIZATIONS_TAG,
    )]
    pub async fn update(
        State(state): State<AppState>,
        session: ProtectedAuthSession,
        Path(organization_id): Path<String>,
        Input(input): Input<OrganizationUpdateRequest>,
    ) -> Result<impl IntoResponse, AppError> {
        session.require(Permission::OrganizationsUpdate)?;

        let organization = state
            .organizations
            .update(&organization_id, input.name)
            .await?;

        Ok(Json(Organization::from(organization)))
    }
}

pub mod delete {
    use axum::{extract::State, http::StatusCode, response::IntoResponse};
    use neptuna_api::error::ApiResponseError;
    use neptuna_core::organizations::error::OrganizationsError;
    use neptuna_shared::permission::Permission;

    use crate::{
        api::organizations::ORGANIZATIONS_TAG,
        error::AppError,
        extractors::{auth::ProtectedAuthSession, path::Path},
        state::AppState,
    };

    #[utoipa::path(
        delete,
        path = "/api/organizations/{organization_id}",
        operation_id = "organizationsDeleteById",
        params(
            ("organization_id" = String, description = "The organization ID"),
        ),
        responses(
            (status = NO_CONTENT),
            (status = BAD_REQUEST, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = NOT_FOUND, body = ApiResponseError),
        ),
        tag = ORGANIZATIONS_TAG,
    )]
    pub async fn delete(
        State(state): State<AppState>,
        session: ProtectedAuthSession,
        Path(organization_id): Path<String>,
    ) -> Result<impl IntoResponse, AppError> {
        session.require(Permission::OrganizationsDelete)?;

        let organization = state
            .organizations
            .get_by_id(&organization_id)
            .await?
            .ok_or_else(|| {
                AppError::Organizations(OrganizationsError::OrganizationNotFound(organization_id))
            })?;

        if organization.system {
            return Err(AppError::Forbidden(
                "The system organization cannot be deleted".to_string(),
            ));
        }

        Ok(StatusCode::NO_CONTENT)
    }
}
