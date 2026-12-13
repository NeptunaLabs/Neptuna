use std::error::Error;

// todo: delete ts i don't have time to redo ts rn
pub fn error_chain(error: &dyn Error) -> String {
    let mut chain = error.to_string();
    let mut source = error.source();

    while let Some(current) = source {
        let message = current.to_string();

        if !chain.ends_with(&message) {
            chain.push_str(": ");
            chain.push_str(&message);
        }

        source = current.source();
    }

    chain
}
