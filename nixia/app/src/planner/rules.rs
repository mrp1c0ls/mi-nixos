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
                    reason: "Las esquinas redondeadas producen una apariencia más moderna.",
                },
                PlannedChange {
                    key: "animations",
                    value: PlannedValue::Boolean(true),
                    reason:
                        "Las transiciones activas hacen que el escritorio se sienta más fluido.",
                },
                PlannedChange {
                    key: "unfocusedOpacity",
                    value: PlannedValue::Float(0.92),
                    reason: "Una transparencia ligera da mayor profundidad visual.",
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
                    reason: "Los bordes discretos reducen el peso visual.",
                },
                PlannedChange {
                    key: "animations",
                    value: PlannedValue::Boolean(false),
                    reason: "Eliminar animaciones reduce distracciones.",
                },
            ],
        },

        ProfileKind::Performance => Profile {
            kind,
            description: "Prioriza el rendimiento gráfico.",
            changes: vec![PlannedChange {
                key: "animations",
                value: PlannedValue::Boolean(false),
                reason: "Desactivar animaciones reduce trabajo gráfico innecesario.",
            }],
        },

        ProfileKind::Battery => Profile {
            kind,
            description: "Reduce el consumo energético.",
            changes: vec![
                PlannedChange {
                    key: "animations",
                    value: PlannedValue::Boolean(false),
                    reason: "Las animaciones consumen recursos gráficos adicionales.",
                },
                PlannedChange {
                    key: "unfocusedOpacity",
                    value: PlannedValue::Float(1.0),
                    reason: "La opacidad completa evita efectos visuales adicionales.",
                },
            ],
        },
    }
}
