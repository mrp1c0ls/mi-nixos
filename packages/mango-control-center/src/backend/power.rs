use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug)]
pub struct PowerStatus {
    pub battery_name: String,
    pub battery_percent: u32,
    pub battery_status: String,
    pub ac_connected: bool,
    pub brightness_percent: u32,
    pub brightness_device: String,
}

fn read_trimmed(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|value| value.trim().to_string())
}

fn find_battery() -> Option<PathBuf> {
    let entries = fs::read_dir("/sys/class/power_supply").ok()?;

    for entry in entries.flatten() {
        let path = entry.path();
        let supply_type = read_trimmed(&path.join("type"))?;

        if supply_type == "Battery" {
            return Some(path);
        }
    }

    None
}

fn find_ac_adapter() -> Option<PathBuf> {
    let entries = fs::read_dir("/sys/class/power_supply").ok()?;

    for entry in entries.flatten() {
        let path = entry.path();
        let supply_type = match read_trimmed(&path.join("type")) {
            Some(value) => value,
            None => continue,
        };

        if supply_type == "Mains" {
            return Some(path);
        }
    }

    None
}

fn battery_status_text(status: &str) -> String {
    match status {
        "Charging" => "Cargando",
        "Discharging" => "Descargando",
        "Full" => "Completa",
        "Not charging" => "No cargando",
        "Unknown" => "Desconocido",
        other => other,
    }
    .to_string()
}

fn read_brightness() -> Result<(String, u32), String> {
    let output = Command::new("brightnessctl")
        .arg("-m")
        .output()
        .map_err(|error| format!("No se pudo ejecutar brightnessctl: {error}"))?;

    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr).trim().to_string();

        return Err(if error.is_empty() {
            "brightnessctl terminó con error".to_string()
        } else {
            error
        });
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let mut fields = text.trim().split(',');

    let device = fields.next().unwrap_or("backlight").trim().to_string();

    let _class = fields.next();
    let _current = fields.next();

    let percent_text = fields.next().unwrap_or("0%").trim().trim_end_matches('%');

    let percent = percent_text.parse::<u32>().unwrap_or(0).min(100);

    Ok((device, percent))
}

fn run_brightness(args: &[&str]) -> Result<(), String> {
    let output = Command::new("brightnessctl")
        .args(args)
        .output()
        .map_err(|error| format!("No se pudo ejecutar brightnessctl: {error}"))?;

    if output.status.success() {
        return Ok(());
    }

    let error = String::from_utf8_lossy(&output.stderr).trim().to_string();

    Err(if error.is_empty() {
        "brightnessctl terminó con error".to_string()
    } else {
        error
    })
}

pub fn get_power_status() -> Result<PowerStatus, String> {
    let battery_path = find_battery().ok_or_else(|| "No se encontró una batería.".to_string())?;

    let battery_name = battery_path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("BAT")
        .to_string();

    let battery_percent = read_trimmed(&battery_path.join("capacity"))
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(0)
        .min(100);

    let battery_status_raw =
        read_trimmed(&battery_path.join("status")).unwrap_or_else(|| "Unknown".to_string());

    let battery_status = battery_status_text(&battery_status_raw);

    let ac_connected = find_ac_adapter()
        .and_then(|path| read_trimmed(&path.join("online")))
        .map(|value| value == "1")
        .unwrap_or(false);

    let (brightness_device, brightness_percent) = read_brightness()?;

    Ok(PowerStatus {
        battery_name,
        battery_percent,
        battery_status,
        ac_connected,
        brightness_percent,
        brightness_device,
    })
}

pub fn increase_brightness() -> Result<(), String> {
    run_brightness(&["set", "+5%"])
}

pub fn decrease_brightness() -> Result<(), String> {
    run_brightness(&["set", "5%-"])
}
