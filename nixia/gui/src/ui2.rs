use crate::api::{run_nixia_apply, run_nixia_chat};
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, Entry, Label, Orientation,
    Separator,
};
use std::{cell::RefCell, rc::Rc};

pub fn build(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Nixia")
        .default_width(760)
        .default_height(560)
        .build();

    let pending_request: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    let root = GtkBox::new(Orientation::Vertical, 18);
    root.set_margin_top(24);
    root.set_margin_bottom(24);
    root.set_margin_start(24);
    root.set_margin_end(24);

    // Encabezado
    let title = Label::new(Some("NIXIA"));
    title.add_css_class("title-1");
    title.set_halign(Align::Start);

    let subtitle = Label::new(Some("Diseñador de escritorio para NixOS"));
    subtitle.set_halign(Align::Start);

    root.append(&title);
    root.append(&subtitle);
    root.append(&Separator::new(Orientation::Horizontal));

    // Perfiles rápidos
    let profiles_title = Label::new(Some("Perfiles rápidos"));
    profiles_title.add_css_class("title-3");
    profiles_title.set_halign(Align::Start);
    root.append(&profiles_title);

    let profiles = GtkBox::new(Orientation::Horizontal, 8);

    let modern = Button::with_label("Moderno");
    let minimal = Button::with_label("Minimalista");
    let gaming = Button::with_label("Gaming");
    let macos = Button::with_label("macOS");

    profiles.append(&modern);
    profiles.append(&minimal);
    profiles.append(&gaming);
    profiles.append(&macos);

    root.append(&profiles);

    // Solicitud manual
    let question = Label::new(Some("¿Qué quieres cambiar?"));
    question.add_css_class("title-3");
    question.set_halign(Align::Start);
    root.append(&question);

    let request_row = GtkBox::new(Orientation::Horizontal, 8);

    let entry = Entry::builder()
        .hexpand(true)
        .placeholder_text("Ejemplo: Pon la opacidad en 0.88")
        .build();

    let analyze = Button::with_label("Analizar");
    analyze.add_css_class("suggested-action");

    request_row.append(&entry);
    request_row.append(&analyze);
    root.append(&request_row);

    root.append(&Separator::new(Orientation::Horizontal));

    // Resultado
    let result_title = Label::new(Some("Bienvenido a Nixia"));
    result_title.add_css_class("title-2");
    result_title.set_halign(Align::Start);
    result_title.set_wrap(true);

    let result = Label::new(Some(
        "Selecciona un perfil o describe el cambio que quieres realizar en tu escritorio.",
    ));
    result.set_halign(Align::Start);
    result.set_valign(Align::Start);
    result.set_wrap(true);
    result.set_selectable(true);
    result.set_hexpand(true);
    result.set_vexpand(true);

    root.append(&result_title);
    root.append(&result);

    // Acciones
    let footer = GtkBox::new(Orientation::Horizontal, 12);
    footer.set_halign(Align::End);

    let cancel = Button::with_label("Cancelar");
    cancel.set_visible(false);

    let apply = Button::with_label("Aplicar cambios");
    apply.add_css_class("suggested-action");
    apply.set_visible(false);

    footer.append(&cancel);
    footer.append(&apply);
    root.append(&footer);

    window.set_child(Some(&root));

    // Perfiles
    {
        let entry = entry.clone();
        modern.connect_clicked(move |_| {
            entry.set_text("Quiero un escritorio moderno");
        });
    }

    {
        let entry = entry.clone();
        minimal.connect_clicked(move |_| {
            entry.set_text("Quiero un escritorio minimalista");
        });
    }

    {
        let entry = entry.clone();
        gaming.connect_clicked(move |_| {
            entry.set_text("Quiero un escritorio gaming");
        });
    }

    {
        let entry = entry.clone();
        macos.connect_clicked(move |_| {
            entry.set_text("Quiero un escritorio tipo macOS");
        });
    }

    // Analizar
    {
        let entry = entry.clone();
        let result_title = result_title.clone();
        let result = result.clone();
        let apply = apply.clone();
        let cancel = cancel.clone();
        let pending_request = pending_request.clone();

        analyze.connect_clicked(move |_| {
            let request = entry.text().trim().to_string();

            if request.is_empty() {
                result_title.set_text("Falta una solicitud");
                result.set_text("Selecciona un perfil o escribe el cambio que quieres realizar.");
                return;
            }

            result_title.set_text("Analizando...");
            result.set_text("Nixia está revisando la configuración actual.");

            match run_nixia_chat(&request) {
                Ok(response) => {
                    result_title.set_text(&response.title);

                    let status = match response.status.as_str() {
                        "proposal" => "Pendiente de aplicar",
                        "integrated" => "Ya está configurado",
                        other => other,
                    };

                    let mut details = response.description;

                    if !response.changes.is_empty() {
                        details.push_str("\n\nCambios propuestos:\n");

                        for change in response.changes {
                            details.push_str("• ");
                            details.push_str(&change);
                            details.push('\n');
                        }
                    }

                    details.push_str("\nEstado: ");
                    details.push_str(status);

                    result.set_text(&details);

                    if response.can_apply {
                        *pending_request.borrow_mut() = Some(request);
                        apply.set_visible(true);
                        cancel.set_visible(true);
                    } else {
                        *pending_request.borrow_mut() = None;
                        apply.set_visible(false);
                        cancel.set_visible(false);
                    }
                }

                Err(error) => {
                    *pending_request.borrow_mut() = None;
                    result_title.set_text("No se pudo analizar");
                    result.set_text(&error);
                    apply.set_visible(false);
                    cancel.set_visible(false);
                }
            }
        });
    }

    // Aplicar
    {
        let result_title = result_title.clone();
        let result = result.clone();
        let apply_button = apply.clone();
        let cancel_button = cancel.clone();
        let pending_request = pending_request.clone();

        apply.connect_clicked(move |_| {
            let Some(request) = pending_request.borrow().clone() else {
                return;
            };

            apply_button.set_sensitive(false);
            cancel_button.set_sensitive(false);

            result_title.set_text("Aplicando cambios...");
            result
                .set_text("Nixia está validando y aplicando la configuración. Espera un momento.");

            let response = run_nixia_apply(&request);

            result_title.set_text("Proceso terminado");
            result.set_text(&response);

            *pending_request.borrow_mut() = None;

            apply_button.set_visible(false);
            cancel_button.set_visible(false);
            apply_button.set_sensitive(true);
            cancel_button.set_sensitive(true);
        });
    }
    // Cancelar
    {
        let result_title = result_title.clone();
        let result = result.clone();
        let apply_button = apply.clone();
        let cancel_button = cancel.clone();
        let pending_request = pending_request.clone();

        cancel.connect_clicked(move |_| {
            *pending_request.borrow_mut() = None;

            result_title.set_text("Propuesta cancelada");
            result.set_text("No se realizó ningún cambio en la configuración.");

            apply_button.set_visible(false);
            cancel_button.set_visible(false);
        });
    }
    window.present();
}
