use std::{fs, path::Path};

use crate::schema::engine::SchemaEngine;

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
