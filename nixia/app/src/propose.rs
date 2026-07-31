use std::{
    fs,
    path::{Path, PathBuf},
};

#[path = "schema/mod.rs"]
mod schema;

use schema::engine::{SchemaEngine, SchemaEntry};

#[derive(Debug)]
pub struct Proposal {
    pub file: PathBuf,
    pub old_line: String,
    pub new_line: String,
}

pub fn propose_change(project_root: &Path, request: &str) -> Result<Proposal, String> {
    let engine = SchemaEngine::load(project_root)?;

    let entry = engine
        .find(request)
        .ok_or_else(|| "Nixia no encontró un parámetro compatible en nixia/schema.".to_string())?;

    if entry.value_type != "float" {
        return Err(format!(
            "El tipo `{}` todavía no está soportado.",
            entry.value_type
        ));
    }

    create_float_proposal(project_root, request, entry)
}

fn create_float_proposal(
    project_root: &Path,
    request: &str,
    entry: &SchemaEntry,
) -> Result<Proposal, String> {
    let file = PathBuf::from(&entry.file);
    let full_path = project_root.join(&file);

    let content = fs::read_to_string(&full_path)
        .map_err(|error| format!("No se pudo leer {}: {error}", full_path.display()))?;

    let original_line = content
        .lines()
        .find(|line| line.trim_start().starts_with(&format!("{} =", entry.key)))
        .ok_or_else(|| format!("No se encontró `{}` en {}.", entry.key, file.display()))?;

    let current_value = extract_float_value(original_line)?;
    let requested_value = extract_requested_number(request);

    let step = entry.step.unwrap_or(0.05);
    let normalized = request.to_lowercase();

    let mut new_value = if let Some(value) = requested_value {
        value
    } else if normalized.contains("menos transpar")
        || normalized.contains("más opac")
        || normalized.contains("mas opac")
    {
        current_value + step
    } else {
        current_value - step
    };

    if let Some(minimum) = entry.minimum {
        new_value = new_value.max(minimum);
    }

    if let Some(maximum) = entry.maximum {
        new_value = new_value.min(maximum);
    }

    let indentation: String = original_line
        .chars()
        .take_while(|character| character.is_whitespace())
        .collect();

    Ok(Proposal {
        file,
        old_line: original_line.to_string(),
        new_line: format!("{indentation}{} = {:.2};", entry.key, new_value),
    })
}

fn extract_float_value(line: &str) -> Result<f64, String> {
    line.split_once('=')
        .map(|(_, value)| value)
        .ok_or_else(|| "La línea tiene un formato inválido.".to_string())?
        .trim()
        .trim_end_matches(';')
        .parse::<f64>()
        .map_err(|error| format!("No se pudo interpretar el valor actual: {error}"))
}

fn extract_requested_number(request: &str) -> Option<f64> {
    request
        .split(|character: char| {
            !character.is_ascii_digit() && character != '.' && character != ','
        })
        .filter(|part| !part.is_empty())
        .find_map(|part| part.replace(',', ".").parse::<f64>().ok())
}
