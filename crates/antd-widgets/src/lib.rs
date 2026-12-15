//! `antd-widgets`: All 71 standard Ant Design (v5/v6) components and SVG icon catalog built on
//! `antd-tokens` and `antd-primitives`, with acyclic category Cargo feature gating.

#![forbid(unsafe_code)]

pub use antd_primitives::{
    circular_arc, context, core_icons, drawer, host, motion, overlay, primitives, store, wave,
};
#[cfg(any(test, feature = "testing"))]
pub use antd_primitives::testing;
pub use antd_tokens::{breakpoint, calendar, locale, types};

pub mod theme {
    //! Ant Design v5/v6 design tokens and context/element extension traits (`AntThemeExt`,
    //! `ConfigProviderCtxExt`, `RenderEmptyHook`).

    pub use antd_primitives::theme_ext::{AntThemeExt, ConfigProviderCtxExt, RenderEmptyHook};
    pub use antd_tokens::theme::*;
}

pub mod app_root;
#[cfg(any(feature = "data-display", feature = "__tag", feature = "__tooltip"))]
pub mod data_display;
#[cfg(any(feature = "data-entry", feature = "__choice"))]
pub mod data_entry;
#[cfg(feature = "feedback")]
pub mod feedback;
#[cfg(feature = "general")]
pub mod general;
pub mod icons;
#[cfg(feature = "layout")]
pub mod layout;
#[cfg(any(feature = "navigation", feature = "__pagination"))]
pub mod navigation;
#[cfg(feature = "other")]
pub mod other;
pub mod prelude;

pub use app_root::{AntApp, configure_cx, default_font_families, default_font_smoothing};
#[cfg(feature = "feedback")]
pub use app_root::{AppFeedback, AppModalDialog};
pub use context::{FieldScope, UiCtx};
#[cfg(feature = "data-display")]
pub use data_display::*;
#[cfg(feature = "data-entry")]
pub use data_entry::*;
#[cfg(feature = "feedback")]
pub use feedback::*;
#[cfg(feature = "general")]
pub use general::*;
pub use host::{
    ClipboardProvider, DesktopHost, FileDialogOptions, FileDialogProvider, FileFilter,
    HeadlessHost, NoopHost, WindowAction, WindowControlProvider,
};
pub use icons::AntIcon;
#[cfg(feature = "layout")]
pub use layout::*;
pub use locale::{AntLocale, CustomLocale, LocaleExtensions};
pub use motion::{SLIDE_DURATION, SLIDE_EASING, slide_anim};
#[cfg(feature = "navigation")]
pub use navigation::*;
#[cfg(feature = "other")]
pub use other::*;
pub use overlay::{OverlayCollector, OverlayLayer, OverlaySink, OverlaySlice, OverlayTier};
pub use primitives::{
    CircularArc, CircularArcCap, ConcentricRing, DragAxis, DragOutcome, DragSession,
    DrawerEdge, DrawerTransition, FieldChrome, FieldChromePalette, IconSource, ModalTransition,
    MotionPrimitives, OpenChangeFn, PartModifierFn, PartModifiers, PopupFrame,
    PopupTriggerController, PopupTriggerMode, PopupTriggerState, PopupWidthMode,
    SelectionKeyOutcome, SelectionMode, SelectionModel, Slot,
};
pub use store::WidgetStore;
pub use theme::{
    AntTheme, AntThemeExt, ColorRamp, ComponentTokenOverrides, ConfigProvider,
    ConfigProviderCtxExt, CustomToken, DensityProfile, RenderEmptyHook, ResolvedComponentTokens,
    SeedToken, ThemeAlgorithm, ThemeConfig, ThemeExtensions, generate_palette,
};
pub use types::{
    ComponentSize, Placement, PresetColor, ValidateStatus, Variant, hex, mix, parse_hex,
    relative_luminance, rgba, to_hex,
};
