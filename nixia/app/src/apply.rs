use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use crate::propose::Proposal;

pub fn apply_proposal(project_root: &Path, proposal: &Proposal) -> Result<bool, String> {
    apply_proposals(project_root, std::slice::from_ref(proposal))
}

pub fn apply_proposals(project_root: &Path, proposals: &[Proposal]) -> Result<bool, String> {
    if proposals.is_empty() {
        return Err("No hay cambios para aplicar.".to_string());
    }

    validate_proposals(project_root, proposals)?;
    print_proposals(proposals);

    if !confirm_changes()? {
        println!();
        println!("Cambio cancelado.");
        return Ok(false);
    }

    let backups = create_backups(project_root, proposals)?;

    if let Err(error) = write_proposals(project_root, proposals) {
        restore_all_backups(&backups)?;
        return Err(error);
    }

    let hostname = read_hostname(project_root)?;

    println!();
    println!("Cambios escritos.");
    println!("Validando la configuración...");
    println!();

    if let Err(error) = run_nixos_rebuild(project_root, &hostname, "test") {
        println!();
        println!("La validación falló. Restaurando los archivos...");

        restore_all_backups(&backups)?;

        println!("Los archivos originales fueron restaurados.");

        return Err(format!(
            "Los cambios no fueron aplicados porque \
             nixos-rebuild test falló:\n{error}"
        ));
    }

    println!();
    println!("La configuración pasó nixos-rebuild test.");
    println!("Aplicando la configuración permanentemente...");
    println!();

    if let Err(error) = run_nixos_rebuild(project_root, &hostname, "switch") {
        println!();
        println!(
            "nixos-rebuild switch falló. \
             Restaurando los archivos originales..."
        );

        restore_all_backups(&backups)?;

        println!(
            "Los archivos fueron restaurados. \
             Reaplicando la configuración anterior..."
        );

        let rollback_result = run_nixos_rebuild(project_root, &hostname, "switch");

        return match rollback_result {
            Ok(()) => Err(format!(
                "Los cambios fueron revertidos porque \
                 nixos-rebuild switch falló:\n{error}"
            )),

            Err(rollback_error) => Err(format!(
                "El switch falló y también falló la \
                 restauración del sistema.\n\
                 Error original:\n{error}\n\n\
                 Error al restaurar:\n{rollback_error}"
            )),
        };
    }

    remove_all_backups(&backups)?;

    println!();
    println!("Cambios validados y aplicados correctamente.");
    println!("Los respaldos temporales fueron eliminados.");

    Ok(true)
}

fn validate_proposals(project_root: &Path, proposals: &[Proposal]) -> Result<(), String> {
    let grouped = group_proposals(proposals);

    for (relative_path, file_proposals) in grouped {
        let full_path = project_root.join(&relative_path);

        let mut content = fs::read_to_string(&full_path)
            .map_err(|error| format!("No se pudo leer {}: {error}", full_path.display()))?;

        for proposal in file_proposals {
            if !content.contains(&proposal.old_line) {
                return Err(format!(
                    "El archivo {} cambió después de crear la propuesta.",
                    relative_path.display()
                ));
            }

            content = content.replacen(&proposal.old_line, &proposal.new_line, 1);
        }
    }

    Ok(())
}

fn print_proposals(proposals: &[Proposal]) {
    if proposals.len() == 1 {
        println!("Cambio propuesto");
    } else {
        println!("{} cambios propuestos", proposals.len());
    }

    println!();

    for proposal in proposals {
        println!("Archivo: {}", proposal.file.display());
        println!("- {}", proposal.old_line);
        println!("+ {}", proposal.new_line);
        println!();
    }
}

fn confirm_changes() -> Result<bool, String> {
    print!("¿Deseas aplicar los cambios? [s/N]: ");

    io::stdout()
        .flush()
        .map_err(|error| format!("No se pudo mostrar la confirmación: {error}"))?;

    let mut answer = String::new();

    io::stdin()
        .read_line(&mut answer)
        .map_err(|error| format!("No se pudo leer la respuesta: {error}"))?;

    Ok(matches!(
        answer.trim().to_lowercase().as_str(),
        "s" | "si" | "sí" | "y" | "yes"
    ))
}

fn create_backups(
    project_root: &Path,
    proposals: &[Proposal],
) -> Result<Vec<(PathBuf, PathBuf)>, String> {
    let grouped = group_proposals(proposals);
    let mut backups = Vec::new();

    for relative_path in grouped.keys() {
        let full_path = project_root.join(relative_path);

        let backup_path = full_path.with_extension("nix.nixia-backup");

        if let Err(error) = create_backup(&full_path, &backup_path) {
            let _ = remove_all_backups(&backups);
            return Err(error);
        }

        backups.push((full_path, backup_path));
    }

    Ok(backups)
}

