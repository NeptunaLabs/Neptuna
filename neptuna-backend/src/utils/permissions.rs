use std::collections::HashSet;

use neptuna_core::auth::error::AuthError;
use neptuna_shared::permission::Permission;

use crate::error::AppError;

// not sure, prob remake ts
pub fn ensure_permissions_allowed(
    requested: impl IntoIterator<Item = Permission>,
    allowed: &HashSet<Permission>,
) -> Result<(), AppError> {
    for permission in requested {
        if !allowed.contains(&permission) {
            return Err(AuthError::MissingPermission(permission).into());
        }
    }

    Ok(())
}
