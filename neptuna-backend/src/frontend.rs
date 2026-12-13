use axum::{
    body::Body,
    extract::OriginalUri,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use rust_embed::Embed;

#[derive(Embed)]
#[folder = "../neptuna-frontend/build"]
struct Assets;

pub async fn serve(OriginalUri(uri): OriginalUri) -> Response {
    let path = uri.path().trim_start_matches('/');

    if !path.is_empty()
        && let Some(file) = Assets::get(path)
    {
        let mime = mime_guess::from_path(path).first_or_octet_stream();

        return (
            [(header::CONTENT_TYPE, mime.as_ref().to_string())],
            Body::from(file.data.into_owned()),
        )
            .into_response();
    }

    let Some(fallback) = Assets::get("fallback.html") else {
        tracing::error!("fallback.html is missing from the embedded frontend assets");

        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Frontend assets are unavailable",
        )
            .into_response();
    };

    (
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        Body::from(fallback.data.into_owned()),
    )
        .into_response()
}
