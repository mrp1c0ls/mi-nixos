use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ApiResponse {
    pub kind: String,
    pub title: String,
    pub description: String,
    pub changes: Vec<String>,
    pub can_apply: bool,
    pub status: String,
}
