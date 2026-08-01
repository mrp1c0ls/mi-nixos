use gtk4::{
    glib::{self, ControlFlow},
    prelude::*,
    Application, ApplicationWindow, Box as GtkBox, Button, Entry, Label, Orientation,
    ScrolledWindow, TextBuffer, TextView,
};
use std::{
    cell::RefCell,
    io::Write,
    process::{Command, Stdio},
    rc::Rc,
    sync::mpsc,
    thread,
    time::Duration,
};

const APP_ID: &str = "mx.minixos.nixia";

#[derive(Debug)]
enum RequestKind {
    Question,
    Change,
}

fn main() {
    let app = Application::builder().application_id(APP_ID).build();

    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    let pending_request: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    let title = Label::builder()
        .label("Nixia")
        .css_classes(["title-2"])
        .build();

    let status = Label::new(Some("● Motor local disponible"));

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

    let apply_button = Button::with_label("Aplicar");
    apply_button.add_css_class("suggested-action");
    apply_button.set_visible(false);

    let cancel_button = Button::with_label("Cancelar");
    cancel_button.set_visible(false);

    let action_row = GtkBox::new(Orientation::Horizontal, 8);
    action_row.set_halign(gtk4::Align::End);
    action_row.append(&cancel_button);
    action_row.append(&apply_button);

    let content = GtkBox::new(Orientation::Vertical, 10);
    content.set_margin_top(14);
    content.set_margin_bottom(14);
    content.set_margin_start(14);
    content.set_margin_end(14);

    content.append(&header);
    content.append(&scroll);
    content.append(&action_row);
    content.append(&input_row);

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Nixia")
        .default_width(560)
        .default_height(420)
        .child(&content)
        .build();

    let input_clone = input.clone();
    let send_clone = send_button.clone();
    let apply_clone = apply_button.clone();
    let cancel_clone = cancel_button.clone();
    let buffer_clone = history_buffer.clone();
    let pending_clone = pending_request.clone();

    send_button.connect_clicked(move |_| {
        process_message(
            &buffer_clone,
            &input_clone,
            &send_clone,
            &apply_clone,
            &cancel_clone,
            &pending_clone,
        );
    });

    let send_clone = send_button.clone();
    let apply_clone = apply_button.clone();
    let cancel_clone = cancel_button.clone();
    let buffer_clone = history_buffer.clone();
    let pending_clone = pending_request.clone();

    input.connect_activate(move |entry| {
        process_message(
            &buffer_clone,
            entry,
            &send_clone,
            &apply_clone,
            &cancel_clone,
            &pending_clone,
        );
    });

    let buffer_clone = history_buffer.clone();
    let input_clone = input.clone();
    let send_clone = send_button.clone();
    let cancel_clone = cancel_button.clone();
    let pending_clone = pending_request.clone();

    apply_button.connect_clicked(move |button| {
        let Some(request) = pending_clone.borrow().clone() else {
            return;
        };

        button.set_sensitive(false);
        cancel_clone.set_sensitive(false);
        input_clone.set_sensitive(false);
        send_clone.set_sensitive(false);

        append_text(
            &buffer_clone,
            "\nNixia:\nAplicando y validando el cambio...\n",
        );

        run_apply_async(
            request,
            buffer_clone.clone(),
            input_clone.clone(),
            send_clone.clone(),
            button.clone(),
            cancel_clone.clone(),
            pending_clone.clone(),
        );
    });

    let buffer_clone = history_buffer.clone();
    let apply_clone = apply_button.clone();
    let pending_clone = pending_request.clone();

    cancel_button.connect_clicked(move |button| {
        *pending_clone.borrow_mut() = None;

        apply_clone.set_visible(false);
        button.set_visible(false);

        append_text(&buffer_clone, "\nNixia:\nPropuesta cancelada.\n");
    });

    window.present();
}

fn process_message(
    buffer: &TextBuffer,
    input: &Entry,
    send_button: &Button,
    apply_button: &Button,
    cancel_button: &Button,
    pending_request: &Rc<RefCell<Option<String>>>,
) {
    let message = input.text().trim().to_string();

    if message.is_empty() {
        return;
    }

    *pending_request.borrow_mut() = None;
    apply_button.set_visible(false);
    cancel_button.set_visible(false);

    let request_kind = classify_request(&message);
    let is_change = matches!(request_kind, RequestKind::Change);

    append_text(buffer, &format!("\nTú:\n{message}\n"));
    append_text(buffer, "\nNixia:\nAnalizando la configuración...\n");

    input.set_text("");
    input.set_sensitive(false);
    send_button.set_sensitive(false);

    let worker_message = message.clone();
    let (sender, receiver) = mpsc::channel::<String>();

    thread::spawn(move || {
        let response = match request_kind {
            RequestKind::Question => run_nixia_command("ask", &worker_message),
            RequestKind::Change => run_nixia_command("propose", &worker_message),
        };

        let _ = sender.send(response);
    });

    let buffer = buffer.clone();
    let input = input.clone();
    let send_button = send_button.clone();
    let apply_button = apply_button.clone();
    let cancel_button = cancel_button.clone();
    let pending_request = pending_request.clone();

    glib::timeout_add_local(Duration::from_millis(100), move || {
        match receiver.try_recv() {
            Ok(response) => {
                append_text(&buffer, &format!("\nNixia:\n{response}\n"));

                if is_change && !response.starts_with("Error:") {
                    *pending_request.borrow_mut() = Some(message.clone());

                    apply_button.set_visible(true);
                    cancel_button.set_visible(true);
                    apply_button.set_sensitive(true);
                    cancel_button.set_sensitive(true);
                }

                input.set_sensitive(true);
                send_button.set_sensitive(true);
                input.grab_focus();

                ControlFlow::Break
            }

            Err(mpsc::TryRecvError::Empty) => ControlFlow::Continue,

            Err(mpsc::TryRecvError::Disconnected) => {
                append_text(&buffer, "\nNixia:\nLa operación terminó inesperadamente.\n");

                input.set_sensitive(true);
                send_button.set_sensitive(true);

                ControlFlow::Break
            }
        }
    });
}

