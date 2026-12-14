use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub enum Filter {
    #[serde(rename = "a-z")]
    AtoZ,
    #[serde(rename = "z-a")]
    ZtoA,
    #[serde(rename = "newest")]
    Newest,
    #[serde(rename = "oldest")]
    Oldest,
}
