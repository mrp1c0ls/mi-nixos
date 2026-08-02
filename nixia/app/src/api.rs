use crate::models::ApiResponse;
use std::{
    env,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};

fn nixia_binary() -> PathBuf {
    if let Ok(path) = env::var("NIXIA_BIN") {
        return PathBuf::from(path);
    }

    if let Ok(home) = env::var("HOME") {
        let local_binary = PathBuf::from(home).join(".local/bin/nixia");

        if local_binary.is_file() {
            return local_binary;
        }
    }

    PathBuf::from("nixia")
}

fn project_root() -> Result<PathBuf, String> {
    if let Ok(path) = env::var("NIXIA_PROJECT_ROOT") {
        let root = PathBuf::from(path);

        if root.is_dir() {
            return Ok(root);
        }
    }

    let current_directory = env::current_dir()
        .map_err(|error| format!("No pude detectar el directorio actual: {error}"))?;

    if current_directory.join("flake.nix").is_file() {
        return Ok(current_directory);
    }

    Err(
        "No pude localizar el proyecto de Mi NixOS. \
         Ejecuta setup.sh o define NIXIA_PROJECT_ROOT."
            .to_string(),
    )
}

pub fn run_nixia_chat(message: &str) -> Result<ApiResponse, String> {
    let binary = nixia_binary();
    let root = project_root()?;

    let output = Command::new(&binary)
        .arg("api")
        .arg(message)
        .current_dir(&root)
        .env("NIXIA_PROJECT_ROOT", &root)
        .output()
        .map_err(|error| {
            format!(
                "No pude ejecutar {}: {error}",
                binary.display()
            )
        })?;

    if !output.status.success() {
        return Err(clean_error_output(&output));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);

    serde_json::from_str::<ApiResponse>(&stdout)
        .map_err(|error| format!("No pude interpretar la respuesta JSON:\n{error}"))
}

pub fn run_nixia_apply(message: &str) -> String {
    let root = match project_root() {
        Ok(root) => root,
        Err(error) => return error,
    };

    let binary = nixia_binary();

    let mut child = match Command::new(&binary)
        .arg("apply")
        .arg(message)
        .current_dir(&root)
        .env("NIXIA_PROJECT_ROOT", &root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,

        Err(error) => {
            return format!(
                "No pude ejecutar {}: {error}",
                binary.display()
            );
        }
    };

    if let Some(mut stdin) = child.stdin.take() {
        if let Err(error) = stdin.write_all(b"s\n") {
            return format!("No pude confirmar el cambio: {error}");
        }
    }

    match child.wait_with_output() {
        Ok(output) if output.status.success() => {
            "Cambio aplicado y validado correctamente.".to_string()
        }

        Ok(output) => clean_error_output(&output),

        Err(error) => format!("No pude completar el cambio: {error}"),
    }
}

fn clean_error_output(output: &std::process::Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);

    let text = if !stderr.trim().is_empty() {
        stderr.trim()
    } else {
        stdout.trim()
    };

    if text.is_empty() {
        "No pude procesar la solicitud.".to_string()
    } else {
        text.to_string()
    }
}
