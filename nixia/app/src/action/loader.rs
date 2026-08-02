use super::{Action, LoadedAction};
use std::{fs, path::Path};

pub fn load_actions(project_root: &Path) -> Result<Vec<LoadedAction>, String> {
    let actions_directory = project_root.join("nixia/actions");

    let entries = fs::read_dir(&actions_directory).map_err(|error| {
        format!(
            "No se pudo leer el directorio {}: {error}",
            actions_directory.display()
        )
    })?;

    let mut actions = Vec::new();

    for entry in entries {
        let entry = entry.map_err(|error| {
            format!(
                "No se pudo leer una entrada de {}: {error}",
                actions_directory.display()
            )
        })?;

        let path = entry.path();

        if path.extension().and_then(|extension| extension.to_str()) != Some("toml") {
            continue;
        }

        let content = fs::read_to_string(&path)
            .map_err(|error| format!("No se pudo leer {}: {error}", path.display()))?;

        let definition: Action = toml::from_str(&content)
            .map_err(|error| format!("No se pudo interpretar {}: {error}", path.display()))?;

        actions.push(LoadedAction {
            source: path,
            definition,
        });
    }

    actions.sort_by(|left, right| left.definition.name.cmp(&right.definition.name));

    Ok(actions)
}
