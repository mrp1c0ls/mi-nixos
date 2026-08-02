use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ApiResponse {
    #[serde(rename = "kind")]
    pub _kind: String,

    pub title: String,
    pub description: String,
    pub changes: Vec<String>,
    pub can_apply: bool,
    pub status: String,
}
