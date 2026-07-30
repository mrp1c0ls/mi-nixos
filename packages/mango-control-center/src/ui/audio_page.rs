use crate::backend::audio::{decrease_volume, get_audio_status, increase_volume, toggle_mute};
use gtk::prelude::*;
use gtk::{Align, Box as GtkBox, Button, Label, Orientation, ProgressBar};

fn refresh_audio(
    device_label: &Label,
    volume_label: &Label,
    volume_bar: &ProgressBar,
    mute_button: &Button,
    status_label: &Label,
) {
    match get_audio_status() {
        Ok(audio) => {
            device_label.set_label(&audio.sink_name);

            let volume_text = if audio.muted {
                format!("{} % — silenciado", audio.volume_percent)
            } else {
                format!("{} %", audio.volume_percent)
            };

            volume_label.set_label(&volume_text);

            volume_bar.set_fraction((audio.volume_percent.min(100) as f64) / 100.0);

            if audio.muted {
                mute_button.set_label("Activar sonido");
            } else {
                mute_button.set_label("Silenciar");
            }

            status_label.set_label("✓ Audio actualizado.");
        }

        Err(error) => {
            device_label.set_label("No disponible");
            volume_label.set_label("--");
            volume_bar.set_fraction(0.0);
            status_label.set_label(&format!("Error: {error}"));
        }
    }
}

pub fn build_audio_page() -> GtkBox {
    let page = GtkBox::builder()
        .orientation(Orientation::Vertical)
        .spacing(16)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(28)
        .margin_end(28)
        .build();

    let title = Label::builder()
        .label("Audio")
        .halign(Align::Start)
        .css_classes(["title-1"])
        .build();

    let subtitle = Label::builder()
        .label("Controla la salida predeterminada de PipeWire.")
        .halign(Align::Start)
        .wrap(true)
        .build();

    let device_title = Label::builder()
        .label("Dispositivo de salida")
        .halign(Align::Start)
        .css_classes(["title-3"])
        .build();

    let device_label = Label::builder()
        .label("Detectando…")
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .selectable(true)
        .build();

    let volume_title = Label::builder()
        .label("Volumen")
        .halign(Align::Start)
        .css_classes(["title-3"])
        .build();

    let volume_label = Label::builder().label("--").halign(Align::Start).build();

    let volume_bar = ProgressBar::builder()
        .hexpand(true)
        .show_text(false)
        .build();

    let volume_actions = GtkBox::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .build();

    let decrease_button = Button::with_label("- 5 %");
    let increase_button = Button::with_label("+ 5 %");
    let mute_button = Button::with_label("Silenciar");
    let refresh_button = Button::with_label("Actualizar");

    increase_button.add_css_class("suggested-action");

    let status_label = Label::builder()
        .label("Listo.")
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .selectable(true)
        .build();

    {
        let device_label = device_label.clone();
        let volume_label = volume_label.clone();
        let volume_bar = volume_bar.clone();
        let mute_button = mute_button.clone();
        let status_label = status_label.clone();

        decrease_button.connect_clicked(move |_| {
            if let Err(error) = decrease_volume() {
                status_label.set_label(&format!("Error: {error}"));
                return;
            }

            refresh_audio(
                &device_label,
                &volume_label,
                &volume_bar,
                &mute_button,
                &status_label,
            );
        });
    }

    {
        let device_label = device_label.clone();
        let volume_label = volume_label.clone();
        let volume_bar = volume_bar.clone();
        let mute_button = mute_button.clone();
        let status_label = status_label.clone();

        increase_button.connect_clicked(move |_| {
            if let Err(error) = increase_volume() {
                status_label.set_label(&format!("Error: {error}"));
                return;
            }

            refresh_audio(
                &device_label,
                &volume_label,
                &volume_bar,
                &mute_button,
                &status_label,
            );
        });
    }

    {
        let device_label = device_label.clone();
        let volume_label = volume_label.clone();
        let volume_bar = volume_bar.clone();
        let mute_button_for_refresh = mute_button.clone();
        let status_label = status_label.clone();

        mute_button.connect_clicked(move |_| {
            if let Err(error) = toggle_mute() {
                status_label.set_label(&format!("Error: {error}"));
                return;
            }

            refresh_audio(
                &device_label,
                &volume_label,
                &volume_bar,
                &mute_button_for_refresh,
                &status_label,
            );
        });
    }

    {
        let device_label = device_label.clone();
        let volume_label = volume_label.clone();
        let volume_bar = volume_bar.clone();
        let mute_button = mute_button.clone();
        let status_label = status_label.clone();

        refresh_button.connect_clicked(move |_| {
            refresh_audio(
                &device_label,
                &volume_label,
                &volume_bar,
                &mute_button,
                &status_label,
            );
        });
    }

    volume_actions.append(&decrease_button);
    volume_actions.append(&increase_button);
    volume_actions.append(&mute_button);
    volume_actions.append(&refresh_button);

    page.append(&title);
    page.append(&subtitle);
    page.append(&device_title);
    page.append(&device_label);
    page.append(&volume_title);
    page.append(&volume_label);
    page.append(&volume_bar);
    page.append(&volume_actions);
    page.append(&status_label);

    refresh_audio(
        &device_label,
        &volume_label,
        &volume_bar,
        &mute_button,
        &status_label,
    );

    page
}
