#[derive(Debug, Clone)]
pub struct Monitor {
    pub name: String,
    pub description: String,
    pub width: i32,
    pub height: i32,
    pub refresh: f64,
    pub internal: bool,
}

impl Monitor {
    pub fn mode_string(&self) -> String {
        format!("{}x{}@{:.3}Hz", self.width, self.height, self.refresh)
    }

    pub fn kind_name(&self) -> &'static str {
        if self.internal {
            "Pantalla interna"
        } else {
            "Pantalla externa"
        }
    }
}
