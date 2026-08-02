mod action;
mod api;
mod apply;
mod backend;
mod chat;
mod context;
mod intent;
mod planner;
mod propose;
mod schema;
mod tools;

use std::{
    env, fs,
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};

use intent::RequestIntent;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const DEFAULT_OLLAMA_HOST: &str = "127.0.0.1";
const DEFAULT_OLLAMA_PORT: u16 = 11434;
const DEFAULT_MODEL: &str = "qwen2.5-coder:3b";

#[derive(Debug)]
struct NixiaEnvironment {
    project_root: PathBuf,
    ollama_host: String,
    ollama_port: u16,
}

#[derive(Debug)]
struct CheckResult {
    label: &'static str,
    success: bool,
    detail: String,
}

impl CheckResult {
    fn ok(label: &'static str, detail: impl Into<String>) -> Self {
        Self {
            label,
            success: true,
            detail: detail.into(),
        }
    }

    fn error(label: &'static str, detail: impl Into<String>) -> Self {
        Self {
            label,
            success: false,
            detail: detail.into(),
        }
    }
}

impl NixiaEnvironment {
    fn discover() -> Result<Self, String> {
        let project_root = match env::var("NIXIA_PROJECT_ROOT") {
            Ok(value) => PathBuf::from(value),

            Err(_) => env::current_dir()
                .map_err(|error| format!("No se pudo obtener el directorio actual: {error}"))?,
        };

        let ollama_host =
            env::var("NIXIA_OLLAMA_HOST").unwrap_or_else(|_| DEFAULT_OLLAMA_HOST.to_string());

        let ollama_port = env::var("NIXIA_OLLAMA_PORT")
            .ok()
            .and_then(|value| value.parse::<u16>().ok())
            .unwrap_or(DEFAULT_OLLAMA_PORT);

        Ok(Self {
            project_root,
            ollama_host,
            ollama_port,
        })
    }

    fn ollama_endpoint(&self) -> String {
        format!("http://{}:{}", self.ollama_host, self.ollama_port)
    }

    fn run_checks(&self) -> Vec<CheckResult> {
        vec![
            self.check_project(),
            self.check_flake(),
            self.check_settings(),
            self.check_knowledge(),
            self.check_prompt(),
            self.check_ollama(),
        ]
    }

    fn check_project(&self) -> CheckResult {
        if self.project_root.is_dir() {
            CheckResult::ok("Proyecto", self.project_root.display().to_string())
        } else {
            CheckResult::error(
                "Proyecto",
                format!("No existe el directorio {}", self.project_root.display()),
            )
        }
    }

    fn check_flake(&self) -> CheckResult {
        self.check_required_file("Flake", "flake.nix")
    }

    fn check_settings(&self) -> CheckResult {
        self.check_required_file("Configuración", "settings/default.nix")
    }

    fn check_knowledge(&self) -> CheckResult {
        self.check_required_directory("Conocimiento", "nixia/knowledge")
    }

    fn check_prompt(&self) -> CheckResult {
        self.check_required_file("Instrucciones", "nixia/prompts/system.txt")
    }

    fn check_required_file(&self, label: &'static str, relative_path: &str) -> CheckResult {
        let path = self.project_root.join(relative_path);

        if path.is_file() {
            CheckResult::ok(label, relative_path)
        } else {
            CheckResult::error(label, format!("Falta {}", path.display()))
        }
    }

    fn check_required_directory(&self, label: &'static str, relative_path: &str) -> CheckResult {
        let path = self.project_root.join(relative_path);

        if path.is_dir() {
            CheckResult::ok(label, relative_path)
        } else {
            CheckResult::error(label, format!("Falta {}", path.display()))
        }
    }

