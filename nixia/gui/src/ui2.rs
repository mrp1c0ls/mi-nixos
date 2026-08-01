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
        .default_height(520)
        .build();

    let root = GtkBox::new(Orientation::Vertical, 18);

    root.set_margin_top(24);
    root.set_margin_bottom(24);
    root.set_margin_start(24);
    root.set_margin_end(24);

    //-----------------------------------------
    // Header
    //-----------------------------------------

    let title = Label::new(Some("NIXIA"));
    title.add_css_class("title-1");
    title.set_halign(Align::Start);

    let subtitle = Label::new(Some("AI Desktop Designer para NixOS"));
    subtitle.set_halign(Align::Start);

    root.append(&title);
    root.append(&subtitle);

    root.append(&Separator::new(Orientation::Horizontal));

    //-----------------------------------------
    // Entrada
    //-----------------------------------------

    let question = Label::new(Some("¿Qué quieres cambiar?"));
    question.set_halign(Align::Start);

    root.append(&question);

    let entry = Entry::builder()
        .placeholder_text("Quiero un escritorio moderno")
        .build();

    root.append(&entry);

    let analyze = Button::with_label("Analizar");
    let pending_request: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    analyze.set_halign(Align::End);

    root.append(&analyze);

    root.append(&Separator::new(Orientation::Horizontal));

    //-----------------------------------------
    // Resultado
    //-----------------------------------------

    let result_title = Label::new(Some("Esperando una solicitud..."));

    result_title.add_css_class("title-3");

    result_title.set_halign(Align::Start);

    root.append(&result_title);

    let result = Label::new(Some("Aquí aparecerán las propuestas de Nixia."));

    result.set_selectable(true);

    result.set_wrap(true);

    result.set_halign(Align::Start);

    root.append(&result);

    //-----------------------------------------
    // Footer
    //-----------------------------------------

    let footer = GtkBox::new(Orientation::Horizontal, 12);

    footer.set_halign(Align::End);

    let cancel = Button::with_label("Cancelar");

    let apply = Button::with_label("Aplicar cambios");

    apply.add_css_class("suggested-action");

    footer.append(&cancel);
    footer.append(&apply);

    root.append(&footer);

    window.set_child(Some(&root));

    let entry_clone = entry.clone();
    let result_clone = result.clone();
    let pending_clone = pending_request.clone();

    analyze.connect_clicked(move |_| {
        let request = entry_clone.text().trim().to_string();

        if request.is_empty() {
            return;
        }

        let response = run_nixia_chat(&request);

        result_clone.set_text(&response.text);

        if response.can_apply {
            *pending_clone.borrow_mut() = Some(request);
        }
    });

    let pending_clone = pending_request.clone();
    let result_clone = result.clone();

    apply.connect_clicked(move |_| {
        let Some(request) = pending_clone.borrow().clone() else {
            return;
        };

        let response = run_nixia_apply(&request);

        result_clone.set_text(&response);

        *pending_clone.borrow_mut() = None;
    });

    window.present();
}
