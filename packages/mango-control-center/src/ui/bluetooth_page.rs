use crate::backend::bluetooth::{
    BluetoothDevice, connect_device, disconnect_device, get_bluetooth_status, open_blueman,
    pair_and_connect, power_off, power_on, remove_device, start_scan, stop_scan,
};
use gtk::glib;
use gtk::prelude::*;
use gtk::{Align, Box as GtkBox, Button, Label, ListBox, ListBoxRow, Orientation, SelectionMode};
use std::time::Duration;

const SCAN_DURATION_SECONDS: u64 = 20;

fn clear_list(list: &ListBox) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
}

fn refresh_bluetooth(
    adapter_label: &Label,
    power_label: &Label,
    devices_list: &ListBox,
    status_label: &Label,
) {
    match get_bluetooth_status() {
        Ok(status) => {
            adapter_label.set_label(&status.adapter_name);

            let power_text = if status.blocked {
                "Apagado y bloqueado"
            } else if status.discovering {
                "Buscando dispositivos…"
            } else if status.powered {
                "Encendido"
            } else {
                "Apagado"
            };

            power_label.set_label(power_text);
            clear_list(devices_list);

            if status.devices.is_empty() {
                let empty_label = Label::builder()
                    .label("No se encontraron dispositivos.")
                    .halign(Align::Start)
                    .xalign(0.0)
                    .margin_top(12)
                    .margin_bottom(12)
                    .margin_start(12)
                    .margin_end(12)
                    .build();

                devices_list.append(&empty_label);
            } else {
                for device in status.devices {
                    append_device_row(
                        devices_list,
                        &device,
                        adapter_label,
                        power_label,
                        status_label,
                    );
                }
            }

            status_label.set_label("✓ Bluetooth actualizado.");
        }

        Err(error) => {
            adapter_label.set_label("No disponible");
            power_label.set_label("--");

            clear_list(devices_list);

            status_label.set_label(&format!("Error: {error}"));
        }
    }
}

fn append_device_row(
    list: &ListBox,
    device: &BluetoothDevice,
    adapter_label: &Label,
    power_label: &Label,
    status_label: &Label,
) {
    let row = ListBoxRow::new();

    let content = GtkBox::builder()
        .orientation(Orientation::Horizontal)
        .spacing(12)
        .margin_top(10)
        .margin_bottom(10)
        .margin_start(12)
        .margin_end(12)
        .build();

    let details = GtkBox::builder()
        .orientation(Orientation::Vertical)
        .spacing(3)
        .hexpand(true)
        .build();

    let name_label = Label::builder()
        .label(&device.name)
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .build();

    let state_text = if device.connected {
        "Conectado"
    } else if device.paired {
        "Emparejado"
    } else {
        "Disponible"
    };

    let state_label = Label::builder()
        .label(format!("{} · {}", device.address, state_text))
        .halign(Align::Start)
        .xalign(0.0)
        .css_classes(["dim-label"])
        .build();

    let action_text = if device.connected {
        "Desconectar"
    } else if device.paired {
        "Conectar"
    } else {
        "Emparejar"
    };

    let action_button = Button::with_label(action_text);
    let remove_button = Button::with_label("Olvidar");

    remove_button.set_visible(device.paired);

    details.append(&name_label);
    details.append(&state_label);

    content.append(&details);
    content.append(&action_button);
    content.append(&remove_button);

    row.set_child(Some(&content));
    row.set_selectable(false);
    row.set_activatable(false);

    {
        let address = device.address.clone();
        let connected = device.connected;
        let paired = device.paired;

        let adapter_label = adapter_label.clone();
        let power_label = power_label.clone();
        let devices_list = list.clone();
        let status_label = status_label.clone();

        action_button.connect_clicked(move |button| {
            button.set_sensitive(false);

            if connected {
                status_label.set_label("Desconectando dispositivo…");
            } else if paired {
                status_label.set_label("Conectando dispositivo…");
            } else {
                status_label.set_label("Emparejando y conectando…");
            }

            let result = if connected {
                disconnect_device(&address)
            } else if paired {
                connect_device(&address)
            } else {
                pair_and_connect(&address)
            };

            match result {
                Ok(()) => {
                    refresh_bluetooth(&adapter_label, &power_label, &devices_list, &status_label);
                }

                Err(error) => {
                    status_label.set_label(&format!(
                        "Error: {error}. Para dispositivos que soliciten \
                         PIN o confirmación, usa Abrir Blueman."
                    ));

                    button.set_sensitive(true);
                }
            }
        });
    }

    {
        let address = device.address.clone();

        let adapter_label = adapter_label.clone();
        let power_label = power_label.clone();
        let devices_list = list.clone();
        let status_label = status_label.clone();

        remove_button.connect_clicked(move |button| {
            button.set_sensitive(false);
            status_label.set_label("Eliminando dispositivo…");

            match remove_device(&address) {
                Ok(()) => {
                    refresh_bluetooth(&adapter_label, &power_label, &devices_list, &status_label);
                }

                Err(error) => {
                    status_label.set_label(&format!("Error: {error}"));
                    button.set_sensitive(true);
                }
            }
        });
    }

    list.append(&row);
}

