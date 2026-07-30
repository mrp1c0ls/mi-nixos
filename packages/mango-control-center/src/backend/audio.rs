use std::process::Command;

#[derive(Clone, Debug)]
pub struct AudioStatus {
    pub sink_name: String,
    pub volume_percent: u32,
    pub muted: bool,
}

fn command_output(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("No se pudo ejecutar {program}: {error}"))?;

    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr).trim().to_string();

        return Err(if error.is_empty() {
            format!("{program} terminó con error")
        } else {
            error
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn run_command(program: &str, args: &[&str]) -> Result<(), String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("No se pudo ejecutar {program}: {error}"))?;

    if output.status.success() {
        return Ok(());
    }

    let error = String::from_utf8_lossy(&output.stderr).trim().to_string();

    Err(if error.is_empty() {
        format!("{program} terminó con error")
    } else {
        error
    })
}

fn parse_volume(output: &str) -> Result<(u32, bool), String> {
    let muted = output.contains("[MUTED]");

    let value = output
        .split_whitespace()
        .find_map(|part| part.parse::<f64>().ok())
        .ok_or_else(|| format!("No se pudo interpretar el volumen: {output}"))?;

    let volume_percent = (value.clamp(0.0, 1.5) * 100.0).round() as u32;

    Ok((volume_percent, muted))
}

fn parse_default_sink(status: &str) -> String {
    let mut inside_sinks = false;

    for line in status.lines() {
        let trimmed = line.trim();

        if trimmed.contains("├─ Sinks:") || trimmed.contains("└─ Sinks:") {
            inside_sinks = true;
            continue;
        }

        if inside_sinks
            && (trimmed.contains("├─ Sources:")
                || trimmed.contains("└─ Sources:")
                || trimmed.contains("├─ Filters:")
                || trimmed.contains("└─ Filters:"))
        {
            break;
        }

        if inside_sinks && line.contains('*') {
            let after_star = line
                .split_once('*')
                .map(|(_, value)| value.trim())
                .unwrap_or(trimmed);

            let without_id = after_star
                .split_once(". ")
                .map(|(_, value)| value)
                .unwrap_or(after_star);

            return without_id
                .split("[vol:")
                .next()
                .unwrap_or(without_id)
                .trim()
                .to_string();
        }
    }

    "Salida predeterminada".to_string()
}

pub fn get_audio_status() -> Result<AudioStatus, String> {
    let volume_output = command_output("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"])?;

    let (volume_percent, muted) = parse_volume(&volume_output)?;

    let status_output = command_output("wpctl", &["status"])?;

    let sink_name = parse_default_sink(&status_output);

    Ok(AudioStatus {
        sink_name,
        volume_percent,
        muted,
    })
}

pub fn increase_volume() -> Result<(), String> {
    run_command(
        "wpctl",
        &["set-volume", "-l", "1.0", "@DEFAULT_AUDIO_SINK@", "5%+"],
    )
}

pub fn decrease_volume() -> Result<(), String> {
    run_command("wpctl", &["set-volume", "@DEFAULT_AUDIO_SINK@", "5%-"])
}

pub fn toggle_mute() -> Result<(), String> {
    run_command("wpctl", &["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"])
}