    fn check_ollama(&self) -> CheckResult {
        match query_ollama(&self.ollama_host, self.ollama_port) {
            Ok(response) => {
                if response.contains("\"models\"") {
                    CheckResult::ok(
                        "Ollama",
                        format!("Disponible en {}", self.ollama_endpoint()),
                    )
                } else {
                    CheckResult::error(
                        "Ollama",
                        "La API respondió, pero la respuesta no fue reconocida",
                    )
                }
            }

            Err(error) => CheckResult::error("Ollama", error),
        }
    }
}

fn query_ollama(host: &str, port: u16) -> Result<String, String> {
    let address_text = format!("{host}:{port}");

    let address: SocketAddr = address_text
        .parse()
        .map_err(|error| format!("Dirección de Ollama inválida: {error}"))?;

    let timeout = Duration::from_secs(2);

    let mut stream = TcpStream::connect_timeout(&address, timeout)
        .map_err(|error| format!("No se pudo conectar a {address_text}: {error}"))?;

    stream
        .set_read_timeout(Some(timeout))
        .map_err(|error| format!("No se pudo configurar el timeout: {error}"))?;

    stream
        .set_write_timeout(Some(timeout))
        .map_err(|error| format!("No se pudo configurar el timeout de escritura: {error}"))?;

    let request = format!(
        "GET /api/tags HTTP/1.1\r\n\
         Host: {host}:{port}\r\n\
         Connection: close\r\n\
         \r\n"
    );

    stream
        .write_all(request.as_bytes())
        .map_err(|error| format!("No se pudo consultar Ollama: {error}"))?;

    let mut response = String::new();

    stream
        .read_to_string(&mut response)
        .map_err(|error| format!("No se pudo leer la respuesta de Ollama: {error}"))?;

    Ok(response)
}

fn print_header(environment: &NixiaEnvironment) {
    println!();
    println!("Nixia {VERSION}");
    println!("Asistente local de Mi NixOS");
    println!();

    println!("Proyecto : {}", environment.project_root.display());

    println!("Modo     : Offline");

    println!(
        "Backend  : Ollama ({}:{})",
        environment.ollama_host, environment.ollama_port
    );

    println!("Modelo   : {DEFAULT_MODEL}");
    println!("Permisos : Lectura y cambios confirmados");
    println!();
}

fn print_results(results: &[CheckResult]) {
    println!("Estado del sistema");
    println!();

    for result in results {
        let symbol = if result.success { "✓" } else { "✗" };

        println!("{symbol} {:<16} {}", result.label, result.detail);
    }

    println!();
}

fn print_project_summary(project_root: &Path) {
    println!("Componentes detectados");
    println!();

    let components = [
        ("Core", "core"),
        ("Módulos", "modules"),
        ("Perfiles", "profiles"),
        ("Preferencias", "settings"),
        ("Nixia", "nixia"),
        ("Documentación", "docs"),
    ];

    for (name, relative_path) in components {
        let path = project_root.join(relative_path);

        if path.is_dir() {
            let item_count = fs::read_dir(&path)
                .map(|entries| entries.filter_map(Result::ok).count())
                .unwrap_or(0);

            println!("• {name:<14} {item_count} elementos");
        }
    }

    println!();
}

fn print_usage() {
    println!("Uso:");

    println!("  nixia status");
    println!("  nixia api <petición>");
    println!("  nixia actions");
    println!("  nixia list [directorio]");
    println!("  nixia read <archivo>");
    println!("  nixia search <texto>");
    println!("  nixia context <pregunta>");
    println!("  nixia ask <pregunta>");
    println!("  nixia chat <petición>");
    println!("  nixia plan <petición>");
    println!("  nixia propose <petición>");
    println!("  nixia apply <petición>");
    println!("  nixia help");
}

