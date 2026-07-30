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
                    "{program} terminó con el estado {}.",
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

pub fn run_wlr_randr(arguments: &[String]) -> Result<String, String> {
    stop_kanshi();

    let argument_refs: Vec<&str> = arguments.iter().map(String::as_str).collect();

    run_command("wlr-randr", &argument_refs)
}
