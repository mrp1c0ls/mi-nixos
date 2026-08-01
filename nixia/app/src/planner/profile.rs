#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileKind {
    Modern,
    Minimal,
    Performance,
    Battery,
}

impl ProfileKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Modern => "moderno",
            Self::Minimal => "minimalista",
            Self::Performance => "rendimiento",
            Self::Battery => "ahorro de batería",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum PlannedValue {
    Float(f64),
    Integer(i64),
    Boolean(bool),
}

impl PlannedValue {
    pub fn display_value(&self) -> String {
        match self {
            Self::Float(value) => format!("{value:.2}"),
            Self::Integer(value) => value.to_string(),
            Self::Boolean(true) => "activado".to_string(),
            Self::Boolean(false) => "desactivado".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlannedChange {
    pub key: &'static str,
    pub value: PlannedValue,
    pub reason: &'static str,
}

#[derive(Debug, Clone)]
pub struct Profile {
    pub kind: ProfileKind,
    pub description: &'static str,
    pub changes: Vec<PlannedChange>,
}