fn build_prompt(environment: &NixiaEnvironment, question: &str) -> Result<String, String> {
    let prompt_path = environment.project_root.join("nixia/prompts/system.txt");

    let system_prompt = fs::read_to_string(&prompt_path)
        .map_err(|error| format!("No se pudo leer {}: {error}", prompt_path.display()))?;

    let project_context = context::build_project_context(&environment.project_root, question)?;

    Ok(format!(
        "{system_prompt}\n\n\
         REGLAS PARA ESTA RESPUESTA:\n\
         - Responde únicamente con base en el contexto local incluido.\n\
         - No inventes opciones, rutas ni servicios.\n\
         - No sugieras consultar Internet.\n\
         - No incluyas enlaces externos.\n\
         - Si el contexto no contiene la respuesta, dilo claramente.\n\
         - Distingue entre el archivo que define un valor y el módulo que lo utiliza.\n\n\
         CONTEXTO LOCAL DE MI NIXOS:\n\
         {project_context}\n\n\
         PREGUNTA DEL USUARIO:\n\
         {question}\n"
    ))
}

fn require_text(arguments: &[String], message: &str) -> Result<String, String> {
    let parts = arguments.get(1..).ok_or_else(|| message.to_string())?;

    let text = parts.join(" ");

    if text.trim().is_empty() {
        return Err(message.to_string());
    }

    Ok(text)
}

fn print_known_answer(environment: &NixiaEnvironment, question: &str) -> Result<bool, String> {
    let Some(response) = intent::answer_known_setting(&environment.project_root, question)? else {
        return Ok(false);
    };

    println!();
    println!("Nixia:");
    println!();
    println!("{response}");
    println!();

    Ok(true)
}

fn ask_model(environment: &NixiaEnvironment, question: &str) -> Result<(), String> {
    let prompt = build_prompt(environment, question)?;

    println!();
    println!("Consultando el modelo local...");
    println!();

    let response = backend::ollama::ask(&environment.ollama_endpoint(), DEFAULT_MODEL, &prompt)?;

    println!("Nixia:");
    println!();
    println!("{}", response.trim());
    println!();

    Ok(())
}

fn print_profile_plan(environment: &NixiaEnvironment, request: &str) -> Result<(), String> {
    let profile_proposal = chat::build_profile_proposal(&environment.project_root, request)?;

    chat::print_profile_proposal(&profile_proposal);

    Ok(())
}

fn print_proposal(environment: &NixiaEnvironment, request: &str) -> Result<(), String> {
    let proposal = propose::propose_change(&environment.project_root, request)?;

    println!("Propuesta de cambio");
    println!();

    println!("Archivo: {}", proposal.file.display());

    println!();
    println!("- {}", proposal.old_line);
    println!("+ {}", proposal.new_line);
    println!();

    println!("Nixia todavía no ha modificado el archivo.");

    Ok(())
}

fn print_action_plan(environment: &NixiaEnvironment, request: &str) -> Result<bool, String> {
    let Some(loaded_action) = action::find_action(&environment.project_root, request)? else {
        return Ok(false);
    };

    println!("Acción detectada");
    println!();
    println!("Nombre: {}", loaded_action.definition.name);
    println!("Descripción: {}", loaded_action.definition.description);
    println!();
    println!("Cambios previstos:");
    println!("- Integrar el módulo `{}`", loaded_action.definition.module);
    println!();

    match action::create_import_proposal(&environment.project_root, &loaded_action)? {
        Some(proposal) => {
            println!("Propuesta de acción");
            println!();
            println!("Archivo: {}", proposal.file.display());
            println!("- {}", proposal.old_line);
            println!("+ {}", proposal.new_line);
            println!();
            println!("Nixia todavía no ha modificado ningún archivo.");
        }

        None => {
            println!("Estado: la acción ya está integrada.");
            println!("No hay cambios pendientes.");
        }
    }

    Ok(true)
}