fn write_proposals(project_root: &Path, proposals: &[Proposal]) -> Result<(), String> {
    let grouped = group_proposals(proposals);

    for (relative_path, file_proposals) in grouped {
        let full_path = project_root.join(&relative_path);

        let mut content = fs::read_to_string(&full_path)
            .map_err(|error| format!("No se pudo leer {}: {error}", full_path.display()))?;

        for proposal in file_proposals {
            let new_content = content.replacen(&proposal.old_line, &proposal.new_line, 1);

            if new_content == content {
                return Err(format!(
                    "No fue posible aplicar el cambio en {}.",
                    relative_path.display()
                ));
            }

            content = new_content;
        }

        fs::write(&full_path, content)
            .map_err(|error| format!("No se pudo escribir {}: {error}", full_path.display()))?;
    }

    Ok(())
}

fn group_proposals(proposals: &[Proposal]) -> BTreeMap<PathBuf, Vec<&Proposal>> {
    let mut grouped: BTreeMap<PathBuf, Vec<&Proposal>> = BTreeMap::new();

    for proposal in proposals {
        grouped
            .entry(proposal.file.clone())
            .or_default()
            .push(proposal);
    }

    grouped
}

fn create_backup(source: &Path, backup: &Path) -> Result<(), String> {
    fs::copy(source, backup)
        .map_err(|error| format!("No se pudo crear el respaldo {}: {error}", backup.display()))?;

    Ok(())
}

fn restore_all_backups(backups: &[(PathBuf, PathBuf)]) -> Result<(), String> {
    let mut errors = Vec::new();

    for (destination, backup) in backups {
        if let Err(error) = restore_backup(backup, destination) {
            errors.push(error);
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

fn remove_all_backups(backups: &[(PathBuf, PathBuf)]) -> Result<(), String> {
    let mut errors = Vec::new();

    for (_, backup) in backups {
        if let Err(error) = remove_backup(backup) {
            errors.push(error);
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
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

fn remove_backup(backup: &Path) -> Result<(), String> {
    if !backup.exists() {
        return Ok(());
    }

    fs::remove_file(backup).map_err(|error| {
        format!(
            "No se pudo eliminar el respaldo {}: {error}",
            backup.display()
        )
    })
}

fn read_hostname(project_root: &Path) -> Result<String, String> {
    let candidates = [
        "settings/local.nix",
        "settings/default.nix",
        "settings/local.example.nix",
    ];

    for relative_path in candidates {
        let settings_path = project_root.join(relative_path);

        if !settings_path.is_file() {
            continue;
        }

        let content = fs::read_to_string(&settings_path)
            .map_err(|error| format!("No se pudo leer {}: {error}", settings_path.display()))?;

        for line in content.lines() {
            let trimmed = line.trim();

            if !trimmed.starts_with("hostname") {
                continue;
            }

            let raw_value = trimmed
                .split_once('=')
                .map(|(_, value)| value.trim().trim_end_matches(';'))
                .ok_or_else(|| {
                    format!(
                        "La línea hostname tiene un formato inválido en {}.",
                        settings_path.display()
                    )
                })?;

            if !raw_value.starts_with('"') || !raw_value.ends_with('"') {
                continue;
            }

            let hostname = raw_value.trim_matches('"').trim();

            if hostname.is_empty() {
                return Err(format!(
                    "El hostname está vacío en {}.",
                    settings_path.display()
                ));
            }

            return Ok(hostname.to_string());
        }
    }

    Err("No se encontró un hostname literal válido en \
         settings/local.nix, settings/default.nix ni \
         settings/local.example.nix."
        .to_string())
}

fn run_nixos_rebuild(project_root: &Path, hostname: &str, action: &str) -> Result<(), String> {
    let flake_reference = format!("{}#{hostname}", project_root.display());

    let status = Command::new("/run/wrappers/bin/pkexec")
        .arg("/run/current-system/sw/bin/nixos-rebuild")
        .arg(action)
        .arg("--flake")
        .arg(&flake_reference)
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|error| {
            format!(
                "No se pudo iniciar nixos-rebuild \
                 {action} mediante Polkit: {error}"
            )
        })?;

    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "nixos-rebuild {action} terminó con el código {}",
            status
                .code()
                .map(|code| code.to_string())
                .unwrap_or_else(|| "desconocido".to_string())
        ))
    }
}
