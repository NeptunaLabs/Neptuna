use std::process::ExitCode;

use axum::{
    Json, Router,
    body::Body,
    http::{HeaderName, Request, StatusCode},
    middleware,
    response::IntoResponse,
};
use neptuna_backend::{
    config::config::Config,
    middlewares::auth::auth_middleware,
    router::{self, ApiDoc},
    state::AppState,
    utils::{error::error_chain, log, openapi::generate_openapi_doc},
};
use neptuna_shared::error::ApiResponseError;
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::{
    LatencyUnit,
    catch_panic::CatchPanicLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::{DefaultOnFailure, DefaultOnResponse, TraceLayer},
};
use tracing::Level;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_scalar::{Scalar, Servable};

const REQUEST_ID_HEADER: HeaderName = HeaderName::from_static("x-request-id");

#[tokio::main]
async fn main() -> ExitCode {
    let config = match Config::new() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("startup failed: {error}");

            return ExitCode::FAILURE;
        }
    };

    log::init(config.app_env);

    match generate_openapi_doc() {
        Ok(()) => (),
        Err(error) => {
            tracing::error!(
                error = %error,
                "startup failed"
            );

            return ExitCode::FAILURE;
        }
    }

    let port = config.port;
    let app_env = config.app_env;

    let state = match AppState::new(config).await {
        Ok(state) => state,
        Err(error) => {
            tracing::error!(error = error_chain(&error), "startup failed");

            return ExitCode::FAILURE;
        }
    };

    let router = build_router(state);

    let listener = match TcpListener::bind(format!("0.0.0.0:{port}")).await {
        Ok(listener) => listener,
        Err(error) => {
            tracing::error!(error = error_chain(&error), "startup failed");

            return ExitCode::FAILURE;
        }
    };

    tracing::info!(
        port,
        env = %app_env,
        frontend = cfg!(feature = "embedded-frontend"),
        "server listening"
    );

    match axum::serve(listener, router).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(
                error = %error,
                "startup failed"
            );

            return ExitCode::FAILURE;
        }
    }
}

fn build_router(state: AppState) -> Router {
    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .nest("/api", router::router())
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .with_state(state)
        .split_for_parts();

    let router = router.merge(Scalar::with_url("/api/scalar", api));

    #[cfg(feature = "embedded-frontend")]
    let router = router.fallback(neptuna_backend::frontend::serve);

    router.layer(
        ServiceBuilder::new()
            .layer(SetRequestIdLayer::new(REQUEST_ID_HEADER, MakeRequestUuid))
            .layer(
                TraceLayer::new_for_http()
                    .make_span_with(|request: &Request<Body>| {
                        let request_id = request
                            .headers()
                            .get(REQUEST_ID_HEADER)
                            .and_then(|value| value.to_str().ok())
                            .unwrap_or("-");

                        tracing::debug_span!(
                            "http",
                            method = %request.method(),
                            path = %request.uri().path(),
                            request_id = %request_id,
                        )
                    })
                    .on_response(
                        DefaultOnResponse::new()
                            .level(Level::DEBUG)
                            .latency_unit(LatencyUnit::Millis),
                    )
                    .on_failure(DefaultOnFailure::new().level(Level::ERROR)),
            )
            .layer(PropagateRequestIdLayer::new(REQUEST_ID_HEADER))
            .layer(CatchPanicLayer::custom(|_payload| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponseError {
                        code: "INTERNAL_SERVER_ERROR",
                        message: "Internal server error".to_string(),
                        errors: None,
                        error_id: None,
                    }),
                )
                    .into_response()
            })),
    )
}
