use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use crate::tools::{filesystem::FileSystemTools, search::SearchTools};

const MAX_CONTEXT_FILES: usize = 4;
const MAX_CONTEXT_CHARS: usize = 12_000;

pub fn build_project_context(project_root: &Path, question: &str) -> Result<String, String> {
    let search_tools = SearchTools::new(project_root)?;
    let filesystem = FileSystemTools::new(project_root).map_err(|error| error.to_string())?;

    let search_terms = extract_search_terms(question);

    let mut scores: HashMap<PathBuf, usize> = HashMap::new();

    for term in &search_terms {
        let matches = search_tools.search(term)?;

        for result in matches {
            let score = scores.entry(result.relative_path).or_insert(0);

            *score += 1;
        }
    }

    let mut ranked_files: Vec<(PathBuf, usize)> = scores.into_iter().collect();

    ranked_files.sort_by(|(left_path, left_score), (right_path, right_score)| {
        right_score
            .cmp(left_score)
            .then_with(|| path_priority(left_path).cmp(&path_priority(right_path)))
            .then_with(|| left_path.cmp(right_path))
    });

    let mut context = String::new();
    let mut used_characters = 0;

    for (path, _) in ranked_files.into_iter().take(MAX_CONTEXT_FILES) {
        if used_characters >= MAX_CONTEXT_CHARS {
            break;
        }

        let content = match filesystem.read_text_file(&path) {
            Ok(content) => content,
            Err(_) => continue,
        };

        let header = format!("\n===== ARCHIVO: {} =====\n", path.display());

        let remaining = MAX_CONTEXT_CHARS.saturating_sub(used_characters + header.chars().count());

        if remaining == 0 {
            break;
        }

        let selected_content = truncate_characters(&content, remaining);

        context.push_str(&header);
        context.push_str(&selected_content);
        context.push('\n');

        used_characters = context.chars().count();
    }

    if context.trim().is_empty() {
        Ok("No se encontró información local relevante para esta pregunta.".to_string())
    } else {
        Ok(context)
    }
}

fn extract_search_terms(question: &str) -> Vec<String> {
    let normalized = question.to_lowercase();
    let mut terms = Vec::new();

    let aliases: &[(&str, &[&str])] = &[
        (
            "transparencia",
            &[
                "opacity",
                "focusedOpacity",
                "unfocusedOpacity",
                "background-opacity",
            ],
        ),
        (
            "opacidad",
            &[
                "opacity",
                "focusedOpacity",
                "unfocusedOpacity",
                "background-opacity",
            ],
        ),
        ("blur", &["blur", "blur_params", "radius", "num_passes"]),
        (
            "desenfoque",
            &["blur", "blur_params", "radius", "num_passes"],
        ),
        (
            "borde",
            &["border", "border_radius", "borderRadius", "focuscolor"],
        ),
        ("animacion", &["animations", "animation"]),
        ("animación", &["animations", "animation"]),
        ("waybar", &["waybar"]),
        ("mango", &["mango", "mangowm"]),
        ("ghostty", &["ghostty"]),
        ("walker", &["walker"]),
        (
            "teclado",
            &["keyboardLayout", "xkb_rules_layout", "consoleKeyMap"],
        ),
        ("monitor", &["monitor", "kanshi", "wlr-randr"]),
    ];

    for (trigger, related_terms) in aliases {
        if normalized.contains(trigger) {
            for term in *related_terms {
                push_unique(&mut terms, term);
            }
        }
    }

    for word in normalized.split(|character: char| {
        !character.is_alphanumeric() && character != '-' && character != '_'
    }) {
        let word = word.trim();

        if word.chars().count() >= 4 && !is_stop_word(word) {
            push_unique(&mut terms, word);
        }
    }

    terms
}

fn push_unique(terms: &mut Vec<String>, term: &str) {
    if !terms.iter().any(|existing| existing == term) {
        terms.push(term.to_string());
    }
}

fn is_stop_word(word: &str) -> bool {
    matches!(
        word,
        "donde"
            | "dónde"
            | "como"
            | "cómo"
            | "esta"
            | "está"
            | "configura"
            | "configurar"
            | "quiero"
            | "puedo"
            | "para"
            | "desde"
            | "archivo"
            | "sistema"
    )
}

fn path_priority(path: &Path) -> usize {
    match path
        .components()
        .next()
        .and_then(|component| component.as_os_str().to_str())
    {
        Some("settings") => 0,
        Some("modules") => 1,
        Some("core") => 2,
        Some("profiles") => 3,
        Some("nixia") => 4,
        Some("packages") => 5,
        _ => 6,
    }
}

fn truncate_characters(content: &str, maximum: usize) -> String {
    let mut result: String = content.chars().take(maximum).collect();

    if content.chars().count() > maximum {
        result.push_str("\n[Contenido truncado por límite de contexto]\n");
    }

    result
}
