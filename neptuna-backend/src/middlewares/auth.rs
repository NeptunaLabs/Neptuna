use axum::{
    extract::{Request, State},
    http::header::{AUTHORIZATION, USER_AGENT},
    middleware::Next,
    response::{IntoResponse, Response},
};
use axum_extra::extract::CookieJar;
use neptuna_core::{
    api_keys::error::ApiKeysError,
    auth::{
        cookies::{AUTH_TOKEN_COOKIE_NAME, set_blank_auth_session_token_cookie},
        error::AuthError,
    },
};
use neptuna_utils::parse::{parse_api_key, parse_auth_token};

use crate::{
    config::config::AppEnv, error::AppError, extractors::auth::AuthContext, state::AppState,
};

pub async fn auth_middleware(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let headers = request.headers();

    let ip = headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.rsplit(',').next())
        .or_else(|| {
            headers
                .get("x-real-ip")
                .and_then(|value| value.to_str().ok())
        })
        .map(|ip| ip.trim().to_string())
        .filter(|ip| !ip.is_empty());

    let user_agent = headers
        .get(USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);

    if let Some(authorization) = request.headers().get(AUTHORIZATION).cloned() {
        let (key_id, secret) = parse_api_key(&authorization).ok_or(ApiKeysError::Invalid)?;

        let api_key = state
            .api_keys
            .validate(&key_id, &secret)
            .await?
            .ok_or(ApiKeysError::Invalid)?;

        let Some(user) = state.auth.users.get_by_id(&api_key.user_id).await? else {
            tracing::warn!(
                api_key.id = %api_key.id,
                user.id = %api_key.user_id,
                "API key references a user that no longer exists"
            );

            state.api_keys.invalidate(&api_key.id).await?;

            return Err(ApiKeysError::Invalid)?;
        };

        request.extensions_mut().insert(AuthContext::api_key(
            user.into(),
            api_key.id,
            api_key.permissions.0,
            ip,
            user_agent,
        ));

        return Ok(next.run(request).await);
    }

    let jar = CookieJar::from_headers(headers);

    let Some(token) = jar
        .get(AUTH_TOKEN_COOKIE_NAME)
        .map(|cookie| cookie.value().to_string())
    else {
        request
            .extensions_mut()
            .insert(AuthContext::anonymous(ip, user_agent));

        return Ok(next.run(request).await);
    };

    let authenticated = 'authenticated: {
        let Some((session_id, secret)) = parse_auth_token(&token) else {
            break 'authenticated None;
        };

        let session = match state.auth.sessions.validate(session_id, &secret).await {
            Ok(Some(session)) => session,

            Ok(None) | Err(AuthError::InvalidSession) | Err(AuthError::SessionExpired) => {
                break 'authenticated None;
            }

            Err(err) => return Err(err.into()),
        };

        let Some(user) = state.auth.users.get_by_id(&session.user_id).await? else {
            tracing::warn!(
                session.id = %session.id,
                user.id = %session.user_id,
                "Session references a user that no longer exists, invalidating it"
            );

            state.auth.sessions.invalidate(&session.id).await?;

            break 'authenticated None;
        };

        Some((user, session))
    };

    let Some((user, session)) = authenticated else {
        request
            .extensions_mut()
            .insert(AuthContext::anonymous(ip, user_agent));

        let jar =
            set_blank_auth_session_token_cookie(jar, state.config.app_env == AppEnv::Production);

        let response = next.run(request).await;

        return Ok((jar, response).into_response());
    };

    request.extensions_mut().insert(AuthContext::user(
        user.into(),
        session.into(),
        ip,
        user_agent,
    ));

    Ok(next.run(request).await)
}
