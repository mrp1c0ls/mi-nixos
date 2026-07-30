use crate::backend::network::{
    disable_wifi, enable_wifi, get_network_status,
    open_network_editor,
};
use gtk::prelude::*;
use gtk::{
    Align, Box as GtkBox, Button, Grid, Label, Orientation,
    ProgressBar,
};

fn value_label() -> Label {
    Label::builder()
        .label("--")
        .halign(Align::Start)
        .xalign(0.0)
        .selectable(true)
        .wrap(true)
        .build()
}

fn add_row(
    grid: &Grid,
    row: i32,
    title_text: &str,
    value: &Label,
) {
    let title = Label::builder()
        .label(title_text)
        .halign(Align::Start)
        .xalign(0.0)
        .css_classes(["heading"])
        .build();

    grid.attach(&title, 0, row, 1, 1);
    grid.attach(value, 1, row, 1, 1);
}

#[allow(clippy::too_many_arguments)]
fn refresh_network(
    state_label: &Label,
    connection_label: &Label,
    type_label: &Label,
    interface_label: &Label,
    signal_label: &Label,
    signal_bar: &ProgressBar,
    security_label: &Label,
    ip_label: &Label,
    gateway_label: &Label,
    dns_label: &Label,
    status_label: &Label,
) {
    match get_network_status() {
        Ok(network) => {
            let state = if network.connected {
                "Conectado"
            } else if network.wifi_enabled {
                "Sin conexión"
            } else {
                "Wi-Fi desactivado"
            };

            state_label.set_label(state);
            connection_label.set_label(&network.connection_name);

            let connection_type =
                match network.connection_type.as_str() {
                    "wifi" => "Wi-Fi",
                    "ethernet" => "Ethernet",
                    _ => "-",
                };

            type_label.set_label(connection_type);
            interface_label.set_label(&network.interface);

            match network.signal {
                Some(signal) => {
                    signal_label.set_label(&format!("{signal} %"));
                    signal_bar.set_fraction(
                        signal.min(100) as f64 / 100.0,
                    );
                    signal_bar.set_visible(true);
                }

                None => {
                    signal_label.set_label("-");
                    signal_bar.set_fraction(0.0);
                    signal_bar.set_visible(false);
                }
            }

            security_label.set_label(&network.security);
            ip_label.set_label(&network.ip_address);
            gateway_label.set_label(&network.gateway);
            dns_label.set_label(&network.dns);

            status_label.set_label("✓ Información de red actualizada.");
        }

        Err(error) => {
            state_label.set_label("No disponible");
            connection_label.set_label("--");
            type_label.set_label("--");
            interface_label.set_label("--");
            signal_label.set_label("--");
            signal_bar.set_fraction(0.0);
            security_label.set_label("--");
            ip_label.set_label("--");
            gateway_label.set_label("--");
            dns_label.set_label("--");

            status_label.set_label(&format!("Error: {error}"));
        }
    }
}

