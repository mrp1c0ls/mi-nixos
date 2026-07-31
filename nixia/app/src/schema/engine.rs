use std::{
    collections::HashMap,
    fs,
    path::Path,
};

#[derive(Debug, Clone)]
pub struct SchemaEntry {
    pub id: String,
    pub file: String,
    pub key: String,
    pub value_type: String,
    pub description: String,
    pub aliases: Vec<String>,
}

pub struct SchemaEngine {
    entries: HashMap<String, SchemaEntry>,
}

impl SchemaEngine {
    pub fn load(
        project_root: &Path,
    ) -> Result<Self, String> {
        let schema_dir =
            project_root.join("nixia/schema");

        let mut entries = HashMap::new();

        if !schema_dir.exists() {
            return Ok(Self { entries });
        }

        let files = fs::read_dir(&schema_dir)
            .map_err(|e| e.to_string())?;

        for file in files {
            let file =
                file.map_err(|e| e.to_string())?;

            let path = file.path();

            if path.extension().and_then(|s| s.to_str())
                != Some("toml")
            {
                continue;
            }

            let content =
                fs::read_to_string(&path)
                    .map_err(|e| e.to_string())?;

            parse_schema(
                &content,
                &mut entries,
            )?;
        }

        Ok(Self { entries })
    }

    pub fn find(
        &self,
        text: &str,
    ) -> Option<&SchemaEntry> {
        let text = text.to_lowercase();

        for entry in self.entries.values() {
            if text.contains(
                &entry.id.to_lowercase(),
            ) {
                return Some(entry);
            }

            for alias in &entry.aliases {
                if text.contains(
                    &alias.to_lowercase(),
                ) {
                    return Some(entry);
                }
            }
        }

        None
    }
}

fn parse_schema(
    text: &str,
    entries: &mut HashMap<String, SchemaEntry>,
) -> Result<(), String> {
    let mut current: Option<SchemaEntry> = None;

    for line in text.lines() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        if line.starts_with('[')
            && line.ends_with(']')
        {
            if let Some(entry) = current.take() {
                entries.insert(
                    entry.id.clone(),
                    entry,
                );
            }

            current = Some(SchemaEntry {
                id: line[1..line.len() - 1]
                    .to_string(),
                file: String::new(),
                key: String::new(),
                value_type: String::new(),
                description: String::new(),
                aliases: Vec::new(),
            });

            continue;
        }

        let Some(entry) = current.as_mut() else {
            continue;
        };

        if let Some(value) =
            line.strip_prefix("file =")
        {
            entry.file =
                clean(value);
        } else if let Some(value) =
            line.strip_prefix("key =")
        {
            entry.key =
                clean(value);
        } else if let Some(value) =
            line.strip_prefix("type =")
        {
            entry.value_type =
                clean(value);
        } else if let Some(value) =
            line.strip_prefix("description =")
        {
            entry.description =
                clean(value);
        } else if let Some(value) =
            line.strip_prefix("aliases =")
        {
            let value = value
                .trim()
                .trim_start_matches('[')
                .trim_end_matches(']');

            entry.aliases = value
                .split(',')
                .map(clean)
                .filter(|s| !s.is_empty())
                .collect();
        }
    }

    if let Some(entry) = current.take() {
        entries.insert(
            entry.id.clone(),
            entry,
        );
    }

    Ok(())
}

fn clean(
    text: impl AsRef<str>,
) -> String {
    text.as_ref()
        .trim()
        .trim_matches('"')
        .to_string()
}
