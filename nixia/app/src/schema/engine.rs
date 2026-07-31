use std::{collections::HashMap, fs, path::Path};

#[derive(Debug, Clone)]
pub struct SchemaEntry {
    pub id: String,
    pub file: String,
    pub key: String,
    pub value_type: String,
    pub description: String,
    pub aliases: Vec<String>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub default: Option<f64>,
    pub step: Option<f64>,
}

pub struct SchemaEngine {
    entries: HashMap<String, SchemaEntry>,
}

impl SchemaEngine {
    pub fn load(project_root: &Path) -> Result<Self, String> {
        let schema_dir = project_root.join("nixia/schema");
        let mut entries = HashMap::new();

        if !schema_dir.is_dir() {
            return Err(format!(
                "No existe el directorio de esquemas: {}",
                schema_dir.display()
            ));
        }

        for file in fs::read_dir(&schema_dir)
            .map_err(|error| format!("No se pudo leer {}: {error}", schema_dir.display()))?
        {
            let path = file
                .map_err(|error| format!("No se pudo leer una entrada: {error}"))?
                .path();

            if path.extension().and_then(|extension| extension.to_str()) != Some("toml") {
                continue;
            }

            let content = fs::read_to_string(&path)
                .map_err(|error| format!("No se pudo leer {}: {error}", path.display()))?;

            parse_schema(&content, &mut entries)?;
        }

        Ok(Self { entries })
    }

    pub fn find(&self, text: &str) -> Option<&SchemaEntry> {
        let normalized = text.to_lowercase();

        self.entries.values().find(|entry| {
            normalized.contains(&entry.id.to_lowercase())
                || normalized.contains(&entry.key.to_lowercase())
                || entry
                    .aliases
                    .iter()
                    .any(|alias| normalized.contains(&alias.to_lowercase()))
        })
    }
}

fn parse_schema(text: &str, entries: &mut HashMap<String, SchemaEntry>) -> Result<(), String> {
    let mut current: Option<SchemaEntry> = None;
    let mut collecting_aliases = false;
    let mut alias_buffer = String::new();

    for raw_line in text.lines() {
        let line = raw_line.trim();

        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if collecting_aliases {
            alias_buffer.push(' ');
            alias_buffer.push_str(line);

            if line.contains(']') {
                if let Some(entry) = current.as_mut() {
                    entry.aliases = parse_aliases(&alias_buffer);
                }

                alias_buffer.clear();
                collecting_aliases = false;
            }

            continue;
        }

        if line.starts_with('[') && line.ends_with(']') {
            if let Some(entry) = current.take() {
                validate_entry(&entry)?;
                entries.insert(entry.id.clone(), entry);
            }

            current = Some(SchemaEntry {
                id: line[1..line.len() - 1].trim().to_string(),
                file: String::new(),
                key: String::new(),
                value_type: String::new(),
                description: String::new(),
                aliases: Vec::new(),
                minimum: None,
                maximum: None,
                default: None,
                step: None,
            });

            continue;
        }

        let Some(entry) = current.as_mut() else {
            continue;
        };

        let Some((name, value)) = line.split_once('=') else {
            continue;
        };

        let name = name.trim();
        let value = value.trim();

        match name {
            "file" => entry.file = clean_string(value),
            "key" => entry.key = clean_string(value),
            "type" => entry.value_type = clean_string(value),
            "description" => entry.description = clean_string(value),

            "minimum" => entry.minimum = Some(parse_number(name, value)?),
            "maximum" => entry.maximum = Some(parse_number(name, value)?),
            "default" => entry.default = Some(parse_number(name, value)?),
            "step" => entry.step = Some(parse_number(name, value)?),

            "aliases" => {
                if value.contains(']') {
                    entry.aliases = parse_aliases(value);
                } else {
                    collecting_aliases = true;
                    alias_buffer.push_str(value);
                }
            }

            _ => {}
        }
    }

    if collecting_aliases {
        return Err("La lista aliases no fue cerrada con `]`.".to_string());
    }

    if let Some(entry) = current.take() {
        validate_entry(&entry)?;
        entries.insert(entry.id.clone(), entry);
    }

    Ok(())
}

fn validate_entry(entry: &SchemaEntry) -> Result<(), String> {
    if entry.file.is_empty() {
        return Err(format!("El esquema `{}` no define `file`.", entry.id));
    }

    if entry.key.is_empty() {
        return Err(format!("El esquema `{}` no define `key`.", entry.id));
    }

    if entry.value_type.is_empty() {
        return Err(format!("El esquema `{}` no define `type`.", entry.id));
    }

    Ok(())
}

fn parse_aliases(value: &str) -> Vec<String> {
    value
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(clean_string)
        .filter(|alias| !alias.is_empty())
        .collect()
}

fn clean_string(value: impl AsRef<str>) -> String {
    value.as_ref().trim().trim_matches('"').to_string()
}

fn parse_number(name: &str, value: &str) -> Result<f64, String> {
    value
        .trim()
        .parse::<f64>()
        .map_err(|error| format!("Valor inválido para `{name}`: {error}"))
}