fn run_apply_async(
    request: String,
    buffer: TextBuffer,
    input: Entry,
    send_button: Button,
    apply_button: Button,
    cancel_button: Button,
    pending_request: Rc<RefCell<Option<String>>>,
) {
    let (sender, receiver) = mpsc::channel::<String>();

    thread::spawn(move || {
        let response = run_nixia_apply(&request);
        let _ = sender.send(response);
    });

    glib::timeout_add_local(Duration::from_millis(100), move || {
        match receiver.try_recv() {
            Ok(response) => {
                append_text(&buffer, &format!("\nNixia:\n{response}\n"));

                *pending_request.borrow_mut() = None;

                apply_button.set_visible(false);
                cancel_button.set_visible(false);

                input.set_sensitive(true);
                send_button.set_sensitive(true);
                input.grab_focus();

                ControlFlow::Break
            }

            Err(mpsc::TryRecvError::Empty) => ControlFlow::Continue,

            Err(mpsc::TryRecvError::Disconnected) => {
                append_text(
                    &buffer,
                    "\nNixia:\nLa aplicación terminó inesperadamente.\n",
                );

                apply_button.set_sensitive(true);
                cancel_button.set_sensitive(true);
                input.set_sensitive(true);
                send_button.set_sensitive(true);

                ControlFlow::Break
            }
        }
    });
}

fn classify_request(message: &str) -> RequestKind {
    let normalized = message.trim().to_lowercase();

    let question_starters = [
        "qué ",
        "que ",
        "cómo ",
        "como ",
        "dónde ",
        "donde ",
        "cuál ",
        "cual ",
        "por qué ",
        "porque ",
        "para qué ",
    ];

    if normalized.ends_with('?')
        || question_starters
            .iter()
            .any(|starter| normalized.starts_with(starter))
    {
        RequestKind::Question
    } else {
        RequestKind::Change
    }
}

fn run_nixia_command(command: &str, message: &str) -> String {
    let output = Command::new("nixia").arg(command).arg(message).output();

    match output {
        Ok(output) if output.status.success() => {
            let stdout = String::from_utf8_lossy(&output.stdout);

            match command {
                "ask" => clean_ask_output(&stdout),
                "propose" => clean_proposal_output(&stdout),
                _ => stdout.trim().to_string(),
            }
        }

        Ok(output) => clean_error_output(&output),

        Err(error) => format!("No pude ejecutar Nixia: {error}"),
    }
}

fn run_nixia_apply(message: &str) -> String {
    let mut child = match Command::new("nixia")
        .arg("apply")
        .arg(message)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(error) => return format!("No pude ejecutar Nixia: {error}"),
    };

    if let Some(mut stdin) = child.stdin.take() {
        if let Err(error) = stdin.write_all(b"s\n") {
            return format!("No pude confirmar el cambio: {error}");
        }
    }

    match child.wait_with_output() {
        Ok(output) if output.status.success() => {
            "Cambio aplicado y validado correctamente.".to_string()
        }

        Ok(output) => clean_error_output(&output),

        Err(error) => format!("No pude completar el cambio: {error}"),
    }
}

fn clean_error_output(output: &std::process::Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);

    let text = if !stderr.trim().is_empty() {
        stderr.trim()
    } else {
        stdout.trim()
    };

    if text.is_empty() {
        "No pude procesar la solicitud.".to_string()
    } else {
        text.to_string()
    }
}

fn clean_ask_output(output: &str) -> String {
    let marker = "Nixia:\n";

    if let Some(position) = output.rfind(marker) {
        return output[position + marker.len()..].trim().to_string();
    }

    output.trim().to_string()
}

fn clean_proposal_output(output: &str) -> String {
    let mut result = String::new();

    for line in output.lines() {
        let trimmed = line.trim();

        if trimmed == "Propuesta de cambio"
            || trimmed == "Nixia todavía no ha modificado el archivo."
        {
            continue;
        }

        if trimmed.starts_with("Archivo:") || trimmed.starts_with("- ") || trimmed.starts_with("+ ")
        {
            result.push_str(trimmed);
            result.push('\n');
        }
    }

    if result.trim().is_empty() {
        output.trim().to_string()
    } else {
        format!(
            "Encontré este cambio:\n\n{}\nTodavía no se ha aplicado.",
            result.trim()
        )
    }
}

fn append_text(buffer: &TextBuffer, text: &str) {
    let mut end = buffer.end_iter();
    buffer.insert(&mut end, text);
}
