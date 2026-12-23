use neptuna_core::{
    api_keys::api_keys::ApiKeys,
    auth::{auth::Auth, error::AuthError},
    organizations::{error::OrganizationsError, organizations::Organizations},
    roles::{error::RolesError, roles::Roles},
    settings::settings::Settings,
};
use thiserror::Error;

use crate::config::config::Config;

#[derive(Debug, Error)]
pub enum StartupError {
    #[error("Could not initialize the database")]
    Database(toasty::Error),

    #[error("Could not create system roles")]
    Roles(RolesError),

    #[error("Could not create default organization")]
    Organizations(#[from] OrganizationsError),

    #[error("Could not create settings record")]
    Settings(toasty::Error),

    #[error("Could not generate dummy password")]
    DummyPassword(#[from] AuthError),
}

#[derive(Clone)]
pub struct AppState {
    pub db: toasty::Db,
    pub config: Config,
    pub auth: Auth,
    pub roles: Roles,
    pub api_keys: ApiKeys,
    pub organizations: Organizations,
    pub settings: Settings,
}

impl AppState {
    pub async fn new(config: Config) -> Result<Self, StartupError> {
        let db = toasty::Db::builder()
            .models(toasty::models!(neptuna_db::*))
            .log_statement_params(false)
            .connect(&config.database_url)
            .await
            .map_err(StartupError::Database)?;

        // temporary code until the first release and migrations it ensures the db is always up to date with the latest models or at least i think it does idk
        let _ = db.push_schema().await;

        let auth = Auth::new(db.clone()).await?;

        let roles = Roles::new(db.clone());

        roles
            .sync_system_roles()
            .await
            .map_err(StartupError::Roles)?;

        let api_keys = ApiKeys::new(db.clone());

        let organizations = Organizations::new(db.clone());

        organizations.sync_default_organization().await?;

        let settings = Settings::new(db.clone());

        settings.upsert().await.map_err(StartupError::Settings)?;

        Ok(Self {
            db,
            config,
            auth,
            roles,
            api_keys,
            organizations,
            settings,
        })
    }
}
