#[derive(Debug)]
pub struct SessionWithSecret {
    pub id: String,
    pub user_id: String,
    pub secret: Vec<u8>,

    pub expires_at: jiff::Timestamp,
    pub updated_at: jiff::Timestamp,
    pub created_at: jiff::Timestamp,
}
