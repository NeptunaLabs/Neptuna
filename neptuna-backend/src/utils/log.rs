use std::{backtrace::Backtrace, panic};

use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::config::AppEnv;

pub fn init(app_env: AppEnv) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| match app_env {
        // prevents tokio postgres from leaking data into the debug logs
        AppEnv::Development => EnvFilter::new("debug,tokio_postgres=info"),
        AppEnv::Production => EnvFilter::new("info,tokio_postgres=info"),
    });

    tracing_subscriber::registry()
        .with(filter)
        .with(
            fmt::layer()
                .with_ansi(true)
                .with_target(true)
                .with_line_number(app_env != AppEnv::Production),
        )
        .init();

    panic::set_hook(Box::new(|info| {
        let payload = info.payload();

        let message = payload
            .downcast_ref::<&str>()
            .map(|message| (*message).to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown panic payload".to_string());

        let location = info
            .location()
            .map(ToString::to_string)
            .unwrap_or_else(|| "unknown".to_string());

        tracing::error!(
            panic.message = %message,
            panic.location = %location,
            panic.backtrace = %Backtrace::capture(),
            "panic"
        );
    }));
}
