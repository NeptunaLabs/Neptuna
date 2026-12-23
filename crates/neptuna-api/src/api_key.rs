use neptuna_db::api_key::ApiKey as ApiKeyModel;
use neptuna_shared::{api_key::ApiKeyWithToken as ApiKeyWithTokenModel, permission::Permission};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApiKey {
    pub id: String,
    pub name: String,
    pub description: Option<String>,

    pub permissions: Vec<Permission>,

    pub expires_at: Option<i64>,
    pub created_at: i64,
}

impl From<ApiKeyModel> for ApiKey {
    fn from(api_key: ApiKeyModel) -> Self {
        Self {
            id: api_key.id,
            name: api_key.name,
            description: api_key.description,
            permissions: api_key.permissions.0,
            expires_at: api_key
                .expires_at
                .map(|timestamp| timestamp.as_millisecond()),
            created_at: api_key.created_at.as_millisecond(),
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyWithToken {
    pub id: String,
    pub token: String,

    pub name: String,
    pub description: Option<String>,

    pub permissions: Vec<Permission>,

    pub expires_at: Option<i64>,
    pub created_at: i64,
}

impl From<ApiKeyWithTokenModel> for ApiKeyWithToken {
    fn from(api_key: ApiKeyWithTokenModel) -> Self {
        Self {
            id: api_key.id,
            token: api_key.token,
            name: api_key.name,
            description: api_key.description,
            permissions: api_key.permissions,
            expires_at: api_key.expires_at.map(|expires| expires.as_millisecond()),
            created_at: api_key.created_at.as_millisecond(),
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyList {
    pub api_keys: Vec<ApiKey>,
    pub total: u64,
}
