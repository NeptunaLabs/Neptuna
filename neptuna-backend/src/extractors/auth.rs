use std::collections::HashSet;

use axum::{extract::FromRequestParts, http::request::Parts};

use neptuna_api::{session::Session, user::User};
use neptuna_core::auth::error::AuthError;
use neptuna_shared::permission::Permission;

use crate::error::AppError;

#[derive(Clone)]
pub enum AuthCredentials {
    User {
        session: Session,
    },
    ApiKey {
        id: String,
        permissions: Vec<Permission>,
    },
}

#[derive(Clone)]
pub struct AuthenticatedIdentity {
    pub user: User,
    pub credentials: AuthCredentials,
}

#[derive(Clone)]
pub struct AuthContext {
    pub identity: Option<AuthenticatedIdentity>,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
}

impl AuthContext {
    pub fn anonymous(ip: Option<String>, user_agent: Option<String>) -> Self {
        Self {
            identity: None,
            ip,
            user_agent,
        }
    }

    pub fn user(
        user: User,
        session: Session,
        ip: Option<String>,
        user_agent: Option<String>,
    ) -> Self {
        Self {
            identity: Some(AuthenticatedIdentity {
                user,
                credentials: AuthCredentials::User { session },
            }),
            ip,
            user_agent,
        }
    }

    pub fn api_key(
        user: User,
        id: String,
        permissions: Vec<Permission>,
        ip: Option<String>,
        user_agent: Option<String>,
    ) -> Self {
        Self {
            identity: Some(AuthenticatedIdentity {
                user,
                credentials: AuthCredentials::ApiKey { id, permissions },
            }),
            ip,
            user_agent,
        }
    }
}

#[derive(Clone)]
pub struct OptionalAuth {
    pub identity: Option<AuthenticatedIdentity>,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
}

impl OptionalAuth {
    pub fn is_authenticated(&self) -> bool {
        self.identity.is_some()
    }

    pub fn is_anonymous(&self) -> bool {
        self.identity.is_none()
    }

    pub fn user(&self) -> Option<&User> {
        self.identity.as_ref().map(|identity| &identity.user)
    }

    pub fn credentials(&self) -> Option<&AuthCredentials> {
        self.identity.as_ref().map(|identity| &identity.credentials)
    }

    pub fn require_anonymous(&self) -> Result<(), AppError> {
        if self.is_anonymous() {
            return Ok(());
        }

        Err(AuthError::AlreadyAuthenticated.into())
    }
}

impl<S> FromRequestParts<S> for OptionalAuth
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth = parts
            .extensions
            .get::<AuthContext>()
            .cloned()
            .ok_or(AuthError::InvalidSession)?;

        Ok(Self {
            identity: auth.identity,
            ip: auth.ip,
            user_agent: auth.user_agent,
        })
    }
}

pub struct ProtectedAuth {
    pub user: User,
    pub credentials: AuthCredentials,
    pub ip: Option<String>,
    pub user_agent: Option<String>,

    effective_permissions: HashSet<Permission>,
}

impl ProtectedAuth {
    pub fn has(&self, permission: Permission) -> bool {
        self.effective_permissions.contains(&permission)
    }

    pub fn permissions(&self) -> &HashSet<Permission> {
        &self.effective_permissions
    }

    pub fn require(&self, permission: Permission) -> Result<(), AppError> {
        if self.has(permission) {
            return Ok(());
        }

        Err(AuthError::MissingPermission(permission).into())
    }

    pub fn require_session(&self) -> Result<&Session, AppError> {
        match &self.credentials {
            AuthCredentials::User { session } => Ok(session),
            AuthCredentials::ApiKey { .. } => Err(AuthError::InvalidAuthMethod.into()),
        }
    }

    pub fn require_api_key(&self) -> Result<(&str, &[Permission]), AppError> {
        match &self.credentials {
            AuthCredentials::ApiKey { id, permissions } => {
                Ok((id.as_str(), permissions.as_slice()))
            }
            AuthCredentials::User { .. } => Err(AuthError::InvalidAuthMethod.into()),
        }
    }

    pub fn is_api_key(&self) -> bool {
        matches!(self.credentials, AuthCredentials::ApiKey { .. })
    }

    pub fn is_session(&self) -> bool {
        matches!(self.credentials, AuthCredentials::User { .. })
    }

    pub fn ip(&self) -> Option<&str> {
        self.ip.as_deref()
    }

    pub fn user_agent(&self) -> Option<&str> {
        self.user_agent.as_deref()
    }
}

impl<S> FromRequestParts<S> for ProtectedAuth
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let auth = <OptionalAuth as FromRequestParts<S>>::from_request_parts(parts, state).await?;

        let identity = auth.identity.ok_or(AuthError::InvalidSession)?;

        let user_permissions = match &identity.user.role {
            Some(role) => role.permissions.clone(),
            None if identity.user.owner => Permission::owner(),
            None => Permission::member(),
        };

        let effective_permissions = match &identity.credentials {
            AuthCredentials::User { .. } => user_permissions,

            AuthCredentials::ApiKey { permissions, .. } => {
                let key_permissions: HashSet<Permission> = permissions.iter().cloned().collect();

                user_permissions
                    .intersection(&key_permissions)
                    .cloned()
                    .collect()
            }
        };

        Ok(Self {
            user: identity.user,
            credentials: identity.credentials,
            ip: auth.ip,
            user_agent: auth.user_agent,
            effective_permissions,
        })
    }
}
