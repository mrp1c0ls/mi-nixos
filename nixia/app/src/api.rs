use serde::Serialize;

use crate::{chat::ProfileProposal, propose::Proposal};

#[derive(Debug, Serialize)]
pub struct ApiResponse {
    pub kind: String,
    pub title: String,
    pub description: String,
    pub changes: Vec<String>,
    pub can_apply: bool,
    pub status: String,
}

impl ApiResponse {
    pub fn from_change(request: &str, proposal: &Proposal) -> Self {
        Self {
            kind: "change".to_string(),
            title: "Cambio de apariencia".to_string(),
            description: request.to_string(),
            changes: vec![
                format!("Archivo: {}", proposal.file.display()),
                format!("- {}", proposal.old_line),
                format!("+ {}", proposal.new_line),
            ],
            can_apply: true,
            status: "proposal".to_string(),
        }
    }

    pub fn from_profile(profile_proposal: &ProfileProposal) -> Self {
        let changes = profile_proposal
            .proposals
            .iter()
            .flat_map(|proposal| {
                [
                    format!("Archivo: {}", proposal.file.display()),
                    format!("- {}", proposal.old_line),
                    format!("+ {}", proposal.new_line),
                ]
            })
            .collect::<Vec<_>>();

        let can_apply = !profile_proposal.proposals.is_empty();

        Self {
            kind: "profile".to_string(),
            title: profile_proposal.profile.kind.name().to_string(),
            description: profile_proposal.profile.description.to_string(),
            changes,
            can_apply,
            status: if can_apply {
                "proposal".to_string()
            } else {
                "integrated".to_string()
            },
        }
    }
}