pub fn build_network_page() -> GtkBox {
    let page = GtkBox::builder()
        .orientation(Orientation::Vertical)
        .spacing(16)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(28)
        .margin_end(28)
        .build();

    let title = Label::builder()
        .label("Red")
        .halign(Align::Start)
        .css_classes(["title-1"])
        .build();

    let subtitle = Label::builder()
        .label("Consulta y administra la conexión de red activa.")
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .build();

    let information_title = Label::builder()
        .label("Conexión actual")
        .halign(Align::Start)
        .css_classes(["title-3"])
        .build();

    let grid = Grid::builder()
        .column_spacing(36)
        .row_spacing(10)
        .hexpand(true)
        .build();

    let state_label = value_label();
    let connection_label = value_label();
    let type_label = value_label();
    let interface_label = value_label();
    let signal_label = value_label();
    let security_label = value_label();
    let ip_label = value_label();
    let gateway_label = value_label();
    let dns_label = value_label();

    add_row(&grid, 0, "Estado", &state_label);
    add_row(&grid, 1, "Conexión", &connection_label);
    add_row(&grid, 2, "Tipo", &type_label);
    add_row(&grid, 3, "Interfaz", &interface_label);
    add_row(&grid, 4, "Señal", &signal_label);
    add_row(&grid, 5, "Seguridad", &security_label);
    add_row(&grid, 6, "Dirección IP", &ip_label);
    add_row(&grid, 7, "Puerta de enlace", &gateway_label);
    add_row(&grid, 8, "DNS", &dns_label);

    let signal_bar = ProgressBar::builder()
        .hexpand(true)
        .show_text(false)
        .build();

    let actions = GtkBox::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .build();

    let enable_button = Button::with_label("Activar Wi-Fi");
    let disable_button = Button::with_label("Desactivar Wi-Fi");
    let refresh_button = Button::with_label("Actualizar");
    let editor_button = Button::with_label("Abrir conexiones");

    enable_button.add_css_class("suggested-action");

    let status_label = Label::builder()
        .label("Listo.")
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .selectable(true)
        .build();

    {
        let state_label = state_label.clone();
        let connection_label = connection_label.clone();
        let type_label = type_label.clone();
        let interface_label = interface_label.clone();
        let signal_label = signal_label.clone();
        let signal_bar = signal_bar.clone();
        let security_label = security_label.clone();
        let ip_label = ip_label.clone();
        let gateway_label = gateway_label.clone();
        let dns_label = dns_label.clone();
        let status_label = status_label.clone();

        enable_button.connect_clicked(move |_| {
            match enable_wifi() {
                Ok(()) => {
                    refresh_network(
                        &state_label,
                        &connection_label,
                        &type_label,
                        &interface_label,
                        &signal_label,
                        &signal_bar,
                        &security_label,
                        &ip_label,
                        &gateway_label,
                        &dns_label,
                        &status_label,
                    );

                    status_label.set_label("✓ Wi-Fi activado.");
                }

                Err(error) => {
                    status_label.set_label(&format!(
                        "Error al activar Wi-Fi: {error}"
                    ));
                }
            }
        });
    }

    {
        let state_label = state_label.clone();
        let connection_label = connection_label.clone();
        let type_label = type_label.clone();
        let interface_label = interface_label.clone();
        let signal_label = signal_label.clone();
        let signal_bar = signal_bar.clone();
        let security_label = security_label.clone();
        let ip_label = ip_label.clone();
        let gateway_label = gateway_label.clone();
        let dns_label = dns_label.clone();
        let status_label = status_label.clone();

        disable_button.connect_clicked(move |_| {
            match disable_wifi() {
                Ok(()) => {
                    refresh_network(
                        &state_label,
                        &connection_label,
                        &type_label,
                        &interface_label,
                        &signal_label,
                        &signal_bar,
                        &security_label,
                        &ip_label,
                        &gateway_label,
                        &dns_label,
                        &status_label,
                    );

                    status_label.set_label("✓ Wi-Fi desactivado.");
                }

                Err(error) => {
                    status_label.set_label(&format!(
                        "Error al desactivar Wi-Fi: {error}"
                    ));
                }
            }
        });
    }

    {
        let state_label = state_label.clone();
        let connection_label = connection_label.clone();
        let type_label = type_label.clone();
        let interface_label = interface_label.clone();
        let signal_label = signal_label.clone();
        let signal_bar = signal_bar.clone();
        let security_label = security_label.clone();
        let ip_label = ip_label.clone();
        let gateway_label = gateway_label.clone();
        let dns_label = dns_label.clone();
        let status_label = status_label.clone();

        refresh_button.connect_clicked(move |_| {
            refresh_network(
                &state_label,
                &connection_label,
                &type_label,
                &interface_label,
                &signal_label,
                &signal_bar,
                &security_label,
                &ip_label,
                &gateway_label,
                &dns_label,
                &status_label,
            );
        });
    }

    {
        let status_label = status_label.clone();

        editor_button.connect_clicked(move |_| {
            match open_network_editor() {
                Ok(()) => {
                    status_label.set_label(
                        "✓ Editor de conexiones abierto.",
                    );
                }

                Err(error) => {
                    status_label.set_label(&format!("Error: {error}"));
                }
            }
        });
    }

    actions.append(&enable_button);
    actions.append(&disable_button);
    actions.append(&refresh_button);
    actions.append(&editor_button);

    page.append(&title);
    page.append(&subtitle);
    page.append(&information_title);
    page.append(&grid);
    page.append(&signal_bar);
    page.append(&actions);
    page.append(&status_label);

    refresh_network(
        &state_label,
        &connection_label,
        &type_label,
        &interface_label,
        &signal_label,
        &signal_bar,
        &security_label,
        &ip_label,
        &gateway_label,
        &dns_label,
        &status_label,
    );

    page
}
