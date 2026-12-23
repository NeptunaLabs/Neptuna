use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, SameSite},
};
use neptuna_utils::parse::format_auth_token;
use time::{OffsetDateTime, error::ComponentRange};

pub const AUTH_TOKEN_COOKIE_NAME: &str = "auth_token";

pub fn set_auth_session_token_cookie(
    jar: CookieJar,
    session_id: &str,
    secret: &[u8],
    expires: jiff::Timestamp,
    secure: bool,
) -> Result<CookieJar, ComponentRange> {
    let token = format_auth_token(session_id, secret);

    let expires = OffsetDateTime::from_unix_timestamp_nanos(expires.as_nanosecond())?;

    let cookie = Cookie::build((AUTH_TOKEN_COOKIE_NAME, token))
        .http_only(true)
        .same_site(SameSite::Lax)
        .path("/")
        .expires(expires)
        .secure(secure)
        .build();

    Ok(jar.add(cookie))
}

pub fn set_blank_auth_session_token_cookie(jar: CookieJar, secure: bool) -> CookieJar {
    let cookie = Cookie::build((AUTH_TOKEN_COOKIE_NAME, ""))
        .http_only(true)
        .same_site(SameSite::Lax)
        .path("/")
        .max_age(time::Duration::ZERO)
        .secure(secure)
        .build();

    jar.add(cookie)
}
