use crate::permission::Permission;

#[derive(Debug)]
pub struct ApiKeyWithToken {
    pub id: String,
    pub token: String,

    pub name: String,
    pub description: Option<String>,

    pub permissions: Vec<Permission>,

    pub expires_at: Option<jiff::Timestamp>,
    pub updated_at: jiff::Timestamp,
    pub created_at: jiff::Timestamp,
}
