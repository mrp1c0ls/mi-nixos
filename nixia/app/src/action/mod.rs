mod loader;

use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::Deserialize;

use crate::propose::Proposal;

pub use loader::load_actions;

#[derive(Debug, Deserialize, Clone)]
pub struct Action {
    pub name: String,
    pub description: String,
    pub keywords: Vec<String>,
    pub module: String,
}

#[derive(Debug)]
pub struct LoadedAction {
    pub source: PathBuf,
    pub definition: Action,
}

pub fn find_action(project_root: &Path, request: &str) -> Result<Option<LoadedAction>, String> {
    let normalized = request.to_lowercase();

    let action = load_actions(project_root)?.into_iter().find(|action| {
        normalized.contains(&action.definition.name.to_lowercase())
            || action
                .definition
                .keywords
                .iter()
                .any(|keyword| normalized.contains(&keyword.to_lowercase()))
    });

    Ok(action)
}

pub fn create_import_proposal(
    project_root: &Path,
    action: &LoadedAction,
) -> Result<Option<Proposal>, String> {
    let configuration_path = project_root.join("configuration.nix");

    let content = fs::read_to_string(&configuration_path)
        .map_err(|error| format!("No se pudo leer {}: {error}", configuration_path.display()))?;

    let import_line = format!("    ./{}", action.definition.module);

    if content
        .lines()
        .any(|line| line.trim() == import_line.trim())
    {
        return Ok(None);
    }

    let marker = "    ./modules/nixia/ollama.nix";

    if !content.contains(marker) {
        return Err("No se encontró el punto de inserción en configuration.nix.".to_string());
    }

    let new_line = format!("{marker}\n{import_line}");

    Ok(Some(Proposal {
        file: PathBuf::from("configuration.nix"),
        old_line: marker.to_string(),
        new_line,
    }))
}
