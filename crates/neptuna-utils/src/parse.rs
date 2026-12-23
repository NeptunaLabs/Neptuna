use axum::http::HeaderValue;
use data_encoding::BASE64URL_NOPAD;

pub fn encode_auth_id(session_id: &[u8]) -> String {
    BASE64URL_NOPAD.encode(session_id)
}

pub fn encode_auth_secret(secret: &[u8]) -> String {
    BASE64URL_NOPAD.encode(secret)
}

pub fn decode_auth_secret(secret: &str) -> Option<Vec<u8>> {
    BASE64URL_NOPAD.decode(secret.as_bytes()).ok()
}

pub fn format_auth_token(id: &str, secret: &[u8]) -> String {
    format!("{}.{}", id, encode_auth_secret(secret))
}

pub fn parse_auth_token(token: &str) -> Option<(&str, Vec<u8>)> {
    let (id, secret) = token.split_once(".")?;

    let secret = decode_auth_secret(secret)?;

    Some((id, secret))
}

pub fn format_api_key(id: &str, secret: &[u8]) -> String {
    format!("neptuna_{}.{}", id, encode_auth_secret(secret))
}

pub fn parse_api_key(header: &HeaderValue) -> Option<(String, Vec<u8>)> {
    let value = header.to_str().ok()?;
    let mut parts = value.split_ascii_whitespace();

    if !parts.next()?.eq_ignore_ascii_case("Bearer") {
        return None;
    }

    let token = parts.next()?;

    if parts.next().is_some() {
        return None;
    }

    let value = token.strip_prefix("neptuna_")?;
    let (key_id, secret) = value.split_once('.')?;
    let secret = decode_auth_secret(secret)?;

    Some((key_id.to_string(), secret))
}
