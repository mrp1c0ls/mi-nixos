use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub struct Proposal {
    pub file: PathBuf,
    pub old_line: String,
    pub new_line: String,
}

pub fn propose_change(project_root: &Path, request: &str) -> Result<Proposal, String> {
    let normalized = request.to_lowercase();

    if !normalized.contains("transparen") || !normalized.contains("desenfoc") {
        return Err("Por ahora Nixia solo puede cambiar la transparencia \
             de las ventanas desenfocadas."
            .to_string());
    }

    let file = PathBuf::from("settings/appearance.nix");

    let full_path = project_root.join(&file);

    let content = fs::read_to_string(&full_path)
        .map_err(|error| format!("No se pudo leer {}: {error}", full_path.display()))?;

    let original_line = content
        .lines()
        .find(|line| line.contains("unfocusedOpacity"))
        .ok_or_else(|| {
            "No se encontró unfocusedOpacity en \
             settings/appearance.nix."
                .to_string()
        })?;

    /*
     * Conservamos la línea completa, incluida su
     * indentación. Esto evita acumular espacios
     * cada vez que Nixia aplica un cambio.
     */
    let old_line = original_line.to_string();

    let current_value = extract_float_value(original_line)?;

    let new_value = (current_value - 0.09).max(0.0);

    let indentation = original_line
        .chars()
        .take_while(|character| character.is_whitespace())
        .collect::<String>();

    let new_line = format!("{indentation}unfocusedOpacity = {new_value:.2};");

    Ok(Proposal {
        file,
        old_line,
        new_line,
    })
}

fn extract_float_value(line: &str) -> Result<f64, String> {
    line.split_once('=')
        .map(|(_, value)| value)
        .ok_or_else(|| {
            "La línea de unfocusedOpacity tiene \
             un formato inválido."
                .to_string()
        })?
        .trim()
        .trim_end_matches(';')
        .parse::<f64>()
        .map_err(|error| {
            format!(
                "No se pudo interpretar el valor actual: \
                 {error}"
            )
        })
}
