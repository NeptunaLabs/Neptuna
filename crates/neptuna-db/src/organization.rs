use neptuna_shared::organization::Organization as APIOrganization;
use neptuna_utils::id::generate_id;

#[derive(Debug, toasty::Model, Clone)]
pub struct Organization {
    #[key]
    #[default(generate_id())]
    pub id: String,

    pub name: String,

    #[default(false)]
    pub system: bool,

    #[auto]
    updated_at: jiff::Timestamp,
    #[auto]
    created_at: jiff::Timestamp,
}

impl From<Organization> for APIOrganization {
    fn from(organization: Organization) -> Self {
        Self {
            id: organization.id.to_string(),
            name: organization.name,
            system: organization.system,
            created_at: organization.created_at.as_millisecond(),
        }
    }
}
