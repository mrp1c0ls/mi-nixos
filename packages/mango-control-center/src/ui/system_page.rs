use crate::backend::system::{
    get_fastfetch_output, open_fastfetch,
    open_mango_command,
};
use gtk::prelude::*;
use gtk::{
    Align, Box as GtkBox, Button, Label, Orientation,
    ScrolledWindow, TextView, WrapMode,
};

fn refresh_system(
    text_view: &TextView,
    status_label: &Label,
) {
    match get_fastfetch_output() {
        Ok(output) => {
            text_view.buffer().set_text(&output);
            status_label.set_label(
                "✓ Información del sistema actualizada.",
            );
        }

        Err(error) => {
            text_view.buffer().set_text(
                "No se pudo obtener la información del sistema.",
            );

            status_label.set_label(
                &format!("Error: {error}"),
            );
        }
    }
}

pub fn build_system_page() -> GtkBox {
    let page = GtkBox::builder()
        .orientation(Orientation::Vertical)
        .spacing(16)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(28)
        .margin_end(28)
        .build();

    let title = Label::builder()
        .label("Sistema")
        .halign(Align::Start)
        .css_classes(["title-1"])
        .build();

    let subtitle = Label::builder()
        .label(
            "Información del sistema proporcionada por Fastfetch.",
        )
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .build();

    let text_view = TextView::builder()
        .editable(false)
        .cursor_visible(false)
        .monospace(true)
        .wrap_mode(WrapMode::None)
        .left_margin(14)
        .right_margin(14)
        .top_margin(14)
        .bottom_margin(14)
        .hexpand(true)
        .vexpand(true)
        .build();

    text_view.add_css_class("view");

    let scrolled_window = ScrolledWindow::builder()
        .child(&text_view)
        .hexpand(true)
        .vexpand(true)
        .min_content_height(360)
        .build();

    scrolled_window.add_css_class("frame");

    let actions = GtkBox::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .build();

    let refresh_button = Button::with_label("Actualizar");
    let fastfetch_button =
        Button::with_label("Abrir Fastfetch");
    let mango_button =
        Button::with_label("Mango Command");

    refresh_button.add_css_class("suggested-action");

    let status_label = Label::builder()
        .label("Listo.")
        .halign(Align::Start)
        .xalign(0.0)
        .wrap(true)
        .selectable(true)
        .build();

    {
        let text_view = text_view.clone();
        let status_label = status_label.clone();

        refresh_button.connect_clicked(move |_| {
            refresh_system(
                &text_view,
                &status_label,
            );
        });
    }

    {
        let status_label = status_label.clone();

        fastfetch_button.connect_clicked(move |_| {
            match open_fastfetch() {
                Ok(()) => {
                    status_label.set_label(
                        "✓ Fastfetch abierto en Ghostty.",
                    );
                }

                Err(error) => {
                    status_label.set_label(
                        &format!("Error: {error}"),
                    );
                }
            }
        });
    }

    {
        let status_label = status_label.clone();

        mango_button.connect_clicked(move |_| {
            match open_mango_command() {
                Ok(()) => {
                    status_label.set_label(
                        "✓ Mango Command abierto en Ghostty.",
                    );
                }

                Err(error) => {
                    status_label.set_label(
                        &format!("Error: {error}"),
                    );
                }
            }
        });
    }

    actions.append(&refresh_button);
    actions.append(&fastfetch_button);
    actions.append(&mango_button);

    page.append(&title);
    page.append(&subtitle);
    page.append(&scrolled_window);
    page.append(&actions);
    page.append(&status_label);

    refresh_system(
        &text_view,
        &status_label,
    );

    page
}
