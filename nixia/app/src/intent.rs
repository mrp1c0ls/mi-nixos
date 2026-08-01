use std::{fs, path::Path};

use crate::{
    planner::{planner::detect_profile, profile::ProfileKind},
    schema::engine::SchemaEngine,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestIntent {
    Question,
    Change,
    Profile(ProfileKind),
}

pub fn classify_request(request: &str) -> RequestIntent {
    let normalized = request.trim().to_lowercase();

    if let Some(profile) = detect_profile(&normalized) {
        return RequestIntent::Profile(profile);
    }

    let question_starters = [
        "qué ",
        "que ",
        "cómo ",
        "como ",
        "dónde ",
        "donde ",
        "cuál ",
        "cual ",
        "por qué ",
        "porque ",
        "para qué ",
    ];

    if normalized.ends_with('?')
        || question_starters
            .iter()
            .any(|starter| normalized.starts_with(starter))
    {
        RequestIntent::Question
    } else {
        RequestIntent::Change
    }
}

pub fn answer_known_setting(project_root: &Path, request: &str) -> Result<Option<String>, String> {
    let engine = SchemaEngine::load(project_root)?;

    let Some(entry) = engine.find(request) else {
        return Ok(None);
    };

    let file_path = project_root.join(&entry.file);

    let content = fs::read_to_string(&file_path)
        .map_err(|error| format!("No se pudo leer {}: {error}", file_path.display()))?;

    let current_line = content
        .lines()
        .find(|line| line.trim_start().starts_with(&format!("{} =", entry.key)))
        .ok_or_else(|| format!("No se encontró `{}` en {}.", entry.key, entry.file))?;

    let current_value = extract_value(current_line)?;

    let response = format!(
        "{}\n\n\
         Archivo: `{}`\n\
         Opción: `{}`\n\
         Valor actual: `{}`\n\n\
         Puedo realizar ese cambio por ti.",
        entry.description, entry.file, entry.key, current_value
    );

    Ok(Some(response))
}

fn extract_value(line: &str) -> Result<String, String> {
    let value = line
        .split_once('=')
        .map(|(_, value)| value)
        .ok_or_else(|| "La configuración tiene un formato inválido.".to_string())?
        .trim()
        .trim_end_matches(';')
        .trim_matches('"');

    Ok(value.to_string())
}
