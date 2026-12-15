//! `antd-tokens`: Pure-Rust Ant Design (v5/v6) design tokens, density profiles,
//! i18n locales, responsive breakpoints, and calendar/time value math.

#![forbid(unsafe_code)]

pub mod breakpoint;
pub mod calendar;
pub mod locale;
pub mod prelude;
pub mod theme;
pub mod types;

pub use breakpoint::{Breakpoint, ScreenMap, active_breakpoints};
pub use calendar::{CalendarDate, TimeValue};
pub use locale::{AntLocale, CustomLocale, LocaleExtensions, is_zh_cn_tag};
pub use theme::{
    AntTheme, ColorRamp, ComponentTokenOverrides, ConfigProvider, CustomToken, DensityMetrics,
    DensityProfile, OpaqueHook, ResolvedComponentTokens, SeedToken, ThemeAlgorithm, ThemeConfig,
    ThemeExtensionRegistry, ThemeExtensions, generate_palette, hsv_to_rgb, rgb_to_hsv,
};
pub use types::{
    ComponentSize, Placement, PresetColor, SRGB_U8_TO_LINEAR, ValidateStatus, Variant, alpha_over,
    hex, linear_to_srgb, mix, parse_hex, relative_luminance, rgba, srgb_to_linear, to_hex,
};
