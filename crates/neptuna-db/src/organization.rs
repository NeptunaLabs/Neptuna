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
    pub updated_at: jiff::Timestamp,
    #[auto]
    pub created_at: jiff::Timestamp,
}
