//! Ant Design v5/v6 token engine (`SeedToken` -> `MapToken` -> `AliasToken` -> `ComponentTokens`).

pub mod algorithm;
pub mod density;
pub mod ext;
pub mod palette;
pub mod seed;
pub mod token;

pub use algorithm::ThemeAlgorithm;
pub use density::{DensityMetrics, DensityProfile};
pub use ext::{CustomToken, ThemeExtensionRegistry, ThemeExtensions};
pub use palette::{ColorRamp, generate_palette, hsv_to_rgb, rgb_to_hsv};
pub use seed::{ComponentTokenOverrides, SeedToken, ThemeConfig};
pub use token::{AntTheme, ConfigProvider, OpaqueHook, ResolvedComponentTokens};
