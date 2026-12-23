use validator::ValidationError;

pub fn validate_expiration(value: i64) -> Result<(), ValidationError> {
    if [30, 60, 90].contains(&value) {
        Ok(())
    } else {
        Err(ValidationError::new("invalid_expiration"))
    }
}
