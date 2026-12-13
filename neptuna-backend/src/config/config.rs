use core::fmt;
use std::str::FromStr;

use crate::config::{
    error::ConfigError,
    util::{optional, required},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AppEnv {
    #[default]
    Development,
    Production,
}

impl FromStr for AppEnv {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "development" => Ok(AppEnv::Development),
            "production" => Ok(AppEnv::Production),
            _ => Err("expected one of: development, production".to_string()),
        }
    }
}

impl fmt::Display for AppEnv {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            AppEnv::Development => "development",
            AppEnv::Production => "production",
        })
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub app_env: AppEnv,
    pub port: u16,
    pub database_url: String,
}

impl Config {
    pub fn new() -> Result<Self, ConfigError> {
        dotenvy::dotenv().ok();

        Ok(Self {
            app_env: optional("APP_ENV")?.unwrap_or_default(),
            port: optional("PORT")?.unwrap_or(3000),
            database_url: required("DATABASE_URL")?,
        })
    }
}
