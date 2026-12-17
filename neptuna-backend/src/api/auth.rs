use axum::routing::{get as get_route, post as post_route};
use utoipa_axum::router::OpenApiRouter;

use crate::state::AppState;

pub const AUTH_TAG: &str = "auth";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .route("/auth/registration", get_route(get::registration))
        .route("/auth/sign-up", post_route(post::sign_up))
        .route("/auth/sign-in", post_route(post::sign_in))
        .route("/auth/me", get_route(get::me))
        .route("/auth/sign-out", post_route(post::sign_out))
}

pub mod get {
    use axum::{Json, extract::State, response::IntoResponse};
    use neptuna_api::{error::ApiResponseError, user::User};
    use serde::Serialize;
    use utoipa::ToSchema;

    use crate::{
        api::auth::AUTH_TAG, error::AppError, extractors::auth::ProtectedAuthSession,
        state::AppState,
    };

    #[derive(Debug, Serialize, ToSchema)]
    #[serde(rename_all = "camelCase")]
    struct RegistrationStatus {
        pub open: bool,
    }

    #[utoipa::path(
        get,
        path = "/api/auth/registration",
        operation_id = "authRegistrationStatus",
        responses(
            (status = OK, body = RegistrationStatus),
        ),
        tag = AUTH_TAG
    )]
    pub async fn registration(
        State(state): State<AppState>,
    ) -> Result<impl IntoResponse, AppError> {
        Ok(Json(RegistrationStatus {
            open: state.settings.registration_open().await?,
        }))
    }

    #[utoipa::path(
        get,
        path = "/api/auth/me",
        operation_id = "authMe",
        responses(
            (status = OK, body = User),
            (status = UNAUTHORIZED, body = ApiResponseError),
        ),
        tag = AUTH_TAG
    )]
    pub async fn me(session: ProtectedAuthSession) -> Result<impl IntoResponse, AppError> {
        Ok(Json(session.user))
    }
}

pub mod post {
    use axum::{Extension, Json, extract::State, http::StatusCode, response::IntoResponse};
    use axum_extra::extract::CookieJar;
    use neptuna_api::{error::ApiResponseError, user::User};
    use neptuna_core::{
        auth::{
            cookies::{set_auth_session_token_cookie, set_blank_auth_session_token_cookie},
            error::AuthError,
        },
        roles::roles::{MEMBER_ROLE, OWNER_ROLE},
    };
    use neptuna_utils::random::generate_random_secure_bytes;
    use serde::Deserialize;
    use utoipa::ToSchema;
    use validator::Validate;

    use crate::{
        api::auth::AUTH_TAG,
        config::config::AppEnv,
        error::AppError,
        extractors::{
            auth::{AuthSession, ProtectedAuthSession},
            input::Input,
        },
        state::AppState,
    };

    #[derive(Deserialize, ToSchema, Validate)]
    pub struct SignUpRequest {
        #[validate(length(min = 1, max = 20, message = "Username is required"))]
        #[schema(min_length = 1, max_length = 20)]
        pub username: String,

        #[validate(email(message = "Invalid email address"))]
        #[schema(format = "email")]
        pub email: String,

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
        path = "/api/auth/sign-up", 
        operation_id = "authSignUp",
        request_body = SignUpRequest,
        responses(
            (status = OK, body = User),
            (status = BAD_REQUEST, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNSUPPORTED_MEDIA_TYPE, body = ApiResponseError),
            (status = UNPROCESSABLE_ENTITY, body = ApiResponseError),
        ),
        tag = AUTH_TAG
    )]
    pub async fn sign_up(
        jar: CookieJar,
        State(state): State<AppState>,
        Extension(session): Extension<AuthSession>,
        Input(input): Input<SignUpRequest>,
    ) -> Result<impl IntoResponse, AppError> {
        if session.user.is_some() || session.session.is_some() {
            return Err(AppError::BadRequest("User already logged in.".into()));
        }

        let password_salt = generate_random_secure_bytes(32);
        let password_hash = state
            .auth
            .passwords
            .hash_password(input.password.as_bytes(), &password_salt)
            .await?;

        let role_name = if state.auth.users.count().await? == 0 {
            OWNER_ROLE
        } else {
            MEMBER_ROLE
        };

        let role = state
            .roles
            .get_by_name(role_name)
            .await?
            .ok_or(AppError::Internal(format!(
                "System role {role_name} was not found"
            )))?;

        let user = state
            .auth
            .users
            .create(
                input.email,
                input.username,
                role.id,
                password_hash,
                password_salt,
            )
            .await?;

        let session = state.auth.sessions.create(&user.id).await?;

        let jar = set_auth_session_token_cookie(
            jar,
            &session.id,
            &session.secret,
            session.expires_at,
            state.config.app_env == AppEnv::Production,
        )?;

        Ok((jar, Json(User::from(user))))
    }

    #[derive(Deserialize, ToSchema, Validate)]
    pub struct SignInRequest {
        #[validate(email(message = "Invalid email address"))]
        #[schema(format = "email")]
        pub email: String,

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
        path = "/api/auth/sign-in",
        operation_id = "authSignIn",
        request_body = SignInRequest,
        responses(
            (status = OK, body = User),
            (status = BAD_REQUEST, body = ApiResponseError),
            (status = UNAUTHORIZED, body = ApiResponseError),
            (status = FORBIDDEN, body = ApiResponseError),
            (status = UNSUPPORTED_MEDIA_TYPE, body = ApiResponseError),
            (status = UNPROCESSABLE_ENTITY, body = ApiResponseError),
        ),
        tag = AUTH_TAG
    )]
    pub async fn sign_in(
        jar: CookieJar,
        State(state): State<AppState>,
        Extension(session): Extension<AuthSession>,
        Input(input): Input<SignInRequest>,
    ) -> Result<impl IntoResponse, AppError> {
        if session.user.is_some() || session.session.is_some() {
            return Err(AppError::BadRequest("User already logged in.".into()));
        }

        let Some(user) = state.auth.users.get_by_email(&input.email).await? else {
            let _ = state
                .auth
                .passwords
                .validate_password(
                    input.password.as_bytes(),
                    &state.auth.dummy_password_salt,
                    &state.auth.dummy_password_hash,
                )
                .await?;

            return Err(AppError::Auth(AuthError::InvalidCredentials));
        };

        if !state
            .auth
            .passwords
            .validate_password(
                input.password.as_bytes(),
                &user.password_salt,
                &user.password_hash,
            )
            .await?
        {
            return Err(AppError::Auth(AuthError::InvalidCredentials));
        }

        let session = state.auth.sessions.create(&user.id).await?;

        let jar = set_auth_session_token_cookie(
            jar,
            &session.id,
            &session.secret,
            session.expires_at,
            state.config.app_env == AppEnv::Production,
        )?;

        Ok((jar, Json(User::from(user))))
    }

    #[utoipa::path(
        post,
        path = "/api/auth/sign-out",
        operation_id = "authSignOut",
        responses(
            (status = NO_CONTENT),
            (status = UNAUTHORIZED, body = ApiResponseError),
        ),
        tag = AUTH_TAG
    )]
    pub async fn sign_out(
        jar: CookieJar,
        State(state): State<AppState>,
        session: ProtectedAuthSession,
    ) -> Result<impl IntoResponse, AppError> {
        state.auth.sessions.invalidate(&session.session.id).await?;

        let jar =
            set_blank_auth_session_token_cookie(jar, state.config.app_env == AppEnv::Production);

        Ok((jar, StatusCode::NO_CONTENT))
    }
}
