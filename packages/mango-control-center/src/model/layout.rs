#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Layout {
    Automatic,
    ExternalLeft,

    #[default]
    ExternalRight,

    InternalOnly,
    ExternalOnly,
}