fn print_api(environment: &NixiaEnvironment, request: &str) -> Result<(), String> {
    let response = if let Some(loaded_action) =
        action::find_action(&environment.project_root, request)?
    {
        let proposal = action::create_import_proposal(&environment.project_root, &loaded_action)?;

        let can_apply = proposal.is_some();

        let mut changes = vec![loaded_action.definition.module.clone()];

        if let Some(proposal) = &proposal {
            changes.insert(0, proposal.file.display().to_string());
        }

        api::ApiResponse {
            kind: "action".to_string(),
            title: loaded_action.definition.name,
            description: loaded_action.definition.description,
            changes,
            can_apply,
            status: if can_apply {
                "proposal".to_string()
            } else {
                "integrated".to_string()
            },
        }
    } else {
        match intent::classify_request(request) {
            RequestIntent::Profile(_) => {
                let profile_proposal =
                    chat::build_profile_proposal(&environment.project_root, request)?;

                api::ApiResponse::from_profile(&profile_proposal)
            }

            RequestIntent::Change => {
                let proposal = propose::propose_change(&environment.project_root, request)?;

                api::ApiResponse::from_change(request, &proposal)
            }

            RequestIntent::Question => {
                return Err("La API gráfica todavía no procesa preguntas.".to_string());
            }
        }
    };

    let json = serde_json::to_string_pretty(&response)
        .map_err(|error| format!("No se pudo generar la respuesta JSON: {error}"))?;

    println!("{json}");

    Ok(())
}

fn run_chat(environment: &NixiaEnvironment, request: &str) -> Result<(), String> {
    if print_action_plan(environment, request)? {
        return Ok(());
    }

    match intent::classify_request(request) {
        RequestIntent::Profile(_) => print_profile_plan(environment, request),

        RequestIntent::Question => {
            if print_known_answer(environment, request)? {
                Ok(())
            } else {
                ask_model(environment, request)
            }
        }

        RequestIntent::Change => print_proposal(environment, request),
    }
}

fn apply_request(environment: &NixiaEnvironment, request: &str) -> Result<(), String> {
    if let Some(loaded_action) = action::find_action(&environment.project_root, request)? {
        let Some(proposal) =
            action::create_import_proposal(&environment.project_root, &loaded_action)?
        else {
            println!(
                "La acción `{}` ya está integrada.",
                loaded_action.definition.name
            );
            return Ok(());
        };

        apply::apply_proposal(&environment.project_root, &proposal)?;
        return Ok(());
    }

    match intent::classify_request(request) {
        RequestIntent::Profile(_) => {
            chat::apply_profile(&environment.project_root, request)?;
            Ok(())
        }

        RequestIntent::Question => Err("Una pregunta no puede aplicarse como cambio.".to_string()),

        RequestIntent::Change => {
            let proposal = propose::propose_change(&environment.project_root, request)?;
            apply::apply_proposal(&environment.project_root, &proposal)?;
            Ok(())
        }
    }
}

