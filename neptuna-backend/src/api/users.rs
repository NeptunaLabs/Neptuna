use axum::routing::get as get_route;
use utoipa_axum::router::OpenApiRouter;

use crate::state::AppState;

pub const USERS_TAG: &str = "users";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .route("/users", get_route(get::get_all).post(post::create))
        .route(
            "/users/{id}",
            get_route(get::get_by_id)
                .patch(patch::update)
                .delete(delete::delete),
        )
}

pub mod get {
    use axum::{Json, extract::State, response::IntoResponse};
    use neptuna_api::{
        error::ApiResponseError,
        searchparams::SearchParams,
        user::{User, UserList},
    };
    use neptuna_shared::permission::Permission;

    use crate::{
        api::users::USERS_TAG,
        error::AppError,
        extractors::{auth::ProtectedAuth, path::Path, query::Query},
        state::AppState,
    };

    #[utoipa::path(
        get,
        path = "/api/users",
        operation_id = "usersGetAll",
        params(
            SearchParams,
        ),
        responses(
            (status = OK, body = UserList),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
        ),
        tag = USERS_TAG,
    )]
    pub async fn get_all(
        State(state): State<AppState>,
        auth: ProtectedAuth,
        Query(params): Query<SearchParams>,
    ) -> Result<impl IntoResponse, AppError> {
        auth.require(Permission::UsersRead)?;
        let _ = auth.require_session()?;

        let users = state.auth.users.paginate(&params).await?;

        let total = state.auth.users.count().await?;

        Ok(Json(UserList {
            users: users.into_iter().map(User::from).collect::<Vec<_>>(),
            total,
        }))
    }

    #[utoipa::path(
        get,
        path = "/api/users/{user_id}",
        operation_id = "usersGetById",
        params(
            ("user_id" = String, description = "The user ID"),
        ),
        responses(
            (status = OK, body = User),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = NOT_FOUND, body = ApiResponseError),
        ),
        tag = USERS_TAG,
    )]
    pub async fn get_by_id(
        State(state): State<AppState>,
        auth: ProtectedAuth,
        Path(user_id): Path<String>,
    ) -> Result<impl IntoResponse, AppError> {
        auth.require(Permission::UsersRead)?;
        let _ = auth.require_session()?;

        let user = state
            .auth
            .users
            .get_by_id(&user_id)
            .await?
            .ok_or(AppError::not_found("User", user_id))?;

        Ok(Json(User::from(user)))
    }
}

pub mod post {
    use axum::{Json, extract::State, response::IntoResponse};
    use neptuna_api::{error::ApiResponseError, user::User};
    use neptuna_shared::permission::Permission;
    use neptuna_utils::random::generate_random_secure_bytes;
    use serde::Deserialize;
    use utoipa::ToSchema;
    use validator::Validate;

    use crate::{
        api::users::USERS_TAG,
        error::AppError,
        extractors::{auth::ProtectedAuth, input::Input},
        state::AppState,
        utils::permissions::ensure_permissions_allowed,
    };

    #[derive(ToSchema, Deserialize, Validate)]
    #[serde(rename_all = "camelCase")]
    pub struct UserCreateRequest {
        #[validate(length(min = 1, max = 20, message = "Username is required"))]
        #[schema(min_length = 1, max_length = 20)]
        pub username: String,

        #[validate(email(message = "Invalid email address"))]
        #[schema(format = "email")]
        pub email: String,

        pub role_id: Option<String>,

        #[validate(length(
            min = 8,
            max = 128,
            message = "Password must be at least 8 characters long"
        ))]
        #[schema(min_length = 8, max_length = 128)]
        pub password: String,
    }

    #[utoipa::path(
        post,
        path = "/api/users",
        operation_id = "usersCreate",
        request_body = UserCreateRequest,
        responses(
            (status = OK, body = User),
            (status = BAD_REQUEST, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNSUPPORTED_MEDIA_TYPE, body = ApiResponseError),
            (status = UNPROCESSABLE_ENTITY, body = ApiResponseError),
        ),
        tag = USERS_TAG,
    )]

    pub async fn create(
        State(state): State<AppState>,
        auth: ProtectedAuth,
        Input(input): Input<UserCreateRequest>,
    ) -> Result<impl IntoResponse, AppError> {
        auth.require(Permission::UsersCreate)?;

        let role_id = match input.role_id {
            Some(id) => {
                let role = state
                    .roles
                    .get_by_id(&id)
                    .await?
                    .ok_or_else(|| AppError::not_found("Role", &id))?;

                ensure_permissions_allowed(role.permissions.iter().cloned(), auth.permissions())?;

                Some(role.id)
            }
            None => None,
        };

        let password_salt = generate_random_secure_bytes(32);

        let password_hash = state
            .auth
            .passwords
            .hash_password(input.password.as_bytes(), &password_salt)
            .await?;

        let user = state
            .auth
            .users
            .create(
                input.email,
                input.username,
                role_id,
                password_hash,
                password_salt,
            )
            .await?;

        Ok(Json(User::from(user)))
    }
}

