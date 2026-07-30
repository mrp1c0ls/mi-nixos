use crate::app::state::AppState;
use crate::backend::monitors::{
    apply_layout, detect_monitors, monitor_summary,
};
use crate::model::layout::Layout;
use gtk::glib;
use gtk::prelude::*;
use gtk::{
    Align, ApplicationWindow, Box as GtkBox, Button, CheckButton,
    Label, Orientation,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

fn result_text(result: Result<String, String>) -> String {
    match result {
        Ok(message) => format!("✓ {message}"),
        Err(error) => format!("Error: {error}"),
    }
}

pub fn build_monitors_page(
    state: Rc<RefCell<AppState>>,
    window: &ApplicationWindow,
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
        .label("Pantallas")
        .halign(Align::Start)
        .css_classes(["title-1"])
        .build();

    let subtitle = Label::builder()
        .label("Configura la distribución de los monitores.")
        .halign(Align::Start)
        .wrap(true)
        .build();

    let summary = Label::builder()
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .selectable(true)
        .build();

    {
        let mut state = state.borrow_mut();

        match detect_monitors() {
            Ok(monitors) => {
                summary.set_label(&monitor_summary(&monitors));
                state.monitors = monitors;
            }

            Err(error) => {
                summary.set_label(&format!(
                    "Error al detectar monitores: {error}"
                ));
            }
        }
    }

    let options_title = Label::builder()
        .label("Distribución")
        .halign(Align::Start)
        .css_classes(["title-3"])
        .build();

    let automatic =
        CheckButton::with_label("Modo automático con Kanshi");

    let external_left =
        CheckButton::with_label("Monitor externo a la izquierda");

    let external_right =
        CheckButton::with_label("Monitor externo a la derecha");

    let internal_only =
        CheckButton::with_label("Solo pantalla interna");

    let external_only =
        CheckButton::with_label("Solo monitor externo");

    external_left.set_group(Some(&automatic));
    external_right.set_group(Some(&automatic));
    internal_only.set_group(Some(&automatic));
    external_only.set_group(Some(&automatic));

    external_right.set_active(true);

    {
        let state = state.clone();

        automatic.connect_toggled(move |button| {
            if button.is_active() {
                state.borrow_mut().selected_layout =
                    Layout::Automatic;
            }
        });
    }

    {
        let state = state.clone();

        external_left.connect_toggled(move |button| {
            if button.is_active() {
                state.borrow_mut().selected_layout =
                    Layout::ExternalLeft;
            }
        });
    }

    {
        let state = state.clone();

        external_right.connect_toggled(move |button| {
            if button.is_active() {
                state.borrow_mut().selected_layout =
                    Layout::ExternalRight;
            }
        });
    }

    {
        let state = state.clone();

        internal_only.connect_toggled(move |button| {
            if button.is_active() {
                state.borrow_mut().selected_layout =
                    Layout::InternalOnly;
            }
        });
    }

    {
        let state = state.clone();

        external_only.connect_toggled(move |button| {
            if button.is_active() {
                state.borrow_mut().selected_layout =
                    Layout::ExternalOnly;
            }
        });
    }

    let actions = GtkBox::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .build();

    let refresh_button = Button::with_label("Actualizar");
    let apply_button = Button::with_label("Aplicar");

    apply_button.add_css_class("suggested-action");

    let status = Label::builder()
        .label("Listo.")
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .selectable(true)
        .build();

    {
        let state = state.clone();
        let summary = summary.clone();
        let status = status.clone();

        refresh_button.connect_clicked(move |_| {
            match detect_monitors() {
                Ok(monitors) => {
                    summary.set_label(&monitor_summary(&monitors));
                    state.borrow_mut().monitors = monitors;
                    status.set_label("✓ Detección actualizada.");
                }

                Err(error) => {
                    status.set_label(&format!("Error: {error}"));
                }
            }
        });
    }

    {
        let state = state.clone();
        let window = window.clone();
        let status = status.clone();
        let summary = summary.clone();

        apply_button.connect_clicked(move |_| {
            window.set_visible(false);

            let state = state.clone();
            let window = window.clone();
            let status = status.clone();
            let summary = summary.clone();

            glib::timeout_add_local_once(
                Duration::from_millis(150),
                move || {
                    let (monitors, selected_layout) = {
                        let state = state.borrow();

                        (
                            state.monitors.clone(),
                            state.selected_layout,
                        )
                    };

                    let result =
                        apply_layout(&monitors, selected_layout);

                    status.set_label(&result_text(result));

                    if let Ok(monitors) = detect_monitors() {
                        summary.set_label(
                            &monitor_summary(&monitors),
                        );

                        state.borrow_mut().monitors = monitors;
                    }

                    glib::timeout_add_local_once(
                        Duration::from_millis(800),
                        move || {
                            window.present();
                        },
                    );
                },
            );
        });
    }

    actions.append(&refresh_button);
    actions.append(&apply_button);

    page.append(&title);
    page.append(&subtitle);
    page.append(&summary);
    page.append(&options_title);
    page.append(&automatic);
    page.append(&external_left);
    page.append(&external_right);
    page.append(&internal_only);
    page.append(&external_only);
    page.append(&actions);
    page.append(&status);

    page
}
