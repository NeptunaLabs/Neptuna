use constant_time_eq::constant_time_eq;
use jiff::Timestamp;
use neptuna_api::searchparams::SearchParams;
use neptuna_db::api_key::ApiKey;
use neptuna_shared::{api_key::ApiKeyWithToken, permission::Permission};
use neptuna_utils::{
    parse::format_api_key,
    random::{generate_auth_secret, hash_auth_secret},
};
use toasty::stmt::{List, Query};

use crate::api_keys::error::ApiKeysError;

#[derive(Clone)]
pub struct ApiKeys {
    db: toasty::Db,
}

impl ApiKeys {
    pub fn new(db: toasty::Db) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        user_id: String,
        name: String,
        description: Option<String>,
        permissions: Vec<Permission>,
        expires_at: Option<Timestamp>,
    ) -> Result<ApiKeyWithToken, ApiKeysError> {
        let secret: Vec<u8> = generate_auth_secret();
        let secret_hash = hash_auth_secret(&secret);

        let api_key = toasty::create!(ApiKey {
            user_id,
            name,
            description,
            permissions,
            secret_hash,
            expires_at
        })
        .exec(&mut self.db.clone())
        .await?;

        Ok(ApiKeyWithToken {
            id: api_key.id.clone(),
            token: format_api_key(&api_key.id, &secret),
            name: api_key.name,
            description: api_key.description,
            permissions: api_key.permissions.0,
            expires_at: api_key.expires_at,
            updated_at: api_key.updated_at,
            created_at: api_key.created_at,
        })
    }

    pub async fn update(
        &self,
        id: &str,
        name: Option<String>,
        description: Option<String>,
        permissions: Option<Vec<Permission>>,
        expires_at: Option<Timestamp>,
    ) -> Result<ApiKey, ApiKeysError> {
        let mut db = self.db.clone();

        let mut api_key = ApiKey::filter_by_id(id)
            .first()
            .exec(&mut db)
            .await?
            .ok_or(ApiKeysError::NotFound(id.to_string()))?;

        let mut builder = api_key.update();

        if let Some(name) = name {
            builder = builder.name(name);
        };

        if let Some(description) = description {
            builder = builder.description(description);
        }

        if let Some(permissions) = permissions {
            builder = builder.permissions(permissions);
        }

        builder = builder.expires_at(expires_at);

        builder.exec(&mut db).await?;

        Ok(api_key)
    }

    pub async fn reset_token(&self, id: &str) -> Result<ApiKeyWithToken, ApiKeysError> {
        let mut db = self.db.clone();

        let mut api_key = ApiKey::filter_by_id(id)
            .first()
            .exec(&mut db)
            .await?
            .ok_or(ApiKeysError::NotFound(id.to_string()))?;

        let secret = generate_auth_secret();
        let secret_hash = hash_auth_secret(&secret);

        api_key
            .update()
            .secret_hash(secret_hash)
            .exec(&mut db)
            .await?;

        Ok(ApiKeyWithToken {
            id: api_key.id.clone(),
            token: format_api_key(&api_key.id, &secret),
            name: api_key.name,
            description: api_key.description,
            permissions: api_key.permissions.0,
            expires_at: api_key.expires_at,
            updated_at: api_key.updated_at,
            created_at: api_key.created_at,
        })
    }

    pub async fn get_by_id(&self, id: &str) -> Result<Option<ApiKey>, ApiKeysError> {
        ApiKey::filter_by_id(id)
            .first()
            .exec(&mut self.db.clone())
            .await
            .map_err(ApiKeysError::Database)
    }

    pub async fn paginate(&self, params: &SearchParams) -> Result<Vec<ApiKey>, ApiKeysError> {
        let query = Query::<List<ApiKey>>::all();

        let query = params.search(query, ApiKey::fields().name());

        let query = params.paginate(
            query,
            ApiKey::fields().name(),
            ApiKey::fields().created_at(),
            ApiKey::fields().id(),
        );

        let api_keys = query.exec(&mut self.db.clone()).await?;

        Ok(api_keys)
    }

    pub async fn count(&self) -> Result<u64, ApiKeysError> {
        ApiKey::all()
            .count()
            .exec(&mut self.db.clone())
            .await
            .map_err(ApiKeysError::Database)
    }

    pub async fn validate(&self, id: &str, secret: &[u8]) -> Result<Option<ApiKey>, ApiKeysError> {
        let mut db = self.db.clone();

        let api_key = ApiKey::filter_by_id(id).first().exec(&mut db).await?;

        let Some(api_key) = api_key else {
            return Ok(None);
        };

        let secret_hash = hash_auth_secret(secret);

        if !constant_time_eq(&api_key.secret_hash, &secret_hash) {
            return Err(ApiKeysError::Invalid);
        }

        if api_key.expires_at.is_some_and(|t| t < Timestamp::now()) {
            api_key.delete().exec(&mut db).await.ok();

            return Err(ApiKeysError::Expired);
        }

        Ok(Some(api_key))
    }

    pub async fn invalidate(&self, id: &str) -> Result<(), ApiKeysError> {
        let mut db = self.db.clone();

        ApiKey::filter_by_id(id)
            .first()
            .exec(&mut db)
            .await?
            .ok_or(ApiKeysError::NotFound(id.to_string()))?
            .delete()
            .exec(&mut db)
            .await?;

        Ok(())
    }
}
