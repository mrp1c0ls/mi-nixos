use crate::models::{ApiResponse, ChatResponse};
use std::{
    io::Write,
    process::{Command, Stdio},
};

pub fn run_nixia_chat(message: &str) -> ChatResponse {
    let output = Command::new("nixia").arg("api").arg(message).output();

    match output {
        Ok(output) if output.status.success() => {
            let stdout = String::from_utf8_lossy(&output.stdout);

            match serde_json::from_str::<ApiResponse>(&stdout) {
                Ok(response) => {
                    let mut text = format!("{}\n\n{}", response.title, response.description);

                    if !response.changes.is_empty() {
                        text.push_str("\n\nCambios:");

                        for change in &response.changes {
                            text.push_str(&format!("\n- {change}"));
                        }
                    }

                    let status = match response.status.as_str() {
                        "proposal" => "Pendiente de aplicar",
                        "integrated" => "Ya está integrado",
                        other => other,
                    };

                    text.push_str(&format!("\n\nEstado: {status}"));

                    ChatResponse {
                        text,
                        can_apply: response.can_apply,
                    }
                }

                Err(error) => ChatResponse {
                    text: format!("No pude interpretar la respuesta JSON:\n{error}"),
                    can_apply: false,
                },
            }
        }

        Ok(output) => ChatResponse {
            text: clean_error_output(&output),
            can_apply: false,
        },

        Err(error) => ChatResponse {
            text: format!("No pude ejecutar Nixia: {error}"),
            can_apply: false,
        },
    }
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
        let _ = stdin.write_all(b"s\n");
    }

    match child.wait_with_output() {
        Ok(output) if output.status.success() => {
            "Cambio aplicado y validado correctamente.".to_string()
        }

        Ok(output) => clean_error_output(&output),

        Err(error) => {
            format!("No pude completar el cambio: {error}")
        }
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
