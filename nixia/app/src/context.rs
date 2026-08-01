use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

use crate::tools::{filesystem::FileSystemTools, search::SearchTools};

const MAX_CONTEXT_FILES: usize = 5;
const MAX_CONTEXT_CHARS: usize = 12_000;

pub fn build_project_context(project_root: &Path, question: &str) -> Result<String, String> {
    let search_tools = SearchTools::new(project_root)?;
    let filesystem = FileSystemTools::new(project_root).map_err(|error| error.to_string())?;

    let search_terms = extract_search_terms(question);
    let mut scores: HashMap<PathBuf, usize> = HashMap::new();

    for term in &search_terms {
        for result in search_tools.search(term)? {
            if should_ignore_context_file(&result.relative_path) {
                continue;
            }

            let score = scores.entry(result.relative_path).or_insert(0);

            *score += 1;
        }
    }

    add_known_context_files(question, &mut scores);

    let mut ranked_files: Vec<(PathBuf, usize)> = scores.into_iter().collect();

    ranked_files.sort_by(|(left_path, left_score), (right_path, right_score)| {
        right_score
            .cmp(left_score)
            .then_with(|| path_priority(left_path).cmp(&path_priority(right_path)))
            .then_with(|| left_path.cmp(right_path))
    });

    let mut selected = Vec::new();
    let mut seen = HashSet::new();

    for (path, _) in ranked_files {
        if selected.len() >= MAX_CONTEXT_FILES {
            break;
        }

        if seen.insert(path.clone()) {
            selected.push(path);
        }
    }

    let mut context = String::new();

    for path in selected {
        let content = match filesystem.read_text_file(&path) {
            Ok(content) => content,
            Err(_) => continue,
        };

        append_file_to_context(&mut context, &path, &content);

        if context.chars().count() >= MAX_CONTEXT_CHARS {
            break;
        }
    }

    if context.trim().is_empty() {
        Ok("No se encontró información local relevante para esta pregunta.".to_string())
    } else {
        Ok(context)
    }
}

fn add_known_context_files(question: &str, scores: &mut HashMap<PathBuf, usize>) {
    let normalized = question.to_lowercase();

    if normalized.contains("transparen") || normalized.contains("opacidad") {
        boost(scores, "nixia/knowledge/appearance/opacity.toml", 100);

        boost(scores, "nixia/schema/appearance.toml", 90);

        boost(scores, "settings/appearance.nix", 80);

        boost(scores, "modules/mango.nix", 70);
    }

    if normalized.contains("animacion")
        || normalized.contains("animación")
        || normalized.contains("borde")
        || normalized.contains("esquina")
    {
        boost(scores, "nixia/schema/appearance.toml", 90);

        boost(scores, "settings/appearance.nix", 80);

        boost(scores, "modules/mango.nix", 70);
    }

    if normalized.contains("teclado") || normalized.contains("keyboard") {
        boost(scores, "nixia/schema/system.toml", 90);

        boost(scores, "settings/default.nix", 80);

        boost(scores, "modules/mango.nix", 70);
    }
}

fn boost(scores: &mut HashMap<PathBuf, usize>, path: &str, amount: usize) {
    let score = scores.entry(PathBuf::from(path)).or_insert(0);

    *score += amount;
}

fn append_file_to_context(context: &mut String, path: &Path, content: &str) {
    if context.chars().count() >= MAX_CONTEXT_CHARS {
        return;
    }

    let header = format!("\n===== ARCHIVO: {} =====\n", path.display());

    let used = context.chars().count();
    let remaining = MAX_CONTEXT_CHARS.saturating_sub(used + header.chars().count());

    if remaining == 0 {
        return;
    }

    context.push_str(&header);
    context.push_str(&truncate_characters(content, remaining));
    context.push('\n');
}

fn extract_search_terms(question: &str) -> Vec<String> {
    let normalized = question.to_lowercase();
    let mut terms = Vec::new();

    let aliases: &[(&str, &[&str])] = &[
        (
            "transparencia",
            &["opacity", "focusedOpacity", "unfocusedOpacity"],
        ),
        (
            "opacidad",
            &["opacity", "focusedOpacity", "unfocusedOpacity"],
        ),
        ("blur", &["blur", "blur_params", "radius", "num_passes"]),
        (
            "desenfoque",
            &["blur", "blur_params", "radius", "num_passes"],
        ),
        ("borde", &["border", "border_radius", "borderRadius"]),
        ("animacion", &["animations", "animation"]),
        ("animación", &["animations", "animation"]),
        (
            "teclado",
            &["keyboardLayout", "xkb_rules_layout", "consoleKeyMap"],
        ),
        ("mango", &["mango", "mangowm"]),
        ("ghostty", &["ghostty"]),
        ("walker", &["walker"]),
        ("waybar", &["waybar"]),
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

fn should_ignore_context_file(path: &Path) -> bool {
    let text = path.to_string_lossy();

    text.starts_with("nixia/app/src/")
        || text.starts_with("nixia/gui/")
        || text.starts_with("docs/")
        || text == "README.md"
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
            | "cambio"
            | "cambiar"
            | "quiero"
            | "puedo"
            | "para"
            | "desde"
            | "archivo"
            | "sistema"
    )
}

fn path_priority(path: &Path) -> usize {
    let text = path.to_string_lossy();

    if text.starts_with("nixia/knowledge/") {
        0
    } else if text.starts_with("nixia/schema/") {
        1
    } else if text.starts_with("settings/") {
        2
    } else if text.starts_with("modules/") {
        3
    } else if text.starts_with("core/") {
        4
    } else if text.starts_with("profiles/") {
        5
    } else {
        6
    }
}

fn truncate_characters(content: &str, maximum: usize) -> String {
    let total = content.chars().count();

    let mut result: String = content.chars().take(maximum).collect();

    if total > maximum {
        result.push_str("\n[Contenido truncado por límite de contexto]\n");
    }

    result
}
