mod app;
mod backend;
mod model;
mod ui;

use gtk::prelude::*;
use gtk::{Application, Settings};
use std::env;
use std::process::Command;

const APP_ID: &str = "mx.qidanetworks.MangoControlCenter";

fn system_prefers_dark() -> bool {
    // Respeta GTK_THEME cuando esté definido explícitamente.
    if let Ok(theme) = env::var("GTK_THEME") {
        let theme = theme.to_lowercase();

        if theme.contains("dark") {
            return true;
        }

        if theme.contains("light") {
            return false;
        }
    }

    // Consulta la preferencia estándar publicada mediante GSettings.
    if let Ok(output) = Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .output()
    {
        if output.status.success() {
            let value = String::from_utf8_lossy(&output.stdout).to_lowercase();

            if value.contains("prefer-dark") {
                return true;
            }

            if value.contains("prefer-light") {
                return false;
            }
        }
    }

    // MangoWM puede no publicar una preferencia de color.
    // En ese caso usamos oscuro para evitar el fondo blanco.
    true
}

fn apply_color_scheme() {
    if let Some(settings) = Settings::default() {
        settings.set_gtk_application_prefer_dark_theme(system_prefers_dark());
    }
}

fn main() {
    let application = Application::builder().application_id(APP_ID).build();

    application.connect_startup(|_| {
        apply_color_scheme();
    });

    application.connect_activate(ui::window::build_window);

    application.run();
}
