use std::{sync::Arc, thread};

use argon2::{Argon2, Params};
use constant_time_eq::constant_time_eq;
use tokio::sync::Semaphore;

use crate::auth::error::AuthError;

#[derive(Clone)]
pub struct Passwords {
    semaphore: Arc<Semaphore>,
}

impl Passwords {
    pub async fn new() -> Self {
        let cpu_count = thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);

        let permits = cpu_count.saturating_sub(1).max(1);

        Self {
            semaphore: Arc::new(Semaphore::new(permits)),
        }
    }

    pub async fn hash_password(&self, password: &[u8], salt: &[u8]) -> Result<Vec<u8>, AuthError> {
        let permit = self.semaphore.clone().acquire_owned().await?;

        let password = password.to_owned();
        let salt = salt.to_owned();

        tokio::task::spawn_blocking(move || {
            let _permit = permit;

            let params = Params::new(16 * 1024, 1, 3, Some(32)).map_err(AuthError::Argon2)?;

            let argon2 = Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);

            let mut password_hash = vec![0u8; 32];

            argon2
                .hash_password_into(&password, &salt, &mut password_hash)
                .map_err(AuthError::Argon2)?;

            Ok(password_hash)
        })
        .await?
    }

    pub async fn validate_password(
        &self,
        password: &[u8],
        salt: &[u8],
        password_hash: &[u8],
    ) -> Result<bool, AuthError> {
        let hash = self.hash_password(password, salt).await?;

        if !constant_time_eq(password_hash, &hash) {
            return Ok(false);
        }

        Ok(true)
    }
}
