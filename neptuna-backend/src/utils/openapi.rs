use std::{fs, path::Path};

use utoipa::OpenApi;

use crate::router::ApiDoc;

pub fn generate_openapi_doc() -> anyhow::Result<()> {
    let openapi = ApiDoc::openapi();

    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../neptuna-frontend/src/lib/api/openapi.json");

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, serde_json::to_string(&openapi)?)?;

    Ok(())
}
