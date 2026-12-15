use axum::routing::get as get_route;
use utoipa_axum::router::OpenApiRouter;

use crate::state::AppState;

pub const ROLES_TAG: &str = "roles";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .route("/roles", get_route(get::get_all).post(post::create))
        .route(
            "/roles/{id}",
            get_route(get::get_by_id)
                .patch(patch::update)
                .delete(delete::delete),
        )
        .route("/roles/permissions", get_route(get::permissions))
}

pub mod get {
    use axum::{Json, extract::State, response::IntoResponse};
    use neptuna_api::{error::ApiResponseError, role::Role, searchparams::SearchParams};
    use neptuna_core::auth::roles::OWNER_ROLE;
    use neptuna_shared::permission::Permission;
    use serde::Serialize;
    use strum::IntoEnumIterator;
    use utoipa::ToSchema;

    use crate::{
        api::roles::ROLES_TAG,
        error::AppError,
        extractors::{auth::ProtectedAuthSession, path::Path, query::Query},
        state::AppState,
    };

    #[derive(ToSchema, Serialize)]
    pub struct RoleList {
        pub roles: Vec<Role>,
        pub total: u64,
    }

    #[utoipa::path(
        get,
        path = "/api/roles",
        operation_id = "rolesGetAll",
        params(
            SearchParams,
        ),
        responses(
            (status = OK, body = RoleList),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
        ),
        tag = ROLES_TAG,
    )]
    pub async fn get_all(
        State(state): State<AppState>,
        session: ProtectedAuthSession,
        Query(params): Query<SearchParams>,
    ) -> Result<impl IntoResponse, AppError> {
        session.require(Permission::RolesRead)?;

        let roles = state.auth.roles.paginate(&params).await?;

        let total = state.auth.roles.count().await?;

        Ok(Json(RoleList {
            roles: roles
                .into_iter()
                .filter(|role| role.name != OWNER_ROLE)
                .map(Role::from)
                .collect::<Vec<_>>(),
            total,
        }))
    }

    #[utoipa::path(
        get,
        path = "/api/roles/{role_id}",
        operation_id = "rolesGetById",
        params(
            ("role_id" = String, description = "The role ID")
        ),
        responses(
            (status = OK, body = Role),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = NOT_FOUND, body = ApiResponseError),
        ),
        tag = ROLES_TAG,
    )]
    pub async fn get_by_id(
        State(state): State<AppState>,
        session: ProtectedAuthSession,
        Path(role_id): Path<String>,
    ) -> Result<impl IntoResponse, AppError> {
        session.require(Permission::RolesRead)?;

        let role = state
            .auth
            .roles
            .get_by_id(&role_id)
            .await?
            .ok_or(AppError::not_found("Role", role_id))?;

        Ok(Json(Role::from(role)))
    }

    #[derive(Debug, Serialize, ToSchema)]
    #[serde(rename_all = "camelCase")]
    pub struct PermissionGroup {
        pub permission: Permission,
        pub group: String,
        pub label: String,
    }

    #[utoipa::path(
        get,
        path = "/api/roles/permissions",
        operation_id = "rolesGetPermissions",
        responses(
            (status = OK, body = Vec<PermissionGroup>),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
        ),
        tag = ROLES_TAG,
    )]
    pub async fn permissions(session: ProtectedAuthSession) -> Result<impl IntoResponse, AppError> {
        session.require(Permission::RolesRead)?;

        let permissions: Vec<_> = Permission::iter()
            .map(|permission| PermissionGroup {
                permission,
                group: permission.group().to_string(),
                label: permission.label().to_string(),
            })
            .collect();

        Ok(Json(permissions))
    }
}

pub mod post {
    use axum::{Json, extract::State, response::IntoResponse};
    use neptuna_api::{error::ApiResponseError, role::Role};
    use neptuna_shared::permission::Permission;
    use serde::Deserialize;
    use utoipa::ToSchema;
    use validator::Validate;

    use crate::{
        api::roles::ROLES_TAG,
        error::AppError,
        extractors::{auth::ProtectedAuthSession, input::Input},
        state::AppState,
    };

