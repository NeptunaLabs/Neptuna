use neptuna_api::searchparams::SearchParams;
use neptuna_db::{role::Role, user::User};
use neptuna_utils::db::is_unique_violation;
use toasty::stmt::{List, Query};

use crate::auth::error::AuthError;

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
        role_id: Option<String>,
        password_hash: Vec<u8>,
        password_salt: Vec<u8>,
    ) -> Result<User, AuthError> {
        let mut db = self.db.clone();

        let user_count = self.count().await?;

        let user = toasty::create!(User {
            role_id,
            email,
            username,
            owner: user_count == 0,
            password_hash,
            password_salt,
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

    pub async fn update(
        &self,
        id: &str,
        email: Option<String>,
        username: Option<String>,
        role_id: Option<String>,
        password_hash_salt: Option<(Vec<u8>, Vec<u8>)>,
    ) -> Result<User, AuthError> {
        let mut db = self.db.clone();

        let mut user = User::filter_by_id(id).get(&mut db).await?;

        let mut builder = user.update();

        if let Some(email) = email {
            builder = builder.email(email);
        }

        if let Some(username) = username {
            builder = builder.email(username);
        }

        if let Some(role_id) = role_id {
            let role = Role::filter_by_id(role_id).get(&mut db).await?;

            builder = builder.role_id(role.id);
        }

        if let Some((password_hash, password_salt)) = password_hash_salt {
            builder = builder
                .password_hash(password_hash)
                .password_salt(password_salt);
        }

        builder.exec(&mut db).await?;

        Ok(user)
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

    pub async fn paginate(&self, params: &SearchParams) -> Result<Vec<User>, AuthError> {
        let query = Query::<List<User>>::all();

        let query = params.search(query, User::fields().username());

        let query = params.paginate(
            query,
            User::fields().username(),
            User::fields().created_at(),
            User::fields().id(),
        );

        let users = query.exec(&mut self.db.clone()).await?;

        Ok(users)
    }

    pub async fn count(&self) -> Result<u64, AuthError> {
        User::all()
            .count()
            .exec(&mut self.db.clone())
            .await
            .map_err(AuthError::Database)
    }

    pub async fn count_by_role_id(&self, role_id: &str) -> Result<u64, AuthError> {
        User::filter_by_role_id(role_id)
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