fn run_command(environment: &NixiaEnvironment) -> Result<bool, String> {
    let arguments: Vec<String> = env::args().skip(1).collect();

    if arguments.is_empty() || arguments[0] == "status" {
        return Ok(false);
    }

    let filesystem = tools::filesystem::FileSystemTools::new(&environment.project_root)
        .map_err(|error| error.to_string())?;

    match arguments[0].as_str() {
        "api" => {
            let request = require_text(&arguments, "Debes indicar una solicitud.")?;

            print_api(environment, &request)?;
            Ok(true)
        }

        "actions" => {
            let actions = action::load_actions(&environment.project_root)?;

            println!("Acciones disponibles");

            println!();

            if actions.is_empty() {
                println!("No hay acciones definidas.");

                return Ok(true);
            }

            for loaded_action in actions {
                println!(
                    "• {} — {}",
                    loaded_action.definition.name, loaded_action.definition.description
                );

                println!("  Módulo: {}", loaded_action.definition.module);

                println!("  Definición: {}", loaded_action.source.display());

                println!();
            }

            Ok(true)
        }

        "list" => {
            let directory = arguments.get(1).map(String::as_str).unwrap_or(".");

            let entries = filesystem
                .list_directory(directory)
                .map_err(|error| error.to_string())?;

            println!(
                "Contenido de {}",
                filesystem.project_root().join(directory).display()
            );

            println!();

            for entry in entries {
                let kind = if entry.is_directory { "[D]" } else { "[F]" };

                println!("{kind} {}", entry.relative_path.display());
            }

            Ok(true)
        }

        "read" => {
            let file = arguments
                .get(1)
                .ok_or_else(|| "Debes indicar el archivo que quieres leer.".to_string())?;

            let content = filesystem
                .read_text_file(file)
                .map_err(|error| error.to_string())?;

            println!("Archivo: {file}");
            println!("----------------------------------------");

            print!("{content}");

            if !content.ends_with('\n') {
                println!();
            }

            Ok(true)
        }

        "search" => {
            let query = require_text(&arguments, "Debes indicar el texto que quieres buscar.")?;

            let search_tools = tools::search::SearchTools::new(&environment.project_root)?;

            let matches = search_tools.search(&query)?;

            let total = matches.len();

            println!("Resultados para: {query}");
            println!();

            if matches.is_empty() {
                println!("No se encontraron coincidencias.");

                return Ok(true);
            }

            for result in matches {
                println!(
                    "{}:{}  {}",
                    result.relative_path.display(),
                    result.line_number,
                    result.line
                );
            }

            println!();
            println!("{total} coincidencia(s).");

            Ok(true)
        }

        "context" => {
            let question = require_text(&arguments, "Debes indicar una pregunta.")?;

            let project_context =
                context::build_project_context(&environment.project_root, &question)?;

            println!("Contexto local seleccionado:");

            println!();
            println!("{project_context}");

            Ok(true)
        }

        "ask" => {
            let question = require_text(&arguments, "Debes indicar una pregunta.")?;

            if !print_known_answer(environment, &question)? {
                ask_model(environment, &question)?;
            }

            Ok(true)
        }

        "chat" => {
            let request = require_text(&arguments, "Debes indicar una pregunta o cambio.")?;

            run_chat(environment, &request)?;

            Ok(true)
        }

        "plan" => {
            let request = require_text(
                &arguments,
                "Debes indicar qué tipo de configuración deseas.",
            )?;

            print_profile_plan(environment, &request)?;

            Ok(true)
        }

        "propose" => {
            let request = require_text(&arguments, "Debes indicar el cambio que deseas.")?;

            print_proposal(environment, &request)?;

            Ok(true)
        }

        "apply" => {
            let request = require_text(&arguments, "Debes indicar el cambio que deseas.")?;

            apply_request(environment, &request)?;

            Ok(true)
        }

        "help" | "--help" | "-h" => {
            print_usage();
            Ok(true)
        }

        command => Err(format!("Comando desconocido: {command}")),
    }
}

fn main() -> ExitCode {
    let environment = match NixiaEnvironment::discover() {
        Ok(environment) => environment,

        Err(error) => {
            eprintln!("Error al iniciar Nixia: {error}");

            return ExitCode::FAILURE;
        }
    };

    match run_command(&environment) {
        Ok(true) => {
            return ExitCode::SUCCESS;
        }

        Ok(false) => {}

        Err(error) => {
            eprintln!("Error: {error}");
            println!();
            print_usage();

            return ExitCode::FAILURE;
        }
    }

    print_header(&environment);

    let results = environment.run_checks();

    print_results(&results);

    print_project_summary(&environment.project_root);

    let failures = results.iter().filter(|result| !result.success).count();

    if failures == 0 {
        println!("Nixia está lista.");
        println!("Esperando instrucciones...");

        ExitCode::SUCCESS
    } else {
        println!(
            "Nixia encontró {failures} problema(s). \
             Corrígelos antes de continuar."
        );

        ExitCode::FAILURE
    }
}
