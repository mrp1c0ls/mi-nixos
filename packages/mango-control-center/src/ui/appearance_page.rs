use crate::backend::appearance::{
    apply_wallpaper_to_output, saved_wallpaper,
};
use crate::backend::monitors::detect_monitors;
use crate::model::monitor::Monitor;
use gtk::prelude::*;
use gtk::{
    Align, Box as GtkBox, Button, FileChooserAction,
    FileChooserNative, FileFilter, Frame, Label,
    Orientation, ResponseType, Window,
};

fn monitor_title(monitor: &Monitor) -> String {
    if monitor.description.trim().is_empty() {
        monitor.name.clone()
    } else {
        format!("{} — {}", monitor.name, monitor.description)
    }
}

fn current_wallpaper_text(output: &str) -> String {
    saved_wallpaper(output)
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| {
            "No hay un fondo guardado para esta pantalla."
                .to_string()
        })
}

fn image_filter() -> FileFilter {
    let filter = FileFilter::new();

    filter.set_name(Some("Imágenes"));
    filter.add_mime_type("image/jpeg");
    filter.add_mime_type("image/png");
    filter.add_mime_type("image/webp");
    filter.add_mime_type("image/gif");
    filter.add_mime_type("image/avif");

    filter
}

fn build_monitor_wallpaper_row(
    monitor: &Monitor,
    parent: &impl IsA<Window>,
    global_status: &Label,
) -> Frame {
    let frame = Frame::new(None);

    let content = GtkBox::builder()
        .orientation(Orientation::Vertical)
        .spacing(10)
        .margin_top(14)
        .margin_bottom(14)
        .margin_start(14)
        .margin_end(14)
        .build();

    let title = Label::builder()
        .label(monitor_title(monitor))
        .halign(Align::Start)
        .xalign(0.0)
        .css_classes(["title-3"])
        .build();

    let mode = Label::builder()
        .label(format!(
            "{} × {} · {:.2} Hz",
            monitor.width,
            monitor.height,
            monitor.refresh
        ))
        .halign(Align::Start)
        .xalign(0.0)
        .css_classes(["dim-label"])
        .build();

    let wallpaper_label = Label::builder()
        .label(current_wallpaper_text(&monitor.name))
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .selectable(true)
        .build();

    let change_button =
        Button::with_label("Seleccionar fondo…");

    change_button.set_halign(Align::Start);
    change_button.add_css_class("suggested-action");

    {
        let parent = parent.clone();
        let output_name = monitor.name.clone();
        let wallpaper_label = wallpaper_label.clone();
        let global_status = global_status.clone();

        change_button.connect_clicked(move |_| {
            let dialog = FileChooserNative::builder()
                .title(format!(
                    "Seleccionar fondo para {output_name}"
                ))
                .transient_for(&parent)
                .action(FileChooserAction::Open)
                .accept_label("Aplicar")
                .cancel_label("Cancelar")
                .build();

            dialog.add_filter(&image_filter());

            let output_name = output_name.clone();
            let wallpaper_label = wallpaper_label.clone();
            let global_status = global_status.clone();

            dialog.connect_response(move |dialog, response| {
                if response != ResponseType::Accept {
                    global_status.set_label(
                        "Selección cancelada.",
                    );
                    return;
                }

                let Some(file) = dialog.file() else {
                    global_status.set_label(
                        "Error: no se seleccionó un archivo.",
                    );
                    return;
                };

                let Some(path) = file.path() else {
                    global_status.set_label(
                        "Error: no se pudo obtener la ruta.",
                    );
                    return;
                };

                global_status.set_label(&format!(
                    "Aplicando fondo en {output_name}…"
                ));

                match apply_wallpaper_to_output(
                    &output_name,
                    &path,
                ) {
                    Ok(()) => {
                        wallpaper_label.set_label(
                            &path.display().to_string(),
                        );

                        global_status.set_label(&format!(
                            "✓ Fondo aplicado en {output_name}."
                        ));
                    }

                    Err(error) => {
                        global_status.set_label(
                            &format!("Error: {error}"),
                        );
                    }
                }
            });

            dialog.show();
        });
    }

    content.append(&title);
    content.append(&mode);
    content.append(&wallpaper_label);
    content.append(&change_button);

    frame.set_child(Some(&content));

    frame
}

pub fn build_appearance_page(
    parent: &impl IsA<Window>,
) -> GtkBox {
    let page = GtkBox::builder()
        .orientation(Orientation::Vertical)
        .spacing(16)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(28)
        .margin_end(28)
        .build();

    let title = Label::builder()
        .label("Apariencia")
        .halign(Align::Start)
        .css_classes(["title-1"])
        .build();

    let subtitle = Label::builder()
        .label(
            "Selecciona un fondo independiente para cada pantalla.",
        )
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .build();

    let status_label = Label::builder()
        .label("Listo.")
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .selectable(true)
        .build();

    page.append(&title);
    page.append(&subtitle);

    match detect_monitors() {
        Ok(monitors) if !monitors.is_empty() => {
            for monitor in monitors {
                let monitor_row = build_monitor_wallpaper_row(
                    &monitor,
                    parent,
                    &status_label,
                );

                page.append(&monitor_row);
            }
        }

        Ok(_) => {
            let message = Label::builder()
                .label("No se detectaron pantallas.")
                .halign(Align::Start)
                .xalign(0.0)
                .build();

            page.append(&message);
        }

        Err(error) => {
            let message = Label::builder()
                .label(format!(
                    "No se pudieron detectar las pantallas: {error}"
                ))
                .halign(Align::Start)
                .xalign(0.0)
                .wrap(true)
                .build();

            page.append(&message);
        }
    }

    page.append(&status_label);

    page
}