pub mod patch {
    use axum::{Json, extract::State, response::IntoResponse};
    use neptuna_api::{error::ApiResponseError, user::User};
    use neptuna_shared::permission::Permission;
    use neptuna_utils::random::generate_random_secure_bytes;
    use serde::Deserialize;
    use utoipa::ToSchema;
    use validator::Validate;

    use crate::{
        api::users::USERS_TAG,
        error::AppError,
        extractors::{auth::ProtectedAuth, input::Input, path::Path},
        state::AppState,
        utils::permissions::ensure_permissions_allowed,
    };

    #[derive(Deserialize, Validate, ToSchema)]
    #[serde(rename_all = "camelCase")]
    pub struct UserUpdateRequest {
        #[validate(length(max = 20, message = "Username must be 20 characters or fewer."))]
        #[schema(max_length = 20)]
        pub username: Option<String>,

        #[validate(email(message = "Invalid email address"))]
        #[schema(format = "email")]
        pub email: Option<String>,

        pub role_id: Option<String>,

        #[validate(length(
            min = 8,
            max = 128,
            message = "Password must be at least 8 characters long"
        ))]
        #[schema(min_length = 8, max_length = 128)]
        pub password: Option<String>,
    }

    #[utoipa::path(
        patch,
        path = "/api/users/{user_id}",
        operation_id = "usersUpdate",
        request_body = UserUpdateRequest,
        params(
            ("user_id" = String, description = "The user ID")
        ),
        responses(
            (status = OK, body = User),
            (status = BAD_REQUEST, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNSUPPORTED_MEDIA_TYPE, body = ApiResponseError),
            (status = UNPROCESSABLE_ENTITY, body = ApiResponseError),
        ),
        tag = USERS_TAG,
    )]
    pub async fn update(
        State(state): State<AppState>,
        auth: ProtectedAuth,
        Path(user_id): Path<String>,
        Input(input): Input<UserUpdateRequest>,
    ) -> Result<impl IntoResponse, AppError> {
        auth.require(Permission::UsersUpdate)?;
        auth.require_session()?;

        let user = state
            .auth
            .users
            .get_by_id(&user_id)
            .await?
            .ok_or_else(|| AppError::not_found("User", &user_id))?;

        if user.owner && auth.user.id != user.id {
            return Err(AppError::Conflict(
                "Only the owner can update the owner account".to_string(),
            ));
        }

        if user.owner && input.role_id.is_some() {
            return Err(AppError::Conflict(
                "The owner account cannot have its role changed".to_string(),
            ));
        }

        let role_id = match input.role_id {
            Some(id) => {
                let role = state
                    .roles
                    .get_by_id(&id)
                    .await?
                    .ok_or_else(|| AppError::not_found("Role", &id))?;

                ensure_permissions_allowed(role.permissions.iter().cloned(), auth.permissions())?;

                Some(role.id)
            }
            None => None,
        };

        let password_changed = input.password.is_some();

        let password_hash_salt = match input.password {
            Some(password) => {
                let password_salt = generate_random_secure_bytes(32);

                let password_hash = state
                    .auth
                    .passwords
                    .hash_password(password.as_bytes(), &password_salt)
                    .await?;

                Some((password_hash, password_salt))
            }
            None => None,
        };

        let username = input.username.map(|value| value.trim().to_owned());
        let email = input.email.map(|value| value.trim().to_owned());

        let user = state
            .auth
            .users
            .update(&user.id, username, email, role_id, password_hash_salt)
            .await?;

        if password_changed {
            state.auth.sessions.invalidate_all(&user.id).await?;
        }

        Ok(Json(User::from(user)))
    }
}

pub mod delete {
    use axum::{extract::State, http::StatusCode, response::IntoResponse};
    use neptuna_api::error::ApiResponseError;
    use neptuna_shared::permission::Permission;

    use crate::{
        api::users::USERS_TAG,
        error::AppError,
        extractors::{auth::ProtectedAuth, path::Path},
        state::AppState,
    };

    #[utoipa::path(
        delete,
        path = "/api/users/{user_id}",
        operation_id = "usersDelete",
        params(
            ("user_id" = String, description = "The user ID"),
        ),
        responses(
            (status = NO_CONTENT),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = NOT_FOUND, body = ApiResponseError),
        ),
        tag = USERS_TAG,
    )]
    pub async fn delete(
        State(state): State<AppState>,
        auth: ProtectedAuth,
        Path(user_id): Path<String>,
    ) -> Result<impl IntoResponse, AppError> {
        auth.require(Permission::UsersDelete)?;
        auth.require_session()?;

        let user = state
            .auth
            .users
            .get_by_id(&user_id)
            .await?
            .ok_or_else(|| AppError::not_found("User", &user_id))?;

        if auth.user.id == user.id {
            return Err(AppError::Conflict(
                "You cannot delete your own account".to_string(),
            ));
        }

        if user.owner {
            return Err(AppError::Conflict(
                "You cannot delete the owner account".to_string(),
            ));
        }

        state.auth.sessions.invalidate_all(&user.id).await?;

        state.auth.users.delete(&user.id).await?;

        Ok(StatusCode::NO_CONTENT)
    }
}
