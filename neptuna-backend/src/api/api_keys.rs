use axum::routing::{get as get_route, post as post_route};
use utoipa_axum::router::OpenApiRouter;

use crate::state::AppState;

pub const APIKEYS_TAG: &str = "apikeys";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .route("/api-keys", get_route(get::get_all).post(post::create))
        .route(
            "/api-keys/{api_key_id}",
            get_route(get::get_by_id)
                .patch(patch::update)
                .delete(delete::invalidate),
        )
        .route("/api-keys/{api_key_id}/reset", post_route(post::reset))
}

pub mod get {
    use axum::{Json, extract::State, response::IntoResponse};
    use neptuna_api::{
        api_key::{ApiKey, ApiKeyList},
        error::ApiResponseError,
        searchparams::SearchParams,
    };
    use neptuna_shared::permission::Permission;

    use crate::{
        api::api_keys::APIKEYS_TAG,
        error::AppError,
        extractors::{auth::ProtectedAuth, path::Path, query::Query},
        state::AppState,
    };

    #[utoipa::path(
        get,
        path = "/api/api-keys",
        operation_id = "apiKeysGetAll",
        params(
            SearchParams,
        ),
        responses(
            (status = OK, body = ApiKeyList),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
        ),
        tag = APIKEYS_TAG,
    )]
    pub async fn get_all(
        State(state): State<AppState>,
        auth: ProtectedAuth,
        Query(params): Query<SearchParams>,
    ) -> Result<impl IntoResponse, AppError> {
        auth.require(Permission::ApiKeysRead)?;

        let api_keys = state.api_keys.paginate(&params).await?;

        let total = state.api_keys.count().await?;

        Ok(Json(ApiKeyList {
            api_keys: api_keys.into_iter().map(ApiKey::from).collect::<Vec<_>>(),
            total,
        }))
    }

    #[utoipa::path(
        get,
        path = "/api/api-keys/{api_key_id}",
        operation_id = "apiKeysGetById",
        params(
            ("api_key_id" = String, description = "The API key ID"),
        ),
        responses(
            (status = OK, body = ApiKey),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = NOT_FOUND, body = ApiResponseError),
        ),
        tag = APIKEYS_TAG,
    )]
    pub async fn get_by_id(
        State(state): State<AppState>,
        auth: ProtectedAuth,
        Path(api_key_id): Path<String>,
    ) -> Result<impl IntoResponse, AppError> {
        auth.require(Permission::ApiKeysRead)?;

        let api_key = state
            .api_keys
            .get_by_id(&api_key_id)
            .await?
            .ok_or(AppError::not_found("API key", api_key_id))?;

        Ok(Json(ApiKey::from(api_key)))
    }
}

pub mod post {
    use std::collections::HashSet;

    use axum::{Json, extract::State, response::IntoResponse};
    use jiff::Timestamp;
    use neptuna_api::{api_key::ApiKeyWithToken, error::ApiResponseError};
    use neptuna_shared::permission::Permission;
    use neptuna_utils::expiration::validate_expiration;
    use serde::Deserialize;
    use utoipa::ToSchema;
    use validator::Validate;

    use crate::{
        api::api_keys::APIKEYS_TAG,
        error::AppError,
        extractors::{
            auth::{AuthCredentials, ProtectedAuth},
            input::Input,
            path::Path,
        },
        state::AppState,
        utils::permissions::ensure_permissions_allowed,
    };

