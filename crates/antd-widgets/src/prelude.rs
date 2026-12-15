//! Convenience prelude for `antd-widgets`, re-exporting enabled component categories alongside
//! `antd-primitives` and `antd-tokens`.

pub use crate::app_root::{AntApp, configure_cx, default_font_families, default_font_smoothing};
#[cfg(feature = "feedback")]
pub use crate::app_root::AppFeedback;
pub use crate::context::{FieldScope, UiCtx};
#[cfg(feature = "data-display")]
pub use crate::data_display::*;
#[cfg(feature = "data-entry")]
pub use crate::data_entry::*;
#[cfg(feature = "feedback")]
pub use crate::feedback::*;
#[cfg(feature = "general")]
pub use crate::general::*;
pub use crate::host::{
    ClipboardProvider, DesktopHost, FileDialogOptions, FileDialogProvider, FileFilter,
    HeadlessHost, WindowAction, WindowControlProvider,
};
pub use crate::icons::{self, AntIcon};
#[cfg(feature = "layout")]
pub use crate::layout::*;
pub use crate::locale::{AntLocale, CustomLocale, LocaleExtensions};
pub use crate::motion::{SLIDE_DURATION, SLIDE_EASING, slide_anim};
#[cfg(feature = "navigation")]
pub use crate::navigation::*;
#[cfg(feature = "other")]
pub use crate::other::*;
pub use crate::overlay::{
    OverlayCollector, OverlayLayer, OverlaySink, OverlaySlice, OverlayTier,
};
pub use crate::primitives::{
    CircularArc, CircularArcCap, ConcentricRing, DragAxis, DragOutcome, DragSession,
    DrawerEdge, DrawerTransition, FieldChrome, FieldChromePalette, IconSource, ModalTransition,
    MotionPrimitives, OpenChangeFn, PartModifierFn, PartModifiers, PopupFrame,
    PopupTriggerController, PopupTriggerMode, PopupTriggerState, PopupWidthMode,
    SelectionKeyOutcome, SelectionMode, SelectionModel, Slot,
};
pub use crate::store::WidgetStore;
pub use crate::theme::{
    AntTheme, AntThemeExt, ConfigProvider, ConfigProviderCtxExt, CustomToken, DensityProfile,
    RenderEmptyHook, SeedToken, ThemeAlgorithm, ThemeConfig, ThemeExtensions,
};
pub use crate::types::{ComponentSize, Placement, PresetColor, ValidateStatus, Variant, hex, rgba};
