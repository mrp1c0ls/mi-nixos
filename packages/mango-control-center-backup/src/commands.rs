use crate::model::Monitor;
use std::process::Command;

pub fn command_output(program: &str, arguments: &[&str]) -> Result<String, String> {
    match Command::new(program).args(arguments).output() {
        Ok(output) if output.status.success() => {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        }

        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();

            if stderr.is_empty() {
                Err(format!(
                    "{program} terminó con el código {}.",
                    output.status
                ))
            } else {
                Err(stderr)
            }
        }

        Err(error) => Err(format!("No fue posible ejecutar {program}: {error}")),
    }
}

pub fn run_command(program: &str, arguments: &[&str]) -> Result<String, String> {
    let output = command_output(program, arguments)?;

    if output.trim().is_empty() {
        Ok("Configuración aplicada correctamente.".to_string())
    } else {
        Ok(output.trim().to_string())
    }
}

pub fn stop_kanshi() {
    let _ = run_command("systemctl", &["--user", "stop", "kanshi.service"]);
}

pub fn restart_kanshi() -> Result<String, String> {
    run_command("systemctl", &["--user", "restart", "kanshi.service"])
}

pub fn apply_layout(arguments: &[String]) -> Result<String, String> {
    stop_kanshi();

    let argument_refs: Vec<&str> = arguments.iter().map(String::as_str).collect();

    run_command("wlr-randr", &argument_refs)
}

pub fn external_left(internal: &Monitor, external: &Monitor) -> Vec<String> {
    vec![
        "--output".into(),
        external.name.clone(),
        "--on".into(),
        "--mode".into(),
        external.mode_string(),
        "--pos".into(),
        "0,0".into(),
        "--output".into(),
        internal.name.clone(),
        "--on".into(),
        "--mode".into(),
        internal.mode_string(),
        "--pos".into(),
        format!("{},0", external.width),
    ]
}

pub fn external_right(internal: &Monitor, external: &Monitor) -> Vec<String> {
    vec![
        "--output".into(),
        internal.name.clone(),
        "--on".into(),
        "--mode".into(),
        internal.mode_string(),
        "--pos".into(),
        "0,0".into(),
        "--output".into(),
        external.name.clone(),
        "--on".into(),
        "--mode".into(),
        external.mode_string(),
        "--pos".into(),
        format!("{},0", internal.width),
    ]
}

pub fn internal_only(internal: &Monitor, external: &Monitor) -> Vec<String> {
    vec![
        "--output".into(),
        internal.name.clone(),
        "--on".into(),
        "--mode".into(),
        internal.mode_string(),
        "--pos".into(),
        "0,0".into(),
        "--output".into(),
        external.name.clone(),
        "--off".into(),
    ]
}

pub fn external_only(internal: &Monitor, external: &Monitor) -> Vec<String> {
    vec![
        "--output".into(),
        external.name.clone(),
        "--on".into(),
        "--mode".into(),
        external.mode_string(),
        "--pos".into(),
        "0,0".into(),
        "--output".into(),
        internal.name.clone(),
        "--off".into(),
    ]
}