    #[derive(Deserialize, Validate, ToSchema)]
    #[serde(rename_all = "camelCase")]
    pub struct ApiKeyCreateRequest {
        #[validate(length(
            min = 1,
            max = 20,
            message = "API Key name must be between 1 and 20 characters long"
        ))]
        #[schema(min_length = 1, max_length = 20)]
        pub name: String,

        #[validate(length(
            max = 120,
            message = "API Key description cannot exceed 120 characters"
        ))]
        #[schema(max_length = 120)]
        pub description: Option<String>,

        #[validate(length(min = 1, message = "Pick at least one permission"))]
        pub permissions: Vec<Permission>,

        #[validate(custom(
            function = "validate_expiration",
            message = "Expiration must be one of: 30, 60, or 90"
        ))]
        pub expires_in: Option<i64>,
    }

    #[utoipa::path(
        post,
        path = "/api/api-keys",
        operation_id = "apiKeysCreate",
        request_body = ApiKeyCreateRequest,
        responses(
            (status = OK, body = ApiKeyWithToken),
            (status = BAD_REQUEST, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNSUPPORTED_MEDIA_TYPE, body = ApiResponseError),
            (status = UNPROCESSABLE_ENTITY, body = ApiResponseError),
        ),
        tag = APIKEYS_TAG,
    )]
    pub async fn create(
        State(state): State<AppState>,
        auth: ProtectedAuth,
        Input(input): Input<ApiKeyCreateRequest>,
    ) -> Result<impl IntoResponse, AppError> {
        auth.require(Permission::ApiKeysCreate)?;

        ensure_permissions_allowed(input.permissions.iter().cloned(), auth.permissions())?;

        let mut seen = HashSet::new();

        let permissions: Vec<_> = input
            .permissions
            .into_iter()
            .filter(|permission| seen.insert(*permission))
            .collect();

        // todo: maybe allow any timestamp?
        let expires_at = input.expires_in.and_then(|days| {
            Timestamp::now()
                .checked_add(jiff::SignedDuration::from_hours(days * 24))
                .ok()
        });

        let api_key = state
            .api_keys
            .create(
                auth.user.id,
                input.name,
                input.description,
                permissions,
                expires_at,
            )
            .await?;

        Ok(Json(ApiKeyWithToken::from(api_key)))
    }

    #[utoipa::path(
        post,
        path = "/api/api-keys/{api_key_id}/reset",
        operation_id = "apiKeysReset",
        params(
            ("api_key_id" = String, description = "The API Key ID")
        ),
        responses(
            (status = OK, body = ApiKeyWithToken),
            (status = BAD_REQUEST, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
        ),
        tag = APIKEYS_TAG,
    )]
    pub async fn reset(
        State(state): State<AppState>,
        auth: ProtectedAuth,
        Path(api_key_id): Path<String>,
    ) -> Result<impl IntoResponse, AppError> {
        auth.require(Permission::ApiKeysUpdate)?;

        if let AuthCredentials::ApiKey { id, .. } = &auth.credentials
            && id == &api_key_id
        {
            return Err(AppError::Conflict(
                "An API key cannot reset its own token".to_string(),
            ));
        }

        let api_key = state
            .api_keys
            .get_by_id(&api_key_id)
            .await?
            .ok_or_else(|| AppError::not_found("API key", &api_key_id))?;

        let api_key = state.api_keys.reset_token(&api_key.id).await?;

        Ok(Json(ApiKeyWithToken::from(api_key)))
    }
}

pub mod patch {
    use std::collections::HashSet;

    use axum::{Json, extract::State, response::IntoResponse};
    use jiff::Timestamp;
    use neptuna_api::{api_key::ApiKey, error::ApiResponseError};
    use neptuna_shared::permission::Permission;
    use neptuna_utils::expiration::validate_expiration;
    use serde::Deserialize;
    use utoipa::ToSchema;
    use validator::Validate;

    use crate::{
        api::api_keys::APIKEYS_TAG,
        error::AppError,
        extractors::{auth::ProtectedAuth, input::Input, path::Path},
        state::AppState,
        utils::permissions::ensure_permissions_allowed,
    };

    #[derive(Deserialize, Validate, ToSchema)]
    #[serde(rename_all = "camelCase")]
    pub struct ApiKeyUpdateRequest {
        #[validate(length(max = 20, message = "API Key name cannot exceed 20 characters long"))]
        #[schema(max_length = 20)]
        pub name: Option<String>,