    #[derive(Deserialize, Validate, ToSchema)]
    pub struct RoleCreateRequest {
        #[validate(length(
            min = 1,
            max = 20,
            message = "Role name must be between 1 and 20 characters long"
        ))]
        #[schema(min_length = 1, max_length = 20)]
        pub name: String,

        #[validate(length(max = 120, message = "Role description cannot exceed 120 characters"))]
        #[schema(max_length = 120)]
        pub description: Option<String>,

        #[validate(length(min = 1, message = "Pick at least one permission"))]
        pub permissions: Vec<Permission>,
    }

    #[utoipa::path(
        post,
        path = "/api/roles",
        operation_id = "rolesCreate",
        request_body = RoleCreateRequest,
        responses(
            (status = OK, body = Role),
            (status = BAD_REQUEST, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNSUPPORTED_MEDIA_TYPE, body = ApiResponseError),
            (status = UNPROCESSABLE_ENTITY, body = ApiResponseError),
        ),
        tag = ROLES_TAG,
    )]
    pub async fn create(
        State(state): State<AppState>,
        session: ProtectedAuthSession,
        Input(input): Input<RoleCreateRequest>,
    ) -> Result<impl IntoResponse, AppError> {
        session.require(Permission::RolesCreate)?;

        let role = state
            .auth
            .roles
            .create(input.name, input.description, input.permissions)
            .await?;

        Ok(Json(Role::from(role)))
    }
}

pub mod patch {
    use axum::{Json, extract::State, response::IntoResponse};
    use neptuna_api::{error::ApiResponseError, role::Role};
    use neptuna_shared::permission::Permission;
    use serde::Deserialize;
    use utoipa::ToSchema;
    use validator::Validate;

    use crate::{
        api::roles::ROLES_TAG,
        error::AppError,
        extractors::{auth::ProtectedAuthSession, input::Input, path::Path},
        state::AppState,
    };

    #[derive(Deserialize, Validate, ToSchema)]
    pub struct RoleUpdateRequest {
        #[validate(length(max = 20, message = "Role name must be at least 20 characters long"))]
        #[schema(max_length = 20)]
        pub name: Option<String>,

        #[validate(length(max = 120, message = "Role description cannot exceed 120 characters"))]
        #[schema(max_length = 120)]
        pub description: Option<String>,

        #[validate(length(min = 1, message = "Pick at least one permission"))]
        pub permissions: Option<Vec<Permission>>,
    }

    #[utoipa::path(
        patch,
        path = "/api/roles/{role_id}",
        operation_id = "rolesUpdate",
        request_body = RoleUpdateRequest,
        params(
            ("role_id" = String, description = "The role ID"),
        ),
        responses(
            (status = OK, body = Role),
            (status = BAD_REQUEST, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNSUPPORTED_MEDIA_TYPE, body = ApiResponseError),
            (status = UNPROCESSABLE_ENTITY, body = ApiResponseError),
        ),
        tag = ROLES_TAG,
    )]
    pub async fn update(
        State(state): State<AppState>,
        session: ProtectedAuthSession,
        Path(role_id): Path<String>,
        Input(input): Input<RoleUpdateRequest>,
    ) -> Result<impl IntoResponse, AppError> {
        session.require(Permission::RolesUpdate)?;

        let role = state
            .auth
            .roles
            .get_by_id(&role_id)
            .await?
            .ok_or(AppError::not_found("Role", role_id))?;

        if role.system {
            return Err(AppError::Conflict(
                "You cannot update a system role".to_string(),
            ));
        }

        let role = state
            .auth
            .roles
            .update(&role.id, input.name, input.description, input.permissions)
            .await?;

        Ok(Json(Role::from(role)))
    }
}

pub mod delete {
    use axum::{extract::State, http::StatusCode, response::IntoResponse};
    use neptuna_api::error::ApiResponseError;
    use neptuna_shared::permission::Permission;

    use crate::{
        api::roles::ROLES_TAG,
        error::AppError,
        extractors::{auth::ProtectedAuthSession, path::Path},
        state::AppState,
    };

    #[utoipa::path(
        delete,
        path = "/api/roles/{role_id}",
        operation_id = "rolesDelete",
        params(
            ("role_id" = String, description = "The role ID"),
        ),
        responses(
            (status = NO_CONTENT),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = NOT_FOUND, body = ApiResponseError),
            (status = INTERNAL_SERVER_ERROR, body = ApiResponseError),
        ),
        tag = ROLES_TAG,
    )]
    pub async fn delete(
        State(state): State<AppState>,
        session: ProtectedAuthSession,
        Path(role_id): Path<String>,
    ) -> Result<impl IntoResponse, AppError> {
        session.require(Permission::RolesDelete)?;

        let role = state
            .auth
            .roles
            .get_by_id(&role_id)
            .await?
            .ok_or(AppError::not_found("Role", role_id))?;

        if role.system {
            return Err(AppError::Conflict(
                "You cannot delete a system role".to_string(),
            ));
        }

        let assigned = state.auth.users.count_by_role_id(&role.id).await?;

        if assigned > 0 {
            return Err(AppError::Conflict(format!(
                "{assigned} user(s) still use this role"
            )));
        }

        state.auth.roles.delete(&role.id).await?;

        Ok(StatusCode::NO_CONTENT)
    }
}
