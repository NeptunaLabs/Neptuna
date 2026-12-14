// https://auth.pilcrowonpaper.com/ <3

use neptuna_utils::random::generate_random_secure_bytes;

use crate::auth::{
    error::AuthError, passwords::Passwords, roles::Roles, sessions::Sessions, users::Users,
};

#[derive(Clone)]
pub struct Auth {
    pub users: Users,
    pub sessions: Sessions,
    pub roles: Roles,
    pub passwords: Passwords,

    pub dummy_password_salt: Vec<u8>,
    pub dummy_password_hash: Vec<u8>,
}

impl Auth {
    pub async fn new(db: toasty::Db) -> Result<Self, AuthError> {
        let users = Users::new(db.clone());
        let sessions = Sessions::new(db.clone());
        let roles = Roles::new(db);
        let passwords = Passwords::new().await;

        let dummy_password_salt = generate_random_secure_bytes(32);
        let dummy_password = generate_random_secure_bytes(32);
        let dummy_password_hash = passwords
            .hash_password(&dummy_password, &dummy_password_salt)
            .await?;

        Ok(Self {
            users,
            sessions,
            roles,
            passwords,
            dummy_password_salt,
            dummy_password_hash,
        })
    }
}
