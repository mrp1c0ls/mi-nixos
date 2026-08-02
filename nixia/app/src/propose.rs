use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{
    planner::profile::{PlannedChange, PlannedValue},
    schema::engine::{SchemaEngine, SchemaEntry},
};

#[derive(Debug, Clone)]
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

    match entry.value_type.as_str() {
        "float" => create_float_proposal(project_root, request, entry),

        "boolean" => create_boolean_proposal(project_root, request, entry),

        "integer" => create_integer_proposal(project_root, request, entry),

        "string" => create_string_proposal(project_root, request, entry),

        other => Err(format!("El tipo `{other}` todavía no está soportado.")),
    }
}

pub fn propose_planned_change(
    project_root: &Path,
    change: &PlannedChange,
) -> Result<Option<Proposal>, String> {
    let engine = SchemaEngine::load(project_root)?;

    let entry = engine.find(change.key).ok_or_else(|| {
        format!(
            "El Planner solicitó `{}`, pero no existe en nixia/schema.",
            change.key
        )
    })?;

    let (file, content, original_line) = read_setting(project_root, entry)?;

    let indentation = extract_indentation(&original_line);

    let new_line = match (&change.value, entry.value_type.as_str()) {
        (PlannedValue::Float(value), "float") => {
            validate_float(entry, *value)?;

            format!("{indentation}{} = {:.2};", entry.key, value)
        }

        (PlannedValue::Integer(value), "integer") => {
            validate_integer(entry, *value)?;

            format!("{indentation}{} = {};", entry.key, value)
        }

        (PlannedValue::Boolean(value), "boolean") => {
            format!("{indentation}{} = {};", entry.key, value)
        }

        _ => {
            return Err(format!(
                "El valor planeado para `{}` no coincide con el tipo `{}`.",
                entry.key, entry.value_type
            ));
        }
    };

    if original_line == new_line {
        return Ok(None);
    }

    let proposal = ensure_change(file, content, original_line, new_line)?;

    Ok(Some(proposal))
}

