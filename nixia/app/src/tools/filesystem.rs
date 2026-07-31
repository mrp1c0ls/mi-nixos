use std::{
    fs,
    path::{Component, Path, PathBuf},
};

const MAX_FILE_SIZE: u64 = 1024 * 1024;

#[derive(Debug)]
pub enum FileToolError {
    InvalidPath(String),
    OutsideProject(String),
    NotFound(String),
    NotAFile(String),
    NotADirectory(String),
    FileTooLarge {
        path: String,
        size: u64,
        maximum: u64,
    },
    Io(String),
}

impl std::fmt::Display for FileToolError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPath(path) => {
                write!(formatter, "Ruta inválida: {path}")
            }
            Self::OutsideProject(path) => {
                write!(formatter, "La ruta está fuera del proyecto: {path}")
            }
            Self::NotFound(path) => {
                write!(formatter, "La ruta no existe: {path}")
            }
            Self::NotAFile(path) => {
                write!(formatter, "No es un archivo: {path}")
            }
            Self::NotADirectory(path) => {
                write!(formatter, "No es un directorio: {path}")
            }
            Self::FileTooLarge {
                path,
                size,
                maximum,
            } => {
                write!(
                    formatter,
                    "El archivo {path} ocupa {size} bytes; \
                     el máximo permitido es {maximum}"
                )
            }
            Self::Io(message) => {
                write!(formatter, "Error de entrada/salida: {message}")
            }
        }
    }
}

impl std::error::Error for FileToolError {}

#[derive(Debug, Clone)]
pub struct DirectoryEntry {
    pub name: String,
    pub relative_path: PathBuf,
    pub is_directory: bool,
}

#[derive(Debug, Clone)]
pub struct FileSystemTools {
    project_root: PathBuf,
}

impl FileSystemTools {
    pub fn new(project_root: impl AsRef<Path>) -> Result<Self, FileToolError> {
        let project_root = project_root.as_ref().canonicalize().map_err(|error| {
            FileToolError::Io(format!("No se pudo resolver la raíz del proyecto: {error}"))
        })?;

        if !project_root.is_dir() {
            return Err(FileToolError::NotADirectory(
                project_root.display().to_string(),
            ));
        }

        Ok(Self { project_root })
    }

    pub fn project_root(&self) -> &Path {
        &self.project_root
    }

    pub fn read_text_file(&self, relative_path: impl AsRef<Path>) -> Result<String, FileToolError> {
        let full_path = self.resolve_existing_path(relative_path.as_ref())?;

        if !full_path.is_file() {
            return Err(FileToolError::NotAFile(full_path.display().to_string()));
        }

        let metadata = fs::metadata(&full_path).map_err(|error| {
            FileToolError::Io(format!(
                "No se pudo leer la información de {}: {error}",
                full_path.display()
            ))
        })?;

        if metadata.len() > MAX_FILE_SIZE {
            return Err(FileToolError::FileTooLarge {
                path: full_path.display().to_string(),
                size: metadata.len(),
                maximum: MAX_FILE_SIZE,
            });
        }

        fs::read_to_string(&full_path).map_err(|error| {
            FileToolError::Io(format!("No se pudo leer {}: {error}", full_path.display()))
        })
    }

    pub fn list_directory(
        &self,
        relative_path: impl AsRef<Path>,
    ) -> Result<Vec<DirectoryEntry>, FileToolError> {
        let full_path = self.resolve_existing_path(relative_path.as_ref())?;

        if !full_path.is_dir() {
            return Err(FileToolError::NotADirectory(
                full_path.display().to_string(),
            ));
        }

        let mut entries = Vec::new();

        let directory = fs::read_dir(&full_path).map_err(|error| {
            FileToolError::Io(format!(
                "No se pudo listar {}: {error}",
                full_path.display()
            ))
        })?;

        for entry_result in directory {
            let entry = entry_result.map_err(|error| {
                FileToolError::Io(format!("No se pudo leer una entrada: {error}"))
            })?;

            let path = entry.path();

            let relative_path = path
                .strip_prefix(&self.project_root)
                .map_err(|_| FileToolError::OutsideProject(path.display().to_string()))?
                .to_path_buf();

            entries.push(DirectoryEntry {
                name: entry.file_name().to_string_lossy().into_owned(),
                relative_path,
                is_directory: path.is_dir(),
            });
        }

        entries.sort_by(|left, right| {
            right
                .is_directory
                .cmp(&left.is_directory)
                .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
        });

        Ok(entries)
    }

    fn resolve_existing_path(&self, relative_path: &Path) -> Result<PathBuf, FileToolError> {
        validate_relative_path(relative_path)?;

        let joined_path = self.project_root.join(relative_path);

        if !joined_path.exists() {
            return Err(FileToolError::NotFound(joined_path.display().to_string()));
        }

        let canonical_path = joined_path.canonicalize().map_err(|error| {
            FileToolError::Io(format!(
                "No se pudo resolver {}: {error}",
                joined_path.display()
            ))
        })?;

        if !canonical_path.starts_with(&self.project_root) {
            return Err(FileToolError::OutsideProject(
                canonical_path.display().to_string(),
            ));
        }

        Ok(canonical_path)
    }
}

fn validate_relative_path(path: &Path) -> Result<(), FileToolError> {
    if path.is_absolute() {
        return Err(FileToolError::InvalidPath(path.display().to_string()));
    }

    for component in path.components() {
        match component {
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(FileToolError::InvalidPath(path.display().to_string()));
            }
            Component::CurDir | Component::Normal(_) => {}
        }
    }

    Ok(())
}
