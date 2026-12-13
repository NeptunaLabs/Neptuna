use neptuna_backend::utils::openapi::generate_openapi_doc;

fn main() -> anyhow::Result<()> {
    generate_openapi_doc()?;

    Ok(())
}