pub fn build_bluetooth_page() -> GtkBox {
    let page = GtkBox::builder()
        .orientation(Orientation::Vertical)
        .spacing(16)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(28)
        .margin_end(28)
        .build();

    let title = Label::builder()
        .label("Bluetooth")
        .halign(Align::Start)
        .css_classes(["title-1"])
        .build();

    let subtitle = Label::builder()
        .label("Busca, empareja, conecta y administra dispositivos Bluetooth.")
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .build();

    let adapter_title = Label::builder()
        .label("Adaptador")
        .halign(Align::Start)
        .css_classes(["title-3"])
        .build();

    let adapter_label = Label::builder()
        .label("Detectando…")
        .halign(Align::Start)
        .xalign(0.0)
        .build();

    let power_label = Label::builder()
        .label("--")
        .halign(Align::Start)
        .xalign(0.0)
        .build();

    let actions = GtkBox::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .build();

    let enable_button = Button::with_label("Activar");
    let disable_button = Button::with_label("Desactivar");
    let scan_button = Button::with_label("Buscar dispositivos");
    let refresh_button = Button::with_label("Actualizar");
    let blueman_button = Button::with_label("Abrir Blueman");

    enable_button.add_css_class("suggested-action");

    let devices_title = Label::builder()
        .label("Dispositivos")
        .halign(Align::Start)
        .css_classes(["title-3"])
        .build();

    let devices_list = ListBox::builder()
        .selection_mode(SelectionMode::None)
        .build();

    devices_list.add_css_class("boxed-list");

    let status_label = Label::builder()
        .label("Listo.")
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .selectable(true)
        .build();

    {
        let adapter_label = adapter_label.clone();
        let power_label = power_label.clone();
        let devices_list = devices_list.clone();
        let status_label = status_label.clone();

        enable_button.connect_clicked(move |_| match power_on() {
            Ok(()) => {
                refresh_bluetooth(&adapter_label, &power_label, &devices_list, &status_label);

                status_label.set_label("✓ Bluetooth activado.");
            }

            Err(error) => {
                status_label.set_label(&format!("Error al activar Bluetooth: {error}"));
            }
        });
    }

    {
        let adapter_label = adapter_label.clone();
        let power_label = power_label.clone();
        let devices_list = devices_list.clone();
        let status_label = status_label.clone();

        disable_button.connect_clicked(move |_| match power_off() {
            Ok(()) => {
                refresh_bluetooth(&adapter_label, &power_label, &devices_list, &status_label);

                status_label.set_label("✓ Bluetooth desactivado.");
            }

            Err(error) => {
                status_label.set_label(&format!("Error al desactivar Bluetooth: {error}"));
            }
        });
    }

    {
        let adapter_label = adapter_label.clone();
        let power_label = power_label.clone();
        let devices_list = devices_list.clone();
        let status_label = status_label.clone();

        scan_button.connect_clicked(move |button| {
            if let Err(error) = power_on() {
                status_label.set_label(&format!("No se pudo activar Bluetooth: {error}"));
                return;
            }

            match start_scan() {
                Ok(()) => {
                    button.set_sensitive(false);
                    button.set_label("Buscando…");

                    power_label.set_label("Buscando dispositivos…");

                    status_label.set_label(
                        "Pon el dispositivo en modo de emparejamiento. \
                         La búsqueda durará 20 segundos.",
                    );

                    let adapter_label = adapter_label.clone();
                    let power_label = power_label.clone();
                    let devices_list = devices_list.clone();
                    let status_label = status_label.clone();
                    let scan_button = button.clone();

                    glib::timeout_add_local_once(
                        Duration::from_secs(SCAN_DURATION_SECONDS),
                        move || {
                            let _ = stop_scan();

                            scan_button.set_sensitive(true);
                            scan_button.set_label("Buscar dispositivos");

                            refresh_bluetooth(
                                &adapter_label,
                                &power_label,
                                &devices_list,
                                &status_label,
                            );

                            status_label.set_label(
                                "✓ Búsqueda terminada. Pulsa Emparejar \
                                 junto al dispositivo deseado.",
                            );
                        },
                    );
                }

                Err(error) => {
                    button.set_sensitive(true);
                    button.set_label("Buscar dispositivos");

                    status_label.set_label(&format!("Error al iniciar la búsqueda: {error}"));
                }
            }
        });
    }

    {
        let adapter_label = adapter_label.clone();
        let power_label = power_label.clone();
        let devices_list = devices_list.clone();
        let status_label = status_label.clone();

        refresh_button.connect_clicked(move |_| {
            refresh_bluetooth(&adapter_label, &power_label, &devices_list, &status_label);
        });
    }

    {
        let status_label = status_label.clone();

        blueman_button.connect_clicked(move |_| match open_blueman() {
            Ok(()) => {
                status_label.set_label("✓ Blueman abierto.");
            }

            Err(error) => {
                status_label.set_label(&format!("Error: {error}"));
            }
        });
    }

    actions.append(&enable_button);
    actions.append(&disable_button);
    actions.append(&scan_button);
    actions.append(&refresh_button);
    actions.append(&blueman_button);

    page.append(&title);
    page.append(&subtitle);
    page.append(&adapter_title);
    page.append(&adapter_label);
    page.append(&power_label);
    page.append(&actions);
    page.append(&devices_title);
    page.append(&devices_list);
    page.append(&status_label);

    refresh_bluetooth(&adapter_label, &power_label, &devices_list, &status_label);

    page
}
