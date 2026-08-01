use gtk4::{
    glib::{self, ControlFlow},
    prelude::*,
    Application, ApplicationWindow, Box as GtkBox, Button, Entry, Label, Orientation,
    ScrolledWindow, TextBuffer, TextView,
};
use std::{process::Command, sync::mpsc, thread, time::Duration};

const APP_ID: &str = "mx.minixos.nixia";

fn main() {
    let app = Application::builder().application_id(APP_ID).build();

    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    let title = Label::builder()
        .label("Nixia")
        .css_classes(["title-2"])
        .build();

    let status = Label::new(Some("● Modelo local conectado"));

    let header = GtkBox::new(Orientation::Horizontal, 12);

    header.set_homogeneous(true);
    header.append(&title);
    header.append(&status);

    let history_buffer = TextBuffer::new(None);

    history_buffer.set_text("Nixia:\nHola. ¿Qué quieres cambiar?\n");

    let history = TextView::builder()
        .buffer(&history_buffer)
        .editable(false)
        .cursor_visible(false)
        .wrap_mode(gtk4::WrapMode::WordChar)
        .left_margin(12)
        .right_margin(12)
        .top_margin(12)
        .bottom_margin(12)
        .build();

    let scroll = ScrolledWindow::builder()
        .hexpand(true)
        .vexpand(true)
        .min_content_height(260)
        .child(&history)
        .build();

    let input = Entry::builder()
        .hexpand(true)
        .placeholder_text("Escribe una pregunta o cambio...")
        .build();

    let send_button = Button::with_label("Enviar");

    let input_row = GtkBox::new(Orientation::Horizontal, 8);

    input_row.append(&input);
    input_row.append(&send_button);

    let content = GtkBox::new(Orientation::Vertical, 10);

    content.set_margin_top(14);
    content.set_margin_bottom(14);
    content.set_margin_start(14);
    content.set_margin_end(14);

    content.append(&header);
    content.append(&scroll);
    content.append(&input_row);

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Nixia")
        .default_width(560)
        .default_height(420)
        .child(&content)
        .build();

    let input_clone = input.clone();
    let button_clone = send_button.clone();
    let buffer_clone = history_buffer.clone();

    send_button.connect_clicked(move |_| {
        process_message(&buffer_clone, &input_clone, &button_clone);
    });

    let button_clone = send_button.clone();
    let buffer_clone = history_buffer.clone();

    input.connect_activate(move |entry| {
        process_message(&buffer_clone, entry, &button_clone);
    });

    window.present();
}

fn process_message(buffer: &TextBuffer, input: &Entry, send_button: &Button) {
    let message = input.text().trim().to_string();

    if message.is_empty() {
        return;
    }

    append_text(buffer, &format!("\nTú:\n{message}\n"));

    append_text(buffer, "\nNixia:\nConsultando el modelo local...\n");

    input.set_text("");
    input.set_sensitive(false);
    send_button.set_sensitive(false);

    let (sender, receiver) = mpsc::channel::<String>();

    thread::spawn(move || {
        let response = run_nixia_ask(&message);
        let _ = sender.send(response);
    });

    let buffer = buffer.clone();
    let input = input.clone();
    let send_button = send_button.clone();

    glib::timeout_add_local(Duration::from_millis(100), move || {
        match receiver.try_recv() {
            Ok(response) => {
                append_text(&buffer, &format!("\nNixia:\n{response}\n"));

                input.set_sensitive(true);
                send_button.set_sensitive(true);
                input.grab_focus();

                ControlFlow::Break
            }

            Err(mpsc::TryRecvError::Empty) => ControlFlow::Continue,

            Err(mpsc::TryRecvError::Disconnected) => {
                append_text(&buffer, "\nNixia:\nLa consulta terminó inesperadamente.\n");

                input.set_sensitive(true);
                send_button.set_sensitive(true);

                ControlFlow::Break
            }
        }
    });
}

fn run_nixia_ask(message: &str) -> String {
    let output = Command::new("nixia").arg("ask").arg(message).output();

    match output {
        Ok(output) if output.status.success() => {
            clean_nixia_output(&String::from_utf8_lossy(&output.stdout))
        }

        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);

            format!("No pude consultar el motor:\n{}", stderr.trim())
        }

        Err(error) => {
            format!("No pude ejecutar Nixia: {error}")
        }
    }
}

fn clean_nixia_output(output: &str) -> String {
    let marker = "Nixia:\n";

    if let Some(position) = output.rfind(marker) {
        return output[position + marker.len()..].trim().to_string();
    }

    output.trim().to_string()
}

fn append_text(buffer: &TextBuffer, text: &str) {
    let mut end = buffer.end_iter();
    buffer.insert(&mut end, text);
}
