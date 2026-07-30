use crate::commands::{
    apply_layout, external_left, external_only, external_right, internal_only, restart_kanshi,
};
use crate::monitors::{detect_monitors, internal_external_pair, monitor_summary};
use gtk::glib;
use gtk::prelude::*;
use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, HeaderBar, Label, Orientation,
};
use std::time::Duration;

fn status_text(result: Result<String, String>) -> String {
    match result {
        Ok(message) => format!("✓ {message}"),
        Err(error) => format!("Error: {error}"),
    }
}

fn recreate_window(application: &Application, old_window: &ApplicationWindow) {
    let application = application.clone();
    let old_window = old_window.clone();

    glib::timeout_add_local_once(Duration::from_millis(800), move || {
        build_ui(&application);
        old_window.close();
    });
}

fn apply_and_recreate(
    application: &Application,
    window: &ApplicationWindow,
    status_label: &Label,
    arguments: Vec<String>,
) {
    let result = apply_layout(&arguments);
    status_label.set_label(&status_text(result));

    recreate_window(application, window);
}

pub fn build_ui(application: &Application) {
    let monitors = detect_monitors().unwrap_or_default();
    let monitor_pair = internal_external_pair(&monitors);

    let window = ApplicationWindow::builder()
        .application(application)
        .title("Mango Control Center")
        .default_width(520)
        .default_height(550)
        .resizable(false)
        .build();

    let header = HeaderBar::builder().show_title_buttons(true).build();

    let title = Label::builder()
        .label("Mango Control Center")
        .css_classes(["title"])
        .build();

    header.set_title_widget(Some(&title));
    window.set_titlebar(Some(&header));

    let root = GtkBox::builder()
        .orientation(Orientation::Vertical)
        .spacing(14)
        .margin_top(20)
        .margin_bottom(20)
        .margin_start(20)
        .margin_end(20)
        .build();

    let section_title = Label::builder()
        .label("Monitores")
        .halign(Align::Start)
        .css_classes(["title-1"])
        .build();

    let description = Label::builder()
        .label("Selecciona la distribución que deseas aplicar.")
        .halign(Align::Start)
        .wrap(true)
        .build();

    let detected_outputs = Label::builder()
        .label(monitor_summary(&monitors))
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .selectable(true)
        .build();

    let buttons = GtkBox::builder()
        .orientation(Orientation::Vertical)
        .spacing(10)
        .build();

    let external_left_button = Button::with_label("Monitor externo a la izquierda");

    let external_right_button = Button::with_label("Monitor externo a la derecha");

    let internal_only_button = Button::with_label("Solo pantalla interna");

    let external_only_button = Button::with_label("Solo monitor externo");

    let automatic_button = Button::with_label("Restaurar modo automático");

    let refresh_button = Button::with_label("Actualizar detección");

    let status_label = Label::builder()
        .label("Listo.")
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .selectable(true)
        .build();

    match monitor_pair {
        Ok((internal, external)) => {
            {
                let application = application.clone();
                let window = window.clone();
                let status_label = status_label.clone();
                let internal = internal.clone();
                let external = external.clone();

                external_left_button.connect_clicked(move |_| {
                    apply_and_recreate(
                        &application,
                        &window,
                        &status_label,
                        external_left(&internal, &external),
                    );
                });
            }

            {
                let application = application.clone();
                let window = window.clone();
                let status_label = status_label.clone();
                let internal = internal.clone();
                let external = external.clone();

                external_right_button.connect_clicked(move |_| {
                    apply_and_recreate(
                        &application,
                        &window,
                        &status_label,
                        external_right(&internal, &external),
                    );
                });
            }

            {
                let application = application.clone();
                let window = window.clone();
                let status_label = status_label.clone();
                let internal = internal.clone();
                let external = external.clone();

                internal_only_button.connect_clicked(move |_| {
                    apply_and_recreate(
                        &application,
                        &window,
                        &status_label,
                        internal_only(&internal, &external),
                    );
                });
            }

            {
                let application = application.clone();
                let window = window.clone();
                let status_label = status_label.clone();
                let internal = internal.clone();
                let external = external.clone();

                external_only_button.connect_clicked(move |_| {
                    apply_and_recreate(
                        &application,
                        &window,
                        &status_label,
                        external_only(&internal, &external),
                    );
                });
            }
        }

        Err(error) => {
            external_left_button.set_sensitive(false);
            external_right_button.set_sensitive(false);
            internal_only_button.set_sensitive(false);
            external_only_button.set_sensitive(false);

            status_label.set_label(&error);
        }
    }

    {
        let application = application.clone();
        let window = window.clone();
        let status_label = status_label.clone();

        automatic_button.connect_clicked(move |_| {
            status_label.set_label(&status_text(restart_kanshi()));

            recreate_window(&application, &window);
        });
    }

    {
        let application = application.clone();
        let window = window.clone();

        refresh_button.connect_clicked(move |_| {
            recreate_window(&application, &window);
        });
    }

    buttons.append(&external_left_button);
    buttons.append(&external_right_button);
    buttons.append(&internal_only_button);
    buttons.append(&external_only_button);
    buttons.append(&automatic_button);
    buttons.append(&refresh_button);

    root.append(&section_title);
    root.append(&description);
    root.append(&detected_outputs);
    root.append(&buttons);
    root.append(&status_label);

    window.set_child(Some(&root));
    window.present();
}
