//! `antd-rune`: Native GPU-rendered Ant Design (v5/v6) component library for `anomalyco/rune`.

#![forbid(unsafe_code)]

pub mod app_root;
pub mod data_display;
pub mod data_entry;
pub use antd_desktop as desktop;
pub mod feedback;
pub mod general;
pub mod icons;
pub mod layout;
pub mod navigation;
pub mod other;

pub use antd_primitives::{context, host, motion, overlay, primitives, store, wave};
#[cfg(any(test, feature = "testing"))]
pub use antd_primitives::testing;
pub use antd_tokens::{locale, types};

pub mod theme {
    //! Ant Design v5/v6 design tokens and context/element extension traits (`AntThemeExt`,
    //! `ConfigProviderCtxExt`, `RenderEmptyHook`).

    pub use antd_primitives::theme_ext::{AntThemeExt, ConfigProviderCtxExt, RenderEmptyHook};
    pub use antd_tokens::theme::*;
}

pub use app_root::{
    AntApp, AppFeedback, AppModalDialog, configure_cx, default_font_families, default_font_smoothing,
};
pub use context::{FieldScope, UiCtx};
pub use data_display::*;
pub use data_entry::*;
pub use antd_desktop::*;
pub use feedback::*;
pub use general::*;
pub use host::{
    ClipboardProvider, DesktopHost, FileDialogOptions, FileDialogProvider, FileFilter,
    HeadlessHost, NoopHost, WindowAction, WindowControlProvider,
};
pub use icons::AntIcon;
pub use layout::*;
pub use locale::{AntLocale, CustomLocale, LocaleExtensions};
pub use motion::{SLIDE_DURATION, SLIDE_EASING, slide_anim};
pub use navigation::*;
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

pub mod prelude {
    pub use crate::app_root::{
        AntApp, AppFeedback, configure_cx, default_font_families, default_font_smoothing,
    };
    pub use crate::context::{FieldScope, UiCtx};
    pub use crate::data_display::*;
    pub use crate::data_entry::*;
    pub use antd_desktop::*;
    pub use crate::feedback::*;
    pub use crate::general::*;
    pub use crate::host::{
        ClipboardProvider, DesktopHost, FileDialogOptions, FileDialogProvider, FileFilter,
        HeadlessHost, WindowAction, WindowControlProvider,
    };
    pub use crate::icons::{self, AntIcon};
    pub use crate::layout::*;
    pub use crate::locale::{AntLocale, CustomLocale, LocaleExtensions};
    pub use crate::motion::{SLIDE_DURATION, SLIDE_EASING, slide_anim};
    pub use crate::navigation::*;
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
}
