use std::error::Error as StdError;

pub fn is_unique_violation(err: &toasty::Error) -> bool {
    let mut source: Option<&(dyn StdError + 'static)> = Some(err);

    while let Some(err) = source {
        if let Some(pg_err) = err.downcast_ref::<tokio_postgres::Error>()
            // unique_violation code
            && pg_err.code().is_some_and(|code| code.code() == "23505")
        {
            return true;
        }

        source = err.source();
    }

    false
}
