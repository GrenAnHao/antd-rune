//! Composable Ant Design theme algorithms: `Default`, `Dark`, and `Compact`.

/// Theme derivation algorithms matching Ant Design `theme.defaultAlgorithm`, `darkAlgorithm`,
/// and `compactAlgorithm` (composable in a slice or `Vec`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemeAlgorithm {
    #[default]
    Default,
    Dark,
    Compact,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct AlgorithmFlags {
    pub dark: bool,
    pub compact: bool,
}

impl AlgorithmFlags {
    pub(crate) fn from_slice(algorithms: &[ThemeAlgorithm]) -> Self {
        let mut dark = false;
        let mut compact = false;
        for alg in algorithms {
            match alg {
                ThemeAlgorithm::Default => {}
                ThemeAlgorithm::Dark => dark = true,
                ThemeAlgorithm::Compact => compact = true,
            }
        }
        Self { dark, compact }
    }
}
