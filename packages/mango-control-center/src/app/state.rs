use crate::model::layout::Layout;
use crate::model::monitor::Monitor;

#[derive(Debug, Default)]
pub struct AppState {
    pub monitors: Vec<Monitor>,
    pub selected_layout: Layout,
}
