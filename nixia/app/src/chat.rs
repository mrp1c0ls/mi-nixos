use std::path::Path;

use crate::{
    apply,
    planner::profile::Profile,
    propose::{self, Proposal},
};

pub struct ProfileProposal {
    pub profile: Profile,
    pub proposals: Vec<Proposal>,
}

pub fn build_profile_proposal(
    project_root: &Path,
    request: &str,
) -> Result<ProfileProposal, String> {
    let profile = crate::planner::planner::plan(request)
        .ok_or_else(|| "Nixia no reconoció un perfil para esa petición.".to_string())?;

    let mut proposals = Vec::new();

    for change in &profile.changes {
        if let Some(proposal) = propose::propose_planned_change(project_root, change)? {
            proposals.push(proposal);
        }
    }

    Ok(ProfileProposal { profile, proposals })
}

pub fn print_profile_proposal(profile_proposal: &ProfileProposal) {
    println!("Plan detectado");
    println!();

    println!("Perfil: {}", profile_proposal.profile.kind.name());

    println!("Descripción: {}", profile_proposal.profile.description);

    println!();
    println!("Cambios analizados:");
    println!();

    for change in &profile_proposal.profile.changes {
        let proposal = profile_proposal
            .proposals
            .iter()
            .find(|proposal| line_contains_key(&proposal.new_line, change.key));

        println!("- {}", change.key);
        println!("  Motivo: {}", change.reason);

        match proposal {
            Some(proposal) => {
                println!("  Actual: {}", extract_value(&proposal.old_line));

                println!("  Nuevo: {}", change.value.display_value());
            }

            None => {
                println!("  Valor: {}", change.value.display_value());

                println!("  Estado: ya estaba configurado");
            }
        }

        println!();
    }

    if profile_proposal.proposals.is_empty() {
        println!("El sistema ya cumple con este perfil.");
    } else {
        println!(
            "{} cambio(s) real(es) pendiente(s).",
            profile_proposal.proposals.len()
        );

        println!("Nixia todavía no ha modificado los archivos.");
    }
}

pub fn apply_profile(project_root: &Path, request: &str) -> Result<bool, String> {
    let profile_proposal = build_profile_proposal(project_root, request)?;

    if profile_proposal.proposals.is_empty() {
        println!("El sistema ya cumple con el perfil solicitado.");

        return Ok(false);
    }

    apply::apply_proposals(project_root, &profile_proposal.proposals)
}

fn line_contains_key(line: &str, key: &str) -> bool {
    line.trim_start().starts_with(&format!("{key} ="))
}

fn extract_value(line: &str) -> String {
    line.split_once('=')
        .map(|(_, value)| value)
        .unwrap_or(line)
        .trim()
        .trim_end_matches(';')
        .trim_matches('"')
        .to_string()
}
