use neptuna_db::organization::Organization as DBOrganization;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Organization {
    pub id: String,
    pub name: String,
    pub system: bool,
    pub created_at: i64,
}

impl From<DBOrganization> for Organization {
    fn from(org: DBOrganization) -> Self {
        Self {
            id: org.id,
            name: org.name,
            system: org.system,
            created_at: org.created_at.as_millisecond(),
        }
    }
}
