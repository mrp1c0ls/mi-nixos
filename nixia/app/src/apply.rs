use std::{
    fs,
    io::{self, Write},
    path::Path,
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

    fs::copy(&full_path, &backup_path).map_err(|error| {
        format!(
            "No se pudo crear el respaldo {}: {error}",
            backup_path.display()
        )
    })?;

    let new_content = content.replacen(&proposal.old_line, &proposal.new_line, 1);

    if new_content == content {
        return Err("No fue posible aplicar el reemplazo.".to_string());
    }

    if let Err(error) = fs::write(&full_path, new_content) {
        let _ = fs::copy(&backup_path, &full_path);

        return Err(format!(
            "No se pudo escribir {}: {error}",
            full_path.display()
        ));
    }

    println!();
    println!("Cambio aplicado correctamente.");
    println!(
        "Respaldo: {}",
        backup_path
            .strip_prefix(project_root)
            .unwrap_or(&backup_path)
            .display()
    );

    Ok(true)
}
