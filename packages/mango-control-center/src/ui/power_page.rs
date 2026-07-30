use crate::backend::power::{
    decrease_brightness, get_power_status,
    increase_brightness,
};
use gtk::prelude::*;
use gtk::{
    Align, Box as GtkBox, Button, Grid, Label,
    Orientation, ProgressBar,
};

fn value_label() -> Label {
    Label::builder()
        .label("--")
        .halign(Align::Start)
        .xalign(0.0)
        .selectable(true)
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
fn refresh_power(
    battery_label: &Label,
    battery_status_label: &Label,
    ac_label: &Label,
    battery_bar: &ProgressBar,
    brightness_device_label: &Label,
    brightness_label: &Label,
    brightness_bar: &ProgressBar,
    status_label: &Label,
) {
    match get_power_status() {
        Ok(power) => {
            battery_label.set_label(&format!(
                "{} · {} %",
                power.battery_name,
                power.battery_percent
            ));

            battery_status_label
                .set_label(&power.battery_status);

            ac_label.set_label(if power.ac_connected {
                "Conectado"
            } else {
                "Desconectado"
            });

            battery_bar.set_fraction(
                power.battery_percent as f64 / 100.0,
            );

            brightness_device_label
                .set_label(&power.brightness_device);

            brightness_label.set_label(&format!(
                "{} %",
                power.brightness_percent
            ));

            brightness_bar.set_fraction(
                power.brightness_percent as f64 / 100.0,
            );

            status_label
                .set_label("✓ Información de energía actualizada.");
        }

        Err(error) => {
            battery_label.set_label("--");
            battery_status_label.set_label("--");
            ac_label.set_label("--");
            battery_bar.set_fraction(0.0);
            brightness_device_label.set_label("--");
            brightness_label.set_label("--");
            brightness_bar.set_fraction(0.0);

            status_label.set_label(&format!("Error: {error}"));
        }
    }
}

pub fn build_power_page() -> GtkBox {
    let page = GtkBox::builder()
        .orientation(Orientation::Vertical)
        .spacing(16)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(28)
        .margin_end(28)
        .build();

    let title = Label::builder()
        .label("Energía")
        .halign(Align::Start)
        .css_classes(["title-1"])
        .build();

    let subtitle = Label::builder()
        .label("Consulta la batería y controla el brillo.")
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .build();

    let battery_title = Label::builder()
        .label("Batería")
        .halign(Align::Start)
        .css_classes(["title-3"])
        .build();

    let battery_grid = Grid::builder()
        .column_spacing(36)
        .row_spacing(10)
        .hexpand(true)
        .build();

    let battery_label = value_label();
    let battery_status_label = value_label();
    let ac_label = value_label();

    add_row(&battery_grid, 0, "Batería", &battery_label);
    add_row(
        &battery_grid,
        1,
        "Estado",
        &battery_status_label,
    );
    add_row(
        &battery_grid,
        2,
        "Adaptador de corriente",
        &ac_label,
    );

    let battery_bar = ProgressBar::builder()
        .hexpand(true)
        .show_text(false)
        .build();

    let brightness_title = Label::builder()
        .label("Brillo")
        .halign(Align::Start)
        .css_classes(["title-3"])
        .build();

    let brightness_grid = Grid::builder()
        .column_spacing(36)
        .row_spacing(10)
        .hexpand(true)
        .build();

    let brightness_device_label = value_label();
    let brightness_label = value_label();

    add_row(
        &brightness_grid,
        0,
        "Dispositivo",
        &brightness_device_label,
    );

    add_row(
        &brightness_grid,
        1,
        "Nivel",
        &brightness_label,
    );

    let brightness_bar = ProgressBar::builder()
        .hexpand(true)
        .show_text(false)
        .build();

    let actions = GtkBox::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .build();

    let decrease_button = Button::with_label("- 5 %");
    let increase_button = Button::with_label("+ 5 %");
    let refresh_button = Button::with_label("Actualizar");

    increase_button.add_css_class("suggested-action");

    let profiles_label = Label::builder()
        .label("Perfiles de energía: no disponibles")
        .halign(Align::Start)
        .xalign(0.0)
        .css_classes(["dim-label"])
        .build();

    let status_label = Label::builder()
        .label("Listo.")
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .selectable(true)
        .build();

    {
        let battery_label = battery_label.clone();
        let battery_status_label =
            battery_status_label.clone();
        let ac_label = ac_label.clone();
        let battery_bar = battery_bar.clone();
        let brightness_device_label =
            brightness_device_label.clone();
        let brightness_label = brightness_label.clone();
        let brightness_bar = brightness_bar.clone();
        let status_label = status_label.clone();

        decrease_button.connect_clicked(move |_| {
            match decrease_brightness() {
                Ok(()) => refresh_power(
                    &battery_label,
                    &battery_status_label,
                    &ac_label,
                    &battery_bar,
                    &brightness_device_label,
                    &brightness_label,
                    &brightness_bar,
                    &status_label,
                ),

                Err(error) => {
                    status_label.set_label(&format!(
                        "Error al reducir el brillo: {error}"
                    ));
                }
            }
        });
    }

    {
        let battery_label = battery_label.clone();
        let battery_status_label =
            battery_status_label.clone();
        let ac_label = ac_label.clone();
        let battery_bar = battery_bar.clone();
        let brightness_device_label =
            brightness_device_label.clone();
        let brightness_label = brightness_label.clone();
        let brightness_bar = brightness_bar.clone();
        let status_label = status_label.clone();

        increase_button.connect_clicked(move |_| {
            match increase_brightness() {
                Ok(()) => refresh_power(
                    &battery_label,
                    &battery_status_label,
                    &ac_label,
                    &battery_bar,
                    &brightness_device_label,
                    &brightness_label,
                    &brightness_bar,
                    &status_label,
                ),

                Err(error) => {
                    status_label.set_label(&format!(
                        "Error al aumentar el brillo: {error}"
                    ));
                }
            }
        });
    }

    {
        let battery_label = battery_label.clone();
        let battery_status_label =
            battery_status_label.clone();
        let ac_label = ac_label.clone();
        let battery_bar = battery_bar.clone();
        let brightness_device_label =
            brightness_device_label.clone();
        let brightness_label = brightness_label.clone();
        let brightness_bar = brightness_bar.clone();
        let status_label = status_label.clone();

        refresh_button.connect_clicked(move |_| {
            refresh_power(
                &battery_label,
                &battery_status_label,
                &ac_label,
                &battery_bar,
                &brightness_device_label,
                &brightness_label,
                &brightness_bar,
                &status_label,
            );
        });
    }

    actions.append(&decrease_button);
    actions.append(&increase_button);
    actions.append(&refresh_button);

    page.append(&title);
    page.append(&subtitle);
    page.append(&battery_title);
    page.append(&battery_grid);
    page.append(&battery_bar);
    page.append(&brightness_title);
    page.append(&brightness_grid);
    page.append(&brightness_bar);
    page.append(&actions);
    page.append(&profiles_label);
    page.append(&status_label);

    refresh_power(
        &battery_label,
        &battery_status_label,
        &ac_label,
        &battery_bar,
        &brightness_device_label,
        &brightness_label,
        &brightness_bar,
        &status_label,
    );

    page
}
