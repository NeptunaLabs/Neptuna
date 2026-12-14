use neptuna_db::{role::Role, user::User};
use neptuna_utils::db::is_unique_violation;

use crate::auth::{
    error::AuthError,
    roles::{MEMBER_ROLE, OWNER_ROLE},
};

#[derive(Clone)]
pub struct Users {
    db: toasty::Db,
}

impl Users {
    pub fn new(db: toasty::Db) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        email: String,
        username: String,
        password_hash: Vec<u8>,
        password_salt: Vec<u8>,
    ) -> Result<User, AuthError> {
        let mut db = self.db.clone();

        let role = Role::filter_by_name(if self.count().await? == 0 {
            OWNER_ROLE
        } else {
            MEMBER_ROLE
        })
        .get(&mut db)
        .await?;

        let user = toasty::create!(User {
            email,
            username,
            password_hash,
            password_salt,
            role_id: role.id,
        })
        .exec(&mut db)
        .await;

        match user {
            Ok(user) => Ok(user),
            Err(err) => {
                // the user schema model has only one unique constraint, which is the email field,
                // so we can safely assume that if we get a unique violation error,
                // it is because the email is already in use
                if is_unique_violation(&err) {
                    Err(AuthError::EmailAlreadyInUse)
                } else {
                    Err(AuthError::Database(err))
                }
            }
        }
    }

    pub async fn get_by_id(&self, id: &str) -> Result<Option<User>, AuthError> {
        let user = User::filter_by_id(id)
            .first()
            .exec(&mut self.db.clone())
            .await?;

        Ok(user)
    }

    pub async fn get_by_email(&self, email: &str) -> Result<Option<User>, AuthError> {
        let user = User::filter_by_email(email)
            .first()
            .exec(&mut self.db.clone())
            .await?;

        Ok(user)
    }

    pub async fn count(&self) -> Result<u64, AuthError> {
        User::all()
            .count()
            .exec(&mut self.db.clone())
            .await
            .map_err(AuthError::Database)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AuthError> {
        User::filter_by_id(id)
            .delete()
            .exec(&mut self.db.clone())
            .await?;

        Ok(())
    }
}
