//! `antd-primitives`: Core Rune UI context, 4-tier overlay collector, frame-GC `WidgetStore`,
//! pure-Rust `DesktopHost`, motion & wave primitives, core icon primitives, reusable
//! `FieldChrome`/`PopupFrame`/`SelectionModel`/`DragSession`/`Slot`/`IconSource` primitives,
//! and headless testing harness.
//!
//! # Authoring a Custom Extension Widget
//!
//! External crates depend only on `antd-tokens`, `antd-primitives`, and `rune` — zero
//! private coupling or upstream widget bloat:
//!
//! ```rust
//! use std::rc::Rc;
//! use antd_primitives::icons::{AntIcon, CHECK, DOWN, FILTER};
//! use antd_primitives::locale::is_zh_cn_tag;
//! use antd_primitives::{NoopHost, prelude::*};
//! use rune::{Color, Cursor, El, row, text};
//!
//! #[derive(Clone, Debug, PartialEq)]
//! struct ScopeBadgeTokens {
//!     surface: Color,
//!     accent: Color,
//!     radius: f32,
//! }
//!
//! impl CustomToken for ScopeBadgeTokens {
//!     fn derive(theme: &AntTheme) -> Self {
//!         Self {
//!             surface: if theme.dark { theme.color_bg_elevated } else { theme.color_bg_container },
//!             accent: theme.primary.base,
//!             radius: theme.border_radius_lg,
//!         }
//!     }
//! }
//!
//! #[derive(Clone, Debug, PartialEq, Eq)]
//! struct ScopePickerLocale {
//!     placeholder: String,
//!     empty_text: String,
//! }
//!
//! impl CustomLocale for ScopePickerLocale {
//!     fn for_locale(lang_tag: &str) -> Self {
//!         if is_zh_cn_tag(lang_tag) {
//!             Self {
//!                 placeholder: "请选择作用域".into(),
//!                 empty_text: "暂无选项".into(),
//!             }
//!         } else {
//!             Self {
//!                 placeholder: "Select scope".into(),
//!                 empty_text: "No options".into(),
//!             }
//!         }
//!     }
//! }
//!
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! enum ScopePickerPart {
//!     Trigger,
//!     Popup,
//!     OptionRow,
//! }
//!
//! struct ScopePicker {
//!     key: String,
//!     options: Vec<Slot>,
//!     variant: Variant,
//!     placeholder: Option<String>,
//!     prefix_icon: Option<IconSource>,
//!     parts: PartModifiers<ScopePickerPart>,
//! }
//!
//! impl ScopePicker {
//!     fn new(key: impl Into<String>, options: Vec<Slot>) -> Self {
//!         Self {
//!             key: key.into(),
//!             options,
//!             variant: Variant::Outlined,
//!             placeholder: None,
//!             prefix_icon: None,
//!             parts: PartModifiers::new(),
//!         }
//!     }
//!
//!     fn variant(mut self, variant: Variant) -> Self {
//!         self.variant = variant;
//!         self
//!     }
//!
//!     fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self {
//!         self.prefix_icon = Some(icon.into());
//!         self
//!     }
//!
//!     fn parts(mut self, parts: PartModifiers<ScopePickerPart>) -> Self {
//!         self.parts = parts;
//!         self
//!     }
//!
//!     fn build(self, cx: &UiCtx) -> El {
//!         let theme = cx.theme();
//!         let ext_tokens = cx.theme_ext::<ScopeBadgeTokens>();
//!         let ext_locale = cx.locale_ext::<ScopePickerLocale>();
//!         let placeholder = self.placeholder.unwrap_or_else(|| ext_locale.placeholder.clone());
//!
//!         let ctrl = PopupTriggerController::new(&self.key).mode(PopupTriggerMode::Click);
//!         let is_open = ctrl.is_open(cx, None);
//!         let selection: SelectionModel = cx.store().resolve_state(
//!             cx.scope(),
//!             &format!("{}/sel", self.key),
//!             None,
//!             SelectionModel::single,
//!         );
//!         let selected_idx = selection.selected().iter().next().copied();
//!
//!         let trigger_key = format!("{}/trigger", self.key);
//!         let label_el = match selected_idx.and_then(|i| self.options.get(i)) {
//!             Some(slot) => slot.render_el(cx),
//!             None => text(placeholder).font(theme.font_base()).color(theme.color_text_placeholder),
//!         };
//!
//!         let mut trigger = row()
//!             .key(trigger_key.clone())
//!             .w_fit()
//!             .h(theme.control_height)
//!             .px(11.0)
//!             .gap(6.0)
//!             .center_y()
//!             .cursor(Cursor::Pointer)
//!             .focusable(true)
//!             .keyboard_focus_only();
//!         if let Some(icon) = self.prefix_icon {
//!             trigger = trigger.child(AntIcon::new(icon).size(14.0).color(ext_tokens.accent).build(cx));
//!         }
//!         trigger = trigger
//!             .child(label_el)
//!             .child(AntIcon::new(&DOWN).size(12.0).color(theme.color_text_quaternary).build(cx));
//!         trigger = PopupFrame::attach_trigger_width_observer(trigger, cx, &trigger_key, is_open);
//!         trigger = ctrl.attach_trigger(cx, trigger, is_open, false);
//!         trigger = FieldChrome::new(&trigger_key)
//!             .variant(self.variant)
//!             .focused(is_open)
//!             .track_focus_within(false)
//!             .apply(trigger, cx);
//!         trigger = self.parts.apply_part(ScopePickerPart::Trigger, trigger, theme);
//!
//!         if is_open {
//!             let close = ctrl.close_handler(cx, false, None);
//!             let mut popup = PopupFrame::new(format!("{}/popup", self.key), &trigger_key)
//!                 .width_mode(PopupWidthMode::MinTrigger)
//!                 .radius(ext_tokens.radius)
//!                 .bg(ext_tokens.surface)
//!                 .preserve_focus_on_press(true)
//!                 .on_close(close);
//!             for (idx, opt) in self.options.iter().enumerate() {
//!                 let active = selected_idx == Some(idx);
//!                 let row_el = row()
//!                     .key(format!("{}/opt-{idx}", self.key))
//!                     .w_full()
//!                     .h(theme.control_height)
//!                     .px(8.0)
//!                     .center_y()
//!                     .justify_between()
//!                     .preserve_focus_on_press(true)
//!                     .keyboard_focus_only()
//!                     .child(opt.render_el(cx))
//!                     .children(active.then(|| AntIcon::new(&CHECK).size(12.0).color(ext_tokens.accent).build(cx)));
//!                 popup = popup.child(self.parts.apply_part(ScopePickerPart::OptionRow, row_el, theme));
//!             }
//!             if self.options.is_empty() {
//!                 popup = popup.child(text(ext_locale.empty_text.clone()).font(theme.font_sm()));
//!             }
//!             cx.push_popup(self.parts.apply_part(ScopePickerPart::Popup, popup.build(cx), theme));
//!         }
//!         self.parts.apply_root(trigger, theme)
//!     }
//! }
//!
//! let theme = ConfigProvider::new()
//!     .dark(true)
//!     .density(DensityProfile::IdeDense)
//!     .register_token::<ScopeBadgeTokens>()
//!     .resolve();
//! let store = WidgetStore::new();
//! let host: Rc<dyn DesktopHost> = Rc::new(NoopHost);
//! let cx = UiCtx::new(theme, AntLocale::zh_cn(), store, host);
//!
//! assert_eq!(cx.locale_ext::<ScopePickerLocale>().placeholder, "请选择作用域");
//! assert!(cx.theme().extensions.contains::<ScopeBadgeTokens>());
//!
//! let custom_loc = AntLocale::zh_cn().with_ext(ScopePickerLocale {
//!     placeholder: "自定义占位".into(),
//!     empty_text: "空".into(),
//! });
//! let scoped_cx = cx.with_locale(custom_loc).with_scope("toolbar");
//! assert_eq!(scoped_cx.locale_ext::<ScopePickerLocale>().placeholder, "自定义占位");
//!
//! let picker = ScopePicker::new("scope", vec![Slot::from("Production"), Slot::from("Staging")])
//!     .variant(Variant::Filled)
//!     .prefix_icon(&FILTER)
//!     .parts(PartModifiers::new().map_root(|el, t| el.radius(t.border_radius_lg)))
//!     .build(&scoped_cx);
//! let _app: El = AntApp::new(picker).build(&scoped_cx);
//! ```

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
    ClipboardData, ClipboardProvider, DesktopHost, FileDialogOptions, FileDialogProvider,
    FileDropHooks, FileFilter, HeadlessHost, HostState, NoopHost, WindowAction,
    WindowControlProvider,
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
