use super::{
    profile::{Profile, ProfileKind},
    rules,
};

pub fn detect_profile(request: &str) -> Option<ProfileKind> {
    let normalized = request.to_lowercase();

    if contains_any(
        &normalized,
        &["moderno", "más moderno", "mas moderno", "visual moderno"],
    ) {
        return Some(ProfileKind::Modern);
    }

    if contains_any(
        &normalized,
        &[
            "minimalista",
            "más limpio",
            "mas limpio",
            "sin distracciones",
        ],
    ) {
        return Some(ProfileKind::Minimal);
    }

    if contains_any(
        &normalized,
        &[
            "rendimiento",
            "más rápido",
            "mas rapido",
            "máximo rendimiento",
            "maximo rendimiento",
        ],
    ) {
        return Some(ProfileKind::Performance);
    }

    if contains_any(
        &normalized,
        &[
            "batería",
            "bateria",
            "ahorrar batería",
            "ahorrar bateria",
            "menos consumo",
        ],
    ) {
        return Some(ProfileKind::Battery);
    }

    None
}

pub fn plan(request: &str) -> Option<Profile> {
    let kind = detect_profile(request)?;

    Some(rules::profile(kind))
}

fn contains_any(text: &str, terms: &[&str]) -> bool {
    terms.iter().any(|term| text.contains(term))
}
