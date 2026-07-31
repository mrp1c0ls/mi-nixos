use std::{
    fs,
    path::{Path, PathBuf},
};

const MAX_FILE_SIZE: u64 = 1024 * 1024;

#[derive(Debug, Clone)]
pub struct SearchMatch {
    pub relative_path: PathBuf,
    pub line_number: usize,
    pub line: String,
}

#[derive(Debug, Clone)]
pub struct SearchTools {
    project_root: PathBuf,
}

impl SearchTools {
    pub fn new(project_root: impl AsRef<Path>) -> Result<Self, String> {
        let project_root = project_root
            .as_ref()
            .canonicalize()
            .map_err(|error| format!("No se pudo resolver la raíz del proyecto: {error}"))?;

        if !project_root.is_dir() {
            return Err(format!(
                "La raíz no es un directorio: {}",
                project_root.display()
            ));
        }

        Ok(Self { project_root })
    }

    pub fn search(&self, query: &str) -> Result<Vec<SearchMatch>, String> {
        let query = query.trim();

        if query.is_empty() {
            return Err("El texto de búsqueda está vacío.".to_string());
        }

        let mut matches = Vec::new();

        self.search_directory(&self.project_root, &query.to_lowercase(), &mut matches)?;

        Ok(matches)
    }

    fn search_directory(
        &self,
        directory: &Path,
        query: &str,
        matches: &mut Vec<SearchMatch>,
    ) -> Result<(), String> {
        let entries = fs::read_dir(directory)
            .map_err(|error| format!("No se pudo leer {}: {error}", directory.display()))?;

        for entry_result in entries {
            let entry =
                entry_result.map_err(|error| format!("No se pudo leer una entrada: {error}"))?;

            let path = entry.path();

            if self.should_ignore(&path) {
                continue;
            }

            if path.is_dir() {
                self.search_directory(&path, query, matches)?;

                continue;
            }

            if !path.is_file() || !self.is_supported_text_file(&path) {
                continue;
            }

            self.search_file(&path, query, matches)?;
        }

        Ok(())
    }

    fn search_file(
        &self,
        path: &Path,
        query: &str,
        matches: &mut Vec<SearchMatch>,
    ) -> Result<(), String> {
        let metadata = fs::metadata(path).map_err(|error| {
            format!(
                "No se pudo leer la información de {}: {error}",
                path.display()
            )
        })?;

        if metadata.len() > MAX_FILE_SIZE {
            return Ok(());
        }

        let content = match fs::read_to_string(path) {
            Ok(content) => content,
            Err(_) => return Ok(()),
        };

        let relative_path = path
            .strip_prefix(&self.project_root)
            .map_err(|_| format!("La ruta salió del proyecto: {}", path.display()))?
            .to_path_buf();

        for (index, line) in content.lines().enumerate() {
            if line.to_lowercase().contains(query) {
                matches.push(SearchMatch {
                    relative_path: relative_path.clone(),
                    line_number: index + 1,
                    line: line.trim().to_string(),
                });
            }
        }

        Ok(())
    }

    fn should_ignore(&self, path: &Path) -> bool {
        if path.components().any(|component| {
            matches!(
                component.as_os_str().to_str(),
                Some(".git") | Some("target") | Some("node_modules")
            )
        }) {
            return true;
        }

        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_lowercase();

        if file_name == "bak.txt"
            || file_name.ends_with(".bak")
            || file_name.ends_with(".old")
            || file_name.ends_with('~')
        {
            return true;
        }

        path.components().any(|component| {
            component
                .as_os_str()
                .to_str()
                .map(|name| {
                    let name = name.to_lowercase();

                    name == "backup"
                        || name == "backups"
                        || name.ends_with("-backup")
                        || name.ends_with("_backup")
                })
                .unwrap_or(false)
        })
    }

    fn is_supported_text_file(&self, path: &Path) -> bool {
        matches!(
            path.extension().and_then(|extension| extension.to_str()),
            Some(
                "nix"
                    | "rs"
                    | "toml"
                    | "json"
                    | "jsonc"
                    | "css"
                    | "md"
                    | "txt"
                    | "sh"
                    | "yml"
                    | "yaml"
            )
        )
    }
}
