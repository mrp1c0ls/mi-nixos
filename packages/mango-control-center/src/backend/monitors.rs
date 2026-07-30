use crate::backend::commands::{command_output, restart_kanshi, run_wlr_randr};
use crate::model::layout::Layout;
use crate::model::monitor::Monitor;
use std::cmp::Ordering;

type ParsedMode = (i32, i32, f64, bool, bool);

fn is_internal_output(name: &str) -> bool {
    name.starts_with("eDP") || name.starts_with("LVDS") || name.starts_with("DSI")
}

fn parse_mode(line: &str) -> Option<(i32, i32, f64)> {
    let trimmed = line.trim();

    if !trimmed.contains("px,") {
        return None;
    }

    let resolution = trimmed.split_whitespace().next()?;
    let mut dimensions = resolution.split('x');

    let width = dimensions.next()?.parse::<i32>().ok()?;
    let height = dimensions.next()?.parse::<i32>().ok()?;

    let refresh = trimmed
        .split("px,")
        .nth(1)?
        .split_whitespace()
        .next()?
        .parse::<f64>()
        .ok()?;

    Some((width, height, refresh))
}

fn finish_monitor(
    monitors: &mut Vec<Monitor>,
    name: &str,
    description: &str,
    modes: &[ParsedMode],
) {
    if name.is_empty() || modes.is_empty() {
        return;
    }

    let selected = modes
        .iter()
        .find(|mode| mode.4)
        .or_else(|| modes.iter().find(|mode| mode.3))
        .or_else(|| {
            modes.iter().max_by(|a, b| {
                let area_a = a.0 * a.1;
                let area_b = b.0 * b.1;

                area_a
                    .cmp(&area_b)
                    .then_with(|| a.2.partial_cmp(&b.2).unwrap_or(Ordering::Equal))
            })
        });

    let Some((width, height, _, _, _)) = selected else {
        return;
    };

    let refresh = modes
        .iter()
        .filter(|mode| mode.0 == *width && mode.1 == *height)
        .map(|mode| mode.2)
        .fold(0.0_f64, f64::max);

    monitors.push(Monitor {
        name: name.to_string(),
        description: description.to_string(),
        width: *width,
        height: *height,
        refresh,
        internal: is_internal_output(name),
    });
}

pub fn detect_monitors() -> Result<Vec<Monitor>, String> {
    let output = command_output("wlr-randr", &[])?;

    let mut monitors = Vec::new();
    let mut current_name = String::new();
    let mut current_description = String::new();
    let mut current_modes: Vec<ParsedMode> = Vec::new();

    for line in output.lines() {
        if !line.starts_with(' ') && !line.trim().is_empty() {
            finish_monitor(
                &mut monitors,
                &current_name,
                &current_description,
                &current_modes,
            );

            current_modes.clear();

            let mut header = line.splitn(2, ' ');

            current_name = header.next().unwrap_or_default().to_string();

            current_description = header
                .next()
                .unwrap_or_default()
                .trim()
                .trim_matches('"')
                .to_string();

            continue;
        }

        if let Some((width, height, refresh)) = parse_mode(line) {
            current_modes.push((
                width,
                height,
                refresh,
                line.contains("preferred"),
                line.contains("current"),
            ));
        }
    }

    finish_monitor(
        &mut monitors,
        &current_name,
        &current_description,
        &current_modes,
    );

    Ok(monitors)
}

pub fn monitor_summary(monitors: &[Monitor]) -> String {
    if monitors.is_empty() {
        return "No se detectaron monitores.".to_string();
    }

    monitors
        .iter()
        .map(|monitor| {
            format!(
                "{}: {}\n{}\n{}x{} a {:.3} Hz",
                monitor.kind_name(),
                monitor.name,
                monitor.description,
                monitor.width,
                monitor.height,
                monitor.refresh
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn monitor_pair(monitors: &[Monitor]) -> Result<(Monitor, Monitor), String> {
    let internal = monitors
        .iter()
        .find(|monitor| monitor.internal)
        .cloned()
        .ok_or_else(|| "No se encontró una pantalla interna.".to_string())?;

    let external = monitors
        .iter()
        .find(|monitor| !monitor.internal)
        .cloned()
        .ok_or_else(|| "No se encontró una pantalla externa.".to_string())?;

    Ok((internal, external))
}

fn external_left(internal: &Monitor, external: &Monitor) -> Vec<String> {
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

fn external_right(internal: &Monitor, external: &Monitor) -> Vec<String> {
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

fn internal_only(internal: &Monitor, external: &Monitor) -> Vec<String> {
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

fn external_only(internal: &Monitor, external: &Monitor) -> Vec<String> {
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

pub fn apply_layout(monitors: &[Monitor], layout: Layout) -> Result<String, String> {
    if layout == Layout::Automatic {
        return restart_kanshi();
    }

    let (internal, external) = monitor_pair(monitors)?;

    let arguments = match layout {
        Layout::Automatic => unreachable!(),
        Layout::ExternalLeft => external_left(&internal, &external),
        Layout::ExternalRight => external_right(&internal, &external),
        Layout::InternalOnly => internal_only(&internal, &external),
        Layout::ExternalOnly => external_only(&internal, &external),
    };

    run_wlr_randr(&arguments)
}
