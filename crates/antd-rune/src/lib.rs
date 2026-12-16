//! `antd-rune`: Native GPU-rendered Ant Design (v5/v6) component library for `anomalyco/rune`.

#![forbid(unsafe_code)]

pub mod app_root {
    //! `AntApp` re-export plus `AppFeedback` (under `feedback` feature).

    pub use antd_primitives::app_root::{
        AntApp, configure_cx, default_font_families, default_font_smoothing,
    };
    #[cfg(feature = "feedback")]
    pub use antd_widgets::feedback::{AppFeedback, AppModalDialog};
}

#[cfg(feature = "desktop")]
pub use antd_desktop as desktop;
#[cfg(feature = "pro")]
pub use antd_pro_kit as pro;

#[cfg(feature = "data-display")]
pub use antd_widgets::data_display;
#[cfg(feature = "data-entry")]
pub use antd_widgets::data_entry;
#[cfg(feature = "feedback")]
pub use antd_widgets::feedback;
#[cfg(feature = "general")]
pub use antd_widgets::general;
#[cfg(feature = "__widgets")]
pub use antd_widgets::icons;
#[cfg(not(feature = "__widgets"))]
pub use antd_primitives::icons;
#[cfg(feature = "layout")]
pub use antd_widgets::layout;
#[cfg(feature = "navigation")]
pub use antd_widgets::navigation;
#[cfg(feature = "other")]
pub use antd_widgets::other;

pub use antd_primitives::{context, host, motion, overlay, primitives, store, wave};
#[cfg(any(test, feature = "testing"))]
pub use antd_primitives::testing;
pub use antd_tokens::{breakpoint, calendar, locale, types};

pub mod theme {
    //! Ant Design v5/v6 design tokens and context/element extension traits (`AntThemeExt`,
    //! `ConfigProviderCtxExt`, `RenderEmptyHook`).

    pub use antd_primitives::theme_ext::{AntThemeExt, ConfigProviderCtxExt, RenderEmptyHook};
    pub use antd_tokens::theme::*;
}

pub use antd_tokens::{
    Breakpoint, CalendarDate, ScreenMap, TimeValue, active_breakpoints, alpha_over,
};
pub use app_root::{AntApp, configure_cx, default_font_families, default_font_smoothing};
#[cfg(feature = "feedback")]
pub use app_root::{AppFeedback, AppModalDialog};
pub use context::{FieldScope, UiCtx};
#[cfg(feature = "data-display")]
pub use data_display::*;
#[cfg(feature = "data-entry")]
pub use data_entry::*;
#[cfg(feature = "desktop")]
pub use desktop::*;
#[cfg(feature = "feedback")]
pub use feedback::*;
#[cfg(feature = "general")]
pub use general::*;
#[cfg(feature = "native-host")]
pub use host::native::{NativeHost, RuneNativeHost};
pub use host::{
    ClipboardData, ClipboardProvider, DesktopHost, FileDialogOptions, FileDialogProvider,
    FileDropHooks, FileFilter, HeadlessHost, HostState, NoopHost, WindowAction,
    WindowControlProvider,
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
#[cfg(feature = "pro")]
pub use pro::{
    CrudModalLocale, CrudToolbar, ProBulkAction, ProLocale, ProLocaleExt, ProToolbar,
    ProToolbarLocale, ProToolbarSnapshot, ProToolbarTag, ProToolbarViewOption, SchemaField,
    SchemaFieldError, SchemaFieldKind, SchemaForm, SchemaFormLocale, SchemaFormValues,
    SchemaValidatorFn, SchemaValue,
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
        AntApp, configure_cx, default_font_families, default_font_smoothing,
    };
    #[cfg(feature = "feedback")]
    pub use crate::app_root::AppFeedback;
    pub use crate::context::{FieldScope, UiCtx};
    #[cfg(feature = "data-display")]
    pub use crate::data_display::*;
    #[cfg(feature = "data-entry")]
    pub use crate::data_entry::*;
    #[cfg(feature = "desktop")]
    pub use crate::desktop::*;
    #[cfg(feature = "feedback")]
    pub use crate::feedback::*;
    #[cfg(feature = "general")]
    pub use crate::general::*;
    #[cfg(feature = "native-host")]
    pub use crate::host::native::{NativeHost, RuneNativeHost};
    pub use crate::host::{
        ClipboardData, ClipboardProvider, DesktopHost, FileDialogOptions, FileDialogProvider,
        FileDropHooks, FileFilter, HeadlessHost, HostState, WindowAction, WindowControlProvider,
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
    #[cfg(feature = "pro")]
    pub use crate::pro::{
        CrudModalLocale, CrudToolbar, ProBulkAction, ProLocale, ProLocaleExt, ProToolbar,
        ProToolbarLocale, ProToolbarSnapshot, ProToolbarTag, ProToolbarViewOption, SchemaField,
        SchemaFieldError, SchemaFieldKind, SchemaForm, SchemaFormLocale, SchemaFormValues,
        SchemaValidatorFn, SchemaValue,
    };
    pub use crate::store::WidgetStore;
    pub use crate::theme::{
        AntTheme, AntThemeExt, ConfigProvider, ConfigProviderCtxExt, CustomToken, DensityProfile,
        RenderEmptyHook, SeedToken, ThemeAlgorithm, ThemeConfig, ThemeExtensions,
    };
    pub use crate::types::{ComponentSize, Placement, PresetColor, ValidateStatus, Variant, hex, rgba};
    pub use crate::{Breakpoint, CalendarDate, ScreenMap, TimeValue, active_breakpoints};
}
