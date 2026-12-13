use neptuna_utils::id::generate_id;

#[derive(Debug, toasty::Model, Clone)]
pub struct Settings {
    #[key]
    #[default(generate_id())]
    pub id: String,

    #[default(false)]
    pub registration_open: bool,

    #[auto]
    pub updated_at: jiff::Timestamp,
    #[auto]
    pub created_at: jiff::Timestamp,
}
