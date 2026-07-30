use std::process::{Command, Stdio};

fn command_output(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| {
            format!("No se pudo ejecutar {program}: {error}")
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr)
            .trim()
            .to_string();

        return Err(if stderr.is_empty() {
            format!("{program} terminó con error")
        } else {
            stderr
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn strip_ansi(text: &str) -> String {
    let mut result = String::new();
    let mut characters = text.chars().peekable();

    while let Some(character) = characters.next() {
        if character == '\u{1b}' && characters.peek() == Some(&'[') {
            characters.next();

            for next_character in characters.by_ref() {
                if next_character.is_ascii_alphabetic() {
                    break;
                }
            }

            continue;
        }

        result.push(character);
    }

    result
}

fn spawn_terminal(command: &str) -> Result<(), String> {
    Command::new("ghostty")
        .args([
            "-e",
            "bash",
            "-lc",
            command,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| {
            format!("No se pudo abrir Ghostty: {error}")
        })
}

pub fn get_fastfetch_output() -> Result<String, String> {
    let output = command_output(
        "fastfetch",
        &["--logo", "none"],
    )?;

    let clean_output = strip_ansi(&output);

    if clean_output.trim().is_empty() {
        return Err(
            "Fastfetch no devolvió información.".to_string(),
        );
    }

    Ok(clean_output.trim().to_string())
}

pub fn open_fastfetch() -> Result<(), String> {
    spawn_terminal(
        "fastfetch; printf '\\nPresiona Enter para cerrar...'; read",
    )
}

pub fn open_mango_command() -> Result<(), String> {
    spawn_terminal(
        "printf 'MangoWM Command — mmsg\\n\\n'; \
         mmsg --help 2>&1 || mmsg -h 2>&1; \
         printf '\\nPresiona Enter para cerrar...'; read",
    )
}
