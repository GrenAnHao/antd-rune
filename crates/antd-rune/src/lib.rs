//! `antd-rune`: Native GPU-rendered Ant Design (v5/v6) component library for `anomalyco/rune`.

#![forbid(unsafe_code)]

pub mod app_root;
pub mod data_display;
pub mod data_entry;
pub mod feedback;
pub mod general;
pub mod icons;
pub mod layout;
pub mod locale;
pub mod motion;
pub mod navigation;
pub mod other;
pub mod overlay;
pub mod theme;
pub mod types;
pub mod wave;

pub use app_root::{AntApp, configure_cx, default_font_families, default_font_smoothing};
pub use data_display::*;
pub use data_entry::*;
pub use feedback::*;
pub use general::*;
pub use icons::AntIcon;
pub use layout::*;
pub use locale::{AntLocale, CustomLocale, LocaleExtensions};
pub use motion::{SLIDE_DURATION, SLIDE_EASING, slide_anim};
pub use navigation::*;
pub use other::*;
pub use overlay::OverlayLayer;
pub use theme::{
    AntTheme, ColorRamp, ComponentTokenOverrides, ConfigProvider, ResolvedComponentTokens, SeedToken,
    ThemeAlgorithm, ThemeConfig, generate_palette,
};
pub use types::{
    ComponentSize, Placement, PresetColor, ValidateStatus, Variant, hex, mix, parse_hex,
    relative_luminance, rgba, to_hex,
};

pub mod prelude {
    pub use crate::app_root::{AntApp, configure_cx, default_font_families, default_font_smoothing};
    pub use crate::data_display::*;
    pub use crate::data_entry::*;
    pub use crate::feedback::*;
    pub use crate::general::*;
    pub use crate::icons::{self, AntIcon};
    pub use crate::layout::*;
    pub use crate::locale::{AntLocale, CustomLocale, LocaleExtensions};
    pub use crate::motion::{SLIDE_DURATION, SLIDE_EASING, slide_anim};
    pub use crate::navigation::*;
    pub use crate::other::*;
    pub use crate::overlay::OverlayLayer;
    pub use crate::theme::{AntTheme, ConfigProvider, SeedToken, ThemeAlgorithm, ThemeConfig};
    pub use crate::types::{ComponentSize, Placement, PresetColor, ValidateStatus, Variant, hex, rgba};
}
