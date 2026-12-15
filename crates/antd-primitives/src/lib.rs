//! `antd-primitives`: Core Rune UI context, 4-tier overlay collector, frame-GC `WidgetStore`,
//! pure-Rust `DesktopHost`, motion & wave primitives, core icon primitives, reusable
//! `FieldChrome`/`PopupFrame`/`SelectionModel`/`DragSession`/`Slot`/`IconSource` primitives,
//! and headless testing harness.

#![forbid(unsafe_code)]

pub use antd_tokens::{breakpoint, calendar, locale, theme, types};

pub mod app_root;
pub mod circular_arc;
pub mod context;
pub mod core_icons;
pub mod drawer;
pub mod host;
pub mod icons;
pub mod motion;
pub mod overlay;
pub mod prelude;
pub mod primitives;
pub mod store;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod theme_ext;
pub mod wave;

pub use antd_tokens::{
    AntLocale, AntTheme, Breakpoint, CalendarDate, ColorRamp, ComponentSize,
    ComponentTokenOverrides, ConfigProvider, CustomLocale, CustomToken, DensityMetrics,
    DensityProfile, LocaleExtensions, OpaqueHook, Placement, PresetColor, ResolvedComponentTokens,
    ScreenMap, SeedToken, ThemeAlgorithm, ThemeConfig, ThemeExtensions, TimeValue, ValidateStatus,
    Variant, active_breakpoints, alpha_over, generate_palette, hex, mix, parse_hex,
    relative_luminance, rgba, to_hex,
};
pub use app_root::{AntApp, configure_cx, default_font_families, default_font_smoothing};
pub use context::{FieldScope, UiCtx};
pub use drawer::DrawerPlacement;
pub use host::{
    ClipboardProvider, DesktopHost, FileDialogOptions, FileDialogProvider, FileFilter,
    HeadlessHost, NoopHost, WindowAction, WindowControlProvider,
};
pub use icons::AntIcon;
pub use motion::{SLIDE_DURATION, SLIDE_EASING, slide_anim};
pub use overlay::{OverlayCollector, OverlayLayer, OverlaySink, OverlaySlice, OverlayTier};
pub use primitives::{
    CircularArc, CircularArcCap, ConcentricRing, DragAxis, DragOutcome, DragSession,
    DrawerEdge, DrawerTransition, FieldChrome, FieldChromePalette, IconSource, ModalTransition,
    MotionPrimitives, OpenChangeFn, PartModifierFn, PartModifiers, PopupFrame,
    PopupTriggerController, PopupTriggerMode, PopupTriggerState, PopupWidthMode,
    SelectionKeyOutcome, SelectionMode, SelectionModel, Slot,
};
pub use store::WidgetStore;
pub use theme_ext::{AntThemeExt, ConfigProviderCtxExt, RenderEmptyHook};