        #[validate(length(
            max = 120,
            message = "API Key description cannot exceed 120 characters"
        ))]
        #[schema(max_length = 120)]
        pub description: Option<String>,

        #[validate(length(min = 1, message = "Pick at least one permission"))]
        pub permissions: Option<Vec<Permission>>,

        #[validate(custom(
            function = "validate_expiration",
            message = "Expiration must be one of: 30, 60, or 90"
        ))]
        pub expires_in: Option<i64>,
    }

    #[utoipa::path(
        patch,
        path = "/api/api-keys/{api_key_id}",
        operation_id = "apiKeysUpdate",
        request_body = ApiKeyUpdateRequest,
        params(
            ("api_key_id" = String, description = "The API Key ID")
        ),
        responses(
            (status = OK, body = ApiKey),
            (status = BAD_REQUEST, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNSUPPORTED_MEDIA_TYPE, body = ApiResponseError),
            (status = UNPROCESSABLE_ENTITY, body = ApiResponseError),
        ),
        tag = APIKEYS_TAG,
    )]
    pub async fn update(
        State(state): State<AppState>,
        auth: ProtectedAuth,
        Path(api_key_id): Path<String>,
        Input(input): Input<ApiKeyUpdateRequest>,
    ) -> Result<impl IntoResponse, AppError> {
        auth.require(Permission::ApiKeysUpdate)?;

        if let Some(requested_permissions) = &input.permissions {
            ensure_permissions_allowed(requested_permissions.iter().cloned(), auth.permissions())?;
        }

        let name = input.name.map(|name| name.trim().to_owned());

        if name.as_ref().is_some_and(String::is_empty) {
            return Err(AppError::Conflict(
                "API key name cannot be empty".to_string(),
            ));
        }

        let permissions = input.permissions.map(|permissions| {
            let mut seen = HashSet::new();

            permissions
                .into_iter()
                .filter(|permission| seen.insert(*permission))
                .collect::<Vec<_>>()
        });

        let expires_at = input.expires_in.and_then(|days| {
            Timestamp::now()
                .checked_add(jiff::SignedDuration::from_hours(days * 24))
                .ok()
        });

        let api_key = state
            .api_keys
            .update(
                &api_key_id,
                name,
                input.description,
                permissions,
                expires_at,
            )
            .await?;

        Ok(Json(ApiKey::from(api_key)))
    }
}

pub mod delete {
    use axum::{extract::State, http::StatusCode, response::IntoResponse};
    use neptuna_api::error::ApiResponseError;
    use neptuna_shared::permission::Permission;

    use crate::{
        api::api_keys::APIKEYS_TAG,
        error::AppError,
        extractors::{
            auth::{AuthCredentials, ProtectedAuth},
            path::Path,
        },
        state::AppState,
    };

    #[utoipa::path(
        delete,
        path = "/api/api-keys/{api_key_id}",
        operation_id = "apiKeyInvalidate",
        params(
            ("api_key_id" = String, description = "The API Key ID"),
        ),
        responses(
            (status = NO_CONTENT),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = NOT_FOUND, body = ApiResponseError),
        ),
        tag = APIKEYS_TAG,
    )]
    pub async fn invalidate(
        State(state): State<AppState>,
        auth: ProtectedAuth,
        Path(api_key_id): Path<String>,
    ) -> Result<impl IntoResponse, AppError> {
        auth.require(Permission::ApiKeysDelete)?;

        if let AuthCredentials::ApiKey { id, .. } = &auth.credentials
            && id == &api_key_id
        {
            return Err(AppError::Conflict(
                "An API key cannot invalidate itself".to_string(),
            ));
        }

        let api_key = state
            .api_keys
            .get_by_id(&api_key_id)
            .await?
            .ok_or_else(|| AppError::not_found("API key", &api_key_id))?;

        state.api_keys.invalidate(&api_key.id).await?;

        Ok(StatusCode::NO_CONTENT)
    }
}
