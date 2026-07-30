use std::collections::HashSet;
use std::io::Write;
use std::process::{Command, Stdio};

#[derive(Clone, Debug)]
pub struct BluetoothDevice {
    pub address: String,
    pub name: String,
    pub paired: bool,
    pub connected: bool,
}

#[derive(Clone, Debug)]
pub struct BluetoothStatus {
    pub adapter_name: String,
    pub powered: bool,
    pub blocked: bool,
    pub discovering: bool,
    pub devices: Vec<BluetoothDevice>,
}

fn command_output(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("No se pudo ejecutar {program}: {error}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();

        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();

        return Err(if !stderr.is_empty() {
            stderr
        } else if !stdout.is_empty() {
            stdout
        } else {
            format!("{program} terminó con error")
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn run_bluetooth_script(commands: &[String], timeout_seconds: u32) -> Result<String, String> {
    let mut child = Command::new("bluetoothctl")
        .arg("--timeout")
        .arg(timeout_seconds.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("No se pudo ejecutar bluetoothctl: {error}"))?;

    {
        let stdin = child
            .stdin
            .as_mut()
            .ok_or_else(|| "No se pudo abrir la entrada de bluetoothctl".to_string())?;

        for command in commands {
            writeln!(stdin, "{command}")
                .map_err(|error| format!("No se pudo enviar el comando Bluetooth: {error}"))?;
        }

        writeln!(stdin, "quit")
            .map_err(|error| format!("No se pudo cerrar bluetoothctl: {error}"))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|error| format!("Error esperando a bluetoothctl: {error}"))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();

    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    let combined = format!("{stdout}\n{stderr}");

    if !output.status.success() {
        return Err(combined.trim().to_string());
    }

    if combined.contains("Failed to pair")
        || combined.contains("AuthenticationFailed")
        || combined.contains("AuthenticationCanceled")
        || combined.contains("org.bluez.Error")
    {
        return Err(combined.trim().to_string());
    }

    Ok(combined.trim().to_string())
}

fn parse_devices(output: &str) -> Vec<(String, String)> {
    output
        .lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("Device ")?;
            let mut parts = rest.splitn(2, ' ');

            let address = parts.next()?.trim();
            let name = parts.next()?.trim();

            if address.is_empty() || name.is_empty() {
                return None;
            }

            Some((address.to_string(), name.to_string()))
        })
        .collect()
}

fn device_addresses(output: &str) -> HashSet<String> {
    parse_devices(output)
        .into_iter()
        .map(|(address, _)| address)
        .collect()
}

pub fn get_bluetooth_status() -> Result<BluetoothStatus, String> {
    let controller = command_output("bluetoothctl", &["show"])?;

    let adapter_name = controller
        .lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix("Name:")
                .map(str::trim)
                .map(str::to_string)
        })
        .unwrap_or_else(|| "Adaptador Bluetooth".to_string());

    let powered = controller.lines().any(|line| line.trim() == "Powered: yes");

    let blocked = controller.lines().any(|line| {
        line.trim()
            .strip_prefix("PowerState:")
            .is_some_and(|state| state.trim().contains("blocked"))
    });

    let discovering = controller
        .lines()
        .any(|line| line.trim() == "Discovering: yes");

    let all_output = command_output("bluetoothctl", &["devices"]).unwrap_or_default();

    let paired_output = command_output("bluetoothctl", &["devices", "Paired"]).unwrap_or_default();

    let connected_output =
        command_output("bluetoothctl", &["devices", "Connected"]).unwrap_or_default();

    let paired_addresses = device_addresses(&paired_output);
    let connected_addresses = device_addresses(&connected_output);

    let mut devices: Vec<BluetoothDevice> = parse_devices(&all_output)
        .into_iter()
        .map(|(address, name)| BluetoothDevice {
            paired: paired_addresses.contains(&address),
            connected: connected_addresses.contains(&address),
            address,
            name,
        })
        .collect();

    for (address, name) in parse_devices(&connected_output) {
        if !devices.iter().any(|device| device.address == address) {
            devices.push(BluetoothDevice {
                address,
                name,
                paired: true,
                connected: true,
            });
        }
    }

    devices.sort_by(|left, right| {
        right
            .connected
            .cmp(&left.connected)
            .then_with(|| right.paired.cmp(&left.paired))
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });

    Ok(BluetoothStatus {
        adapter_name,
        powered,
        blocked,
        discovering,
        devices,
    })
}

pub fn power_on() -> Result<(), String> {
    let _ = Command::new("rfkill")
        .args(["unblock", "bluetooth"])
        .status();

    run_bluetooth_script(
        &[
            "power on".to_string(),
            "agent on".to_string(),
            "default-agent".to_string(),
        ],
        10,
    )
    .map(|_| ())
}

pub fn power_off() -> Result<(), String> {
    run_bluetooth_script(&["power off".to_string()], 10).map(|_| ())
}

pub fn start_scan() -> Result<(), String> {
    Command::new("bluetoothctl")
        .args(["--timeout", "20", "scan", "on"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("No se pudo iniciar la búsqueda Bluetooth: {error}"))
}

pub fn stop_scan() -> Result<(), String> {
    run_bluetooth_script(&["scan off".to_string()], 5).map(|_| ())
}

pub fn pair_and_connect(address: &str) -> Result<(), String> {
    let output = run_bluetooth_script(
        &[
            "power on".to_string(),
            "agent on".to_string(),
            "default-agent".to_string(),
            format!("pair {address}"),
        ],
        40,
    )?;

    if output.contains("Pairing successful")
        || output.contains("Connection successful")
        || output.contains("AlreadyExists")
        || output.contains("Already Connected")
    {
        return Ok(());
    }

    Err(format!(
        "Bluetooth no confirmó el emparejamiento:\n{output}"
    ))
}

pub fn connect_device(address: &str) -> Result<(), String> {
    run_bluetooth_script(
        &[
            "agent on".to_string(),
            "default-agent".to_string(),
            format!("connect {address}"),
        ],
        20,
    )
    .map(|_| ())
}

pub fn disconnect_device(address: &str) -> Result<(), String> {
    run_bluetooth_script(&[format!("disconnect {address}")], 15).map(|_| ())
}

pub fn remove_device(address: &str) -> Result<(), String> {
    run_bluetooth_script(&[format!("remove {address}")], 15).map(|_| ())
}

pub fn open_blueman() -> Result<(), String> {
    Command::new("blueman-manager")
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("No se pudo abrir Blueman: {error}"))
}
