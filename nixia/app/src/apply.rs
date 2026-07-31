use std::{
    fs,
    io::{self, Write},
    path::Path,
    process::{Command, Stdio},
};

use crate::propose::Proposal;

pub fn apply_proposal(project_root: &Path, proposal: &Proposal) -> Result<bool, String> {
    let full_path = project_root.join(&proposal.file);

    let content = fs::read_to_string(&full_path)
        .map_err(|error| format!("No se pudo leer {}: {error}", full_path.display()))?;

    if !content.contains(&proposal.old_line) {
        return Err("El archivo cambió después de crear la propuesta.".to_string());
    }

    println!("Cambio propuesto");
    println!();
    println!("Archivo: {}", proposal.file.display());
    println!();
    println!("- {}", proposal.old_line);
    println!("+ {}", proposal.new_line);
    println!();

    print!("¿Deseas aplicar el cambio? [s/N]: ");

    io::stdout()
        .flush()
        .map_err(|error| format!("No se pudo mostrar la confirmación: {error}"))?;

    let mut answer = String::new();

    io::stdin()
        .read_line(&mut answer)
        .map_err(|error| format!("No se pudo leer la respuesta: {error}"))?;

    let confirmed = matches!(
        answer.trim().to_lowercase().as_str(),
        "s" | "si" | "sí" | "y" | "yes"
    );

    if !confirmed {
        println!();
        println!("Cambio cancelado.");
        return Ok(false);
    }

    let backup_path = full_path.with_extension("nix.nixia-backup");

    create_backup(&full_path, &backup_path)?;

    let new_content = content.replacen(&proposal.old_line, &proposal.new_line, 1);

    if new_content == content {
        return Err("No fue posible aplicar el reemplazo.".to_string());
    }

    if let Err(error) = fs::write(&full_path, new_content) {
        restore_backup(&backup_path, &full_path)?;

        return Err(format!(
            "No se pudo escribir {}: {error}",
            full_path.display()
        ));
    }

    println!();
    println!("Cambio escrito.");
    println!("Validando la configuración...");
    println!();

    let hostname = read_hostname(project_root)?;

    let validation = run_nixos_test(project_root, &hostname);

    match validation {
        Ok(()) => {
            println!();
            println!("La configuración pasó nixos-rebuild test.");

            println!(
                "Respaldo disponible en: {}",
                relative_display(project_root, &backup_path,)
            );

            Ok(true)
        }

        Err(validation_error) => {
            println!();
            println!("La validación falló. Restaurando el archivo...");

            restore_backup(&backup_path, &full_path)?;

            println!("El archivo original fue restaurado.");

            Err(format!(
                "El cambio no fue aplicado porque \
                 nixos-rebuild test falló:\n\
                 {validation_error}"
            ))
        }
    }
}

fn create_backup(source: &Path, backup: &Path) -> Result<(), String> {
    fs::copy(source, backup)
        .map_err(|error| format!("No se pudo crear el respaldo {}: {error}", backup.display()))?;

    Ok(())
}

fn restore_backup(backup: &Path, destination: &Path) -> Result<(), String> {
    fs::copy(backup, destination).map_err(|error| {
        format!(
            "No se pudo restaurar el respaldo {}: {error}",
            backup.display()
        )
    })?;

    Ok(())
}

fn read_hostname(project_root: &Path) -> Result<String, String> {
    let settings_path = project_root.join("settings/default.nix");

    let content = fs::read_to_string(&settings_path)
        .map_err(|error| format!("No se pudo leer {}: {error}", settings_path.display()))?;

    for line in content.lines() {
        let trimmed = line.trim();

        if !trimmed.starts_with("hostname") {
            continue;
        }

        let value = trimmed
            .split_once('=')
            .map(|(_, value)| value)
            .ok_or_else(|| "La línea hostname tiene un formato inválido.".to_string())?
            .trim()
            .trim_end_matches(';')
            .trim_matches('"');

        if value.is_empty() {
            return Err("El hostname está vacío.".to_string());
        }

        return Ok(value.to_string());
    }

    Err(format!(
        "No se encontró hostname en {}",
        settings_path.display()
    ))
}

fn run_nixos_test(project_root: &Path, hostname: &str) -> Result<(), String> {
    let flake_reference = format!("{}#{hostname}", project_root.display());

    let status = Command::new("sudo")
        .arg("nixos-rebuild")
        .arg("test")
        .arg("--flake")
        .arg(&flake_reference)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|error| format!("No se pudo iniciar nixos-rebuild: {error}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "nixos-rebuild terminó con el código {}",
            status
                .code()
                .map(|code| code.to_string())
                .unwrap_or_else(|| { "desconocido".to_string() })
        ))
    }
}

fn relative_display(project_root: &Path, path: &Path) -> String {
    path.strip_prefix(project_root)
        .unwrap_or(path)
        .display()
        .to_string()
}