fn create_float_proposal(
    project_root: &Path,
    request: &str,
    entry: &SchemaEntry,
) -> Result<Proposal, String> {
    let (file, content, original_line) = read_setting(project_root, entry)?;

    let current_value = extract_float_value(&original_line)?;

    let requested_value = extract_requested_number(request);

    let step = entry.step.unwrap_or(0.05);
    let normalized = request.to_lowercase();

    let mut new_value = if let Some(value) = requested_value {
        value
    } else if contains_any(
        &normalized,
        &[
            "menos transpar",
            "más opac",
            "mas opac",
            "aumenta la opacidad",
        ],
    ) {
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

    let indentation = extract_indentation(&original_line);

    let new_line = format!("{indentation}{} = {:.2};", entry.key, new_value);

    ensure_change(file, content, original_line, new_line)
}

fn create_boolean_proposal(
    project_root: &Path,
    request: &str,
    entry: &SchemaEntry,
) -> Result<Proposal, String> {
    let (file, content, original_line) = read_setting(project_root, entry)?;

    let current_value = extract_boolean_value(&original_line)?;

    let normalized = request.to_lowercase();

    let new_value = if contains_any(
        &normalized,
        &[
            "desactiva",
            "desactivar",
            "deshabilita",
            "deshabilitar",
            "apaga",
            "false",
        ],
    ) {
        false
    } else if contains_any(
        &normalized,
        &[
            "activa",
            "activar",
            "habilita",
            "habilitar",
            "enciende",
            "true",
        ],
    ) {
        true
    } else {
        !current_value
    };

    let indentation = extract_indentation(&original_line);

    let new_line = format!("{indentation}{} = {};", entry.key, new_value);

    ensure_change(file, content, original_line, new_line)
}

fn create_integer_proposal(
    project_root: &Path,
    request: &str,
    entry: &SchemaEntry,
) -> Result<Proposal, String> {
    let (file, content, original_line) = read_setting(project_root, entry)?;

    let current_value = extract_integer_value(&original_line)?;

    let requested_value = extract_requested_integer(request);

    let step = entry.step.unwrap_or(1.0).round() as i64;

    let normalized = request.to_lowercase();

    let mut new_value = if let Some(value) = requested_value {
        value
    } else if contains_any(
        &normalized,
        &["menos", "reduce", "reducir", "disminuye", "disminuir"],
    ) {
        current_value - step
    } else {
        current_value + step
    };

    if let Some(minimum) = entry.minimum {
        new_value = new_value.max(minimum.round() as i64);
    }

    if let Some(maximum) = entry.maximum {
        new_value = new_value.min(maximum.round() as i64);
    }

    let indentation = extract_indentation(&original_line);

    let new_line = format!("{indentation}{} = {};", entry.key, new_value);

    ensure_change(file, content, original_line, new_line)
}

fn create_string_proposal(
    project_root: &Path,
    request: &str,
    entry: &SchemaEntry,
) -> Result<Proposal, String> {
    let (file, content, original_line) = read_setting(project_root, entry)?;

    let new_value = extract_requested_string(request).ok_or_else(|| {
        format!(
            "Debes indicar el nuevo valor para `{}`. \
                     Ejemplo: cambia el teclado a us.",
            entry.key
        )
    })?;

    let indentation = extract_indentation(&original_line);

    let new_line = format!("{indentation}{} = \"{}\";", entry.key, new_value);

    ensure_change(file, content, original_line, new_line)
}

fn read_setting(
    project_root: &Path,
    entry: &SchemaEntry,
) -> Result<(PathBuf, String, String), String> {
    let file = PathBuf::from(&entry.file);
    let full_path = project_root.join(&file);

    let content = fs::read_to_string(&full_path)
        .map_err(|error| format!("No se pudo leer {}: {error}", full_path.display()))?;

    let original_line = content
        .lines()
        .find(|line| line.trim_start().starts_with(&format!("{} =", entry.key)))
        .ok_or_else(|| format!("No se encontró `{}` en {}.", entry.key, file.display()))?
        .to_string();

    Ok((file, content, original_line))
}

fn validate_float(entry: &SchemaEntry, value: f64) -> Result<(), String> {
    if let Some(minimum) = entry.minimum {
        if value < minimum {
            return Err(format!(
                "`{}` no puede ser menor que {}.",
                entry.key, minimum
            ));
        }
    }

    if let Some(maximum) = entry.maximum {
        if value > maximum {
            return Err(format!(
                "`{}` no puede ser mayor que {}.",
                entry.key, maximum
            ));
        }
    }

    Ok(())
}

fn validate_integer(entry: &SchemaEntry, value: i64) -> Result<(), String> {
    if let Some(minimum) = entry.minimum {
        if value < minimum.round() as i64 {
            return Err(format!(
                "`{}` no puede ser menor que {}.",
                entry.key,
                minimum.round() as i64
            ));
        }
    }

    if let Some(maximum) = entry.maximum {
        if value > maximum.round() as i64 {
            return Err(format!(
                "`{}` no puede ser mayor que {}.",
                entry.key,
                maximum.round() as i64
            ));
        }
    }

    Ok(())
}

fn ensure_change(
    file: PathBuf,
    content: String,
    old_line: String,
    new_line: String,
) -> Result<Proposal, String> {
    if old_line == new_line {
        return Err("El parámetro ya tiene el valor solicitado.".to_string());
    }

    if !content.contains(&old_line) {
        return Err("La línea original ya no existe en el archivo.".to_string());
    }

    Ok(Proposal {
        file,
        old_line,
        new_line,
    })
}

fn extract_float_value(line: &str) -> Result<f64, String> {
    extract_raw_value(line)?
        .parse::<f64>()
        .map_err(|error| format!("No se pudo interpretar el valor numérico: {error}"))
}

fn extract_integer_value(line: &str) -> Result<i64, String> {
    extract_raw_value(line)?
        .parse::<i64>()
        .map_err(|error| format!("No se pudo interpretar el valor entero: {error}"))
}

fn extract_boolean_value(line: &str) -> Result<bool, String> {
    extract_raw_value(line)?
        .parse::<bool>()
        .map_err(|error| format!("No se pudo interpretar el valor booleano: {error}"))
}

fn extract_raw_value(line: &str) -> Result<&str, String> {
    line.split_once('=')
        .map(|(_, value)| value)
        .ok_or_else(|| "La línea tiene un formato inválido.".to_string())
        .map(|value| value.trim().trim_end_matches(';').trim_matches('"'))
}

fn extract_requested_number(request: &str) -> Option<f64> {
    request
        .split(|character: char| {
            !character.is_ascii_digit() && character != '.' && character != ','
        })
        .filter(|part| !part.is_empty())
        .find_map(|part| part.replace(',', ".").parse::<f64>().ok())
}

fn extract_requested_integer(request: &str) -> Option<i64> {
    request
        .split(|character: char| !character.is_ascii_digit() && character != '-')
        .filter(|part| !part.is_empty())
        .find_map(|part| part.parse::<i64>().ok())
}

fn extract_requested_string(request: &str) -> Option<String> {
    let normalized = request.to_lowercase();

    for marker in [" a ", " en ", " como ", " valor "] {
        if let Some(position) = normalized.rfind(marker) {
            let value_start = position + marker.len();

            let value = request[value_start..]
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .trim_end_matches('.');

            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }

    None
}

fn extract_indentation(line: &str) -> String {
    line.chars()
        .take_while(|character| character.is_whitespace())
        .collect()
}

fn contains_any(text: &str, terms: &[&str]) -> bool {
    terms.iter().any(|term| text.contains(term))
}
