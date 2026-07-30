use std::process::Command;

#[derive(Clone, Debug)]
pub struct NetworkStatus {
    pub interface: String,
    pub connection_type: String,
    pub connection_name: String,
    pub connected: bool,
    pub wifi_enabled: bool,
    pub signal: Option<u32>,
    pub security: String,
    pub ip_address: String,
    pub gateway: String,
    pub dns: String,
}

fn command_output(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("No se pudo ejecutar {program}: {error}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();

        return Err(if stderr.is_empty() {
            format!("{program} terminó con error")
        } else {
            stderr
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn run_command(program: &str, args: &[&str]) -> Result<(), String> {
    command_output(program, args).map(|_| ())
}

fn first_non_empty_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("-")
        .to_string()
}

fn active_network_device() -> Result<(String, String, String), String> {
    let output = command_output(
        "nmcli",
        &["-t", "-f", "DEVICE,TYPE,STATE,CONNECTION", "device"],
    )?;

    for line in output.lines() {
        let mut fields = line.splitn(4, ':');

        let device = fields.next().unwrap_or("").trim();
        let device_type = fields.next().unwrap_or("").trim();
        let state = fields.next().unwrap_or("").trim();
        let connection = fields.next().unwrap_or("").trim();

        let connected =
            state.eq_ignore_ascii_case("connected") || state.eq_ignore_ascii_case("conectado");

        if connected && matches!(device_type, "wifi" | "ethernet") {
            return Ok((
                device.to_string(),
                device_type.to_string(),
                connection.to_string(),
            ));
        }
    }

    Err("No se encontró una conexión de red activa.".to_string())
}

fn wifi_details(connection_name: &str) -> (Option<u32>, String) {
    let output = command_output(
        "nmcli",
        &[
            "-t",
            "-f",
            "IN-USE,SSID,SIGNAL,SECURITY",
            "device",
            "wifi",
            "list",
        ],
    )
    .unwrap_or_default();

    for line in output.lines() {
        let mut fields = line.splitn(4, ':');

        let in_use = fields.next().unwrap_or("").trim();
        let ssid = fields.next().unwrap_or("").trim();
        let signal = fields.next().unwrap_or("").trim();
        let security = fields.next().unwrap_or("").trim();

        if in_use == "*" || ssid == connection_name {
            let signal = signal.parse::<u32>().ok();

            return (
                signal,
                if security.is_empty() {
                    "Abierta".to_string()
                } else {
                    security.to_string()
                },
            );
        }
    }

    (None, "-".to_string())
}

fn device_property(device: &str, field: &str) -> String {
    command_output("nmcli", &["-g", field, "device", "show", device])
        .map(|output| first_non_empty_line(&output))
        .unwrap_or_else(|_| "-".to_string())
}

pub fn get_network_status() -> Result<NetworkStatus, String> {
    let wifi_state =
        command_output("nmcli", &["radio", "wifi"]).unwrap_or_else(|_| "disabled".to_string());

    let wifi_enabled = wifi_state.trim().eq_ignore_ascii_case("enabled")
        || wifi_state.trim().eq_ignore_ascii_case("habilitado");

    let (interface, connection_type, connection_name) = match active_network_device() {
        Ok(values) => values,

        Err(_) => {
            return Ok(NetworkStatus {
                interface: "-".to_string(),
                connection_type: "-".to_string(),
                connection_name: "Sin conexión".to_string(),
                connected: false,
                wifi_enabled,
                signal: None,
                security: "-".to_string(),
                ip_address: "-".to_string(),
                gateway: "-".to_string(),
                dns: "-".to_string(),
            });
        }
    };

    let (signal, security) = if connection_type == "wifi" {
        wifi_details(&connection_name)
    } else {
        (None, "Cableada".to_string())
    };

    let ip_address = device_property(&interface, "IP4.ADDRESS");

    let gateway = device_property(&interface, "IP4.GATEWAY");

    let dns = device_property(&interface, "IP4.DNS");

    Ok(NetworkStatus {
        interface,
        connection_type,
        connection_name,
        connected: true,
        wifi_enabled,
        signal,
        security,
        ip_address,
        gateway,
        dns,
    })
}

pub fn enable_wifi() -> Result<(), String> {
    run_command("nmcli", &["radio", "wifi", "on"])
}

pub fn disable_wifi() -> Result<(), String> {
    run_command("nmcli", &["radio", "wifi", "off"])
}

pub fn open_network_editor() -> Result<(), String> {
    Command::new("nm-connection-editor")
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("No se pudo abrir el editor de conexiones: {error}"))
}
