use crate::models::ApiResponse;
use std::{
    io::Write,
    process::{Command, Stdio},
};


pub fn run_nixia_chat(message: &str) -> Result<ApiResponse, String> {
    let output = Command::new("nixia")
        .arg("api")
        .arg(message)
        .output()
        .map_err(|error| format!("No pude ejecutar Nixia: {error}"))?;

    if !output.status.success() {
        return Err(clean_error_output(&output));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);

    serde_json::from_str::<ApiResponse>(&stdout)
        .map_err(|error| format!("No pude interpretar la respuesta JSON:\n{error}"))
}

pub fn run_nixia_apply(message: &str) -> String {
    let mut child = match Command::new("nixia")
        .arg("apply")
        .arg(message)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,

        Err(error) => {
            return format!("No pude ejecutar Nixia: {error}");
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
