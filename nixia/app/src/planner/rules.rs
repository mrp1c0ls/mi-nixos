use super::profile::{PlannedChange, PlannedValue, Profile, ProfileKind};

pub fn profile(kind: ProfileKind) -> Profile {
    match kind {
        ProfileKind::Modern => Profile {
            kind,
            description: "Escritorio moderno con transparencias y bordes suaves.",
            changes: vec![
                PlannedChange {
                    key: "borderRadius",
                    value: PlannedValue::Integer(8),
                },
                PlannedChange {
                    key: "animations",
                    value: PlannedValue::Boolean(true),
                },
                PlannedChange {
                    key: "unfocusedOpacity",
                    value: PlannedValue::Float(0.92),
                },
            ],
        },

        ProfileKind::Minimal => Profile {
            kind,
            description: "Aspecto limpio y sin distracciones.",
            changes: vec![
                PlannedChange {
                    key: "borderRadius",
                    value: PlannedValue::Integer(2),
                },
                PlannedChange {
                    key: "animations",
                    value: PlannedValue::Boolean(false),
                },
            ],
        },

        ProfileKind::Performance => Profile {
            kind,
            description: "Prioriza el rendimiento gráfico.",
            changes: vec![PlannedChange {
                key: "animations",
                value: PlannedValue::Boolean(false),
            }],
        },

        ProfileKind::Battery => Profile {
            kind,
            description: "Reduce el consumo energético.",
            changes: vec![
                PlannedChange {
                    key: "animations",
                    value: PlannedValue::Boolean(false),
                },
                PlannedChange {
                    key: "unfocusedOpacity",
                    value: PlannedValue::Float(1.0),
                },
            ],
        },
    }
}
