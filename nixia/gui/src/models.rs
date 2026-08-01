use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ApiResponse {
    #[serde(rename = "kind")]
    pub kind: String,

    pub title: String,
    pub description: String,
    pub changes: Vec<String>,
    pub can_apply: bool,
    pub status: String,
}

#[derive(Debug)]
pub struct ChatResponse {
    pub text: String,
    pub can_apply: bool,
}
