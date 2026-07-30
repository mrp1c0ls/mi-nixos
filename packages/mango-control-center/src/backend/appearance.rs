use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

fn command_success(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn start_awww_daemon() -> Result<(), String> {
    Command::new("awww-daemon")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| {
            format!("No se pudo iniciar awww-daemon: {error}")
        })
}

fn ensure_awww_daemon() -> Result<(), String> {
    if command_success("awww", &["query"]) {
        return Ok(());
    }

    start_awww_daemon()?;

    for _ in 0..30 {
        thread::sleep(Duration::from_millis(100));

        if command_success("awww", &["query"]) {
            return Ok(());
        }
    }

    Err(
        "awww-daemon no respondió después de iniciarlo."
            .to_string(),
    )
}

fn configuration_directory() -> Result<PathBuf, String> {
    let home = env::var("HOME")
        .map_err(|_| "No se pudo determinar HOME.".to_string())?;

    let directory = PathBuf::from(home)
        .join(".config")
        .join("mango-control-center")
        .join("wallpapers");

    fs::create_dir_all(&directory).map_err(|error| {
        format!(
            "No se pudo crear {}: {error}",
            directory.display()
        )
    })?;

    Ok(directory)
}

fn safe_output_name(output: &str) -> Result<String, String> {
    if output.is_empty() {
        return Err(
            "El nombre de la pantalla está vacío.".to_string(),
        );
    }

    if !output.chars().all(|character| {
        character.is_ascii_alphanumeric()
            || matches!(character, '-' | '_' | '.')
    }) {
        return Err(format!(
            "El nombre de salida no es válido: {output}"
        ));
    }

    Ok(output.to_string())
}

fn output_state_file(output: &str) -> Result<PathBuf, String> {
    let safe_name = safe_output_name(output)?;

    Ok(configuration_directory()?.join(safe_name))
}

fn save_wallpaper_path(
    output: &str,
    path: &Path,
) -> Result<(), String> {
    let canonical_path = fs::canonicalize(path).map_err(|error| {
        format!(
            "No se pudo resolver la ruta del fondo: {error}"
        )
    })?;

    let state_file = output_state_file(output)?;

    fs::write(
        &state_file,
        canonical_path.to_string_lossy().as_bytes(),
    )
    .map_err(|error| {
        format!(
            "El fondo se aplicó, pero no se pudo guardar \
             la preferencia de {output}: {error}"
        )
    })
}

pub fn saved_wallpaper(output: &str) -> Option<PathBuf> {
    let state_file = output_state_file(output).ok()?;

    let value = fs::read_to_string(state_file).ok()?;
    let path = PathBuf::from(value.trim());

    if path.is_file() {
        Some(path)
    } else {
        None
    }
}

pub fn apply_wallpaper_to_output(
    output: &str,
    path: &Path,
) -> Result<(), String> {
    if !path.is_file() {
        return Err(
            "El archivo seleccionado no existe.".to_string(),
        );
    }

    let output = safe_output_name(output)?;

    ensure_awww_daemon()?;

    let path_text = path.to_str().ok_or_else(|| {
        "La ruta del fondo contiene caracteres no válidos."
            .to_string()
    })?;

    let result = Command::new("awww")
        .args([
            "img",
            "--outputs",
            &output,
            "--transition-type",
            "fade",
            "--transition-duration",
            "1",
            path_text,
        ])
        .output()
        .map_err(|error| {
            format!("No se pudo ejecutar awww: {error}")
        })?;

    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr)
            .trim()
            .to_string();

        let stdout = String::from_utf8_lossy(&result.stdout)
            .trim()
            .to_string();

        return Err(if !stderr.is_empty() {
            stderr
        } else if !stdout.is_empty() {
            stdout
        } else {
            format!(
                "No se pudo aplicar el fondo en {output}."
            )
        });
    }

    save_wallpaper_path(&output, path)
}
