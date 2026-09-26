use std::fmt::Display;

/// Error type for when attempting to construct a DLX [`Matrix`][super::Matrix].
#[derive(Debug, Clone)]
pub struct BuildError {
    kind: BuildErrorKind,
}

impl BuildError {
    pub const fn kind(&self) -> BuildErrorKind {
        self.kind
    }
}

impl Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self.kind {
            BuildErrorKind::ColLimit => "matrix overflowed maximum number of columns",
            BuildErrorKind::RowLimit => "matrix overflowed maximum number of rows",
            BuildErrorKind::NodeLimit => "matrix overflowed maximum number of nodes",
        })
    }
}

impl std::error::Error for BuildError {}

/// The kind of error that caused [`Matrix`][super::Matrix] construction to fail.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum BuildErrorKind {
    ColLimit,
    RowLimit,
    NodeLimit,
}

impl BuildError {
    pub(super) const fn col_limit() -> Self {
        Self { kind: BuildErrorKind::ColLimit }
    }

    pub(super) const fn row_limit() -> Self {
        Self { kind: BuildErrorKind::RowLimit }
    }

    pub(super) const fn node_limit() -> Self {
        Self { kind: BuildErrorKind::NodeLimit }
    }
}
