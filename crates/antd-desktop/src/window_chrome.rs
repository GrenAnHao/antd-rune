//! Custom frameless window chrome (`TitleBar` and `WindowFrame`) for desktop applications.
//!
//! Renders platform-styled window caption controls ([`CaptionStyle::Windows`] on the right,
//! [`CaptionStyle::MacOs`] traffic lights on the left, or [`CaptionStyle::Auto`] based on target
//! OS), a sibling `drag_spacer` that emits [`WindowAction::StartDrag`] without intercepting
//! interactive `leading`, `center`, or `trailing` slots, active/inactive window contrast tinting,
//! and lazy localization via [`DesktopLocale::window_chrome`](crate::locale::DesktopLocale::window_chrome).
//!
//! # Example
//!
//! ```rust
//! use antd_desktop::prelude::*;
//! use antd_desktop::window_chrome::{CaptionStyle, TitleBar, WindowFrame};
//! use rune::text;
//!
//! let cx = UiCtx::standalone(&AntTheme::light());
//! let title_bar = TitleBar::new("main-titlebar")
//!     .title("Workspace")
//!     .caption_style(CaptionStyle::Windows)
//!     .focused(true);
//!
//! let _frame = WindowFrame::new("main-window")
//!     .title_bar(title_bar)
//!     .body(text("Content"))
//!     .build(&cx);
//! ```

use std::rc::Rc;

use rune::{BoolHandler, Color, Cursor, Drag, El, Phase, StateAccess, TextStyle, Tx, TxHandler, col, el, row};

use antd_primitives::context::UiCtx;
use antd_primitives::host::WindowAction;
use antd_primitives::icons::{AntIcon, CLOSE, COMPRESS, EXPAND, MINUS};
use antd_primitives::primitives::{IconSource, PartModifiers, Slot};
use antd_tokens::theme::{AntTheme, DensityProfile};
use antd_tokens::types::hex;

use crate::locale::DesktopLocale;

/// Platform caption button presentation style for [`TitleBar`] and [`WindowFrame`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CaptionStyle {
    /// Resolves to [`Self::MacOs`] on macOS targets and [`Self::Windows`] elsewhere.
    #[default]
    Auto,
    /// Right-aligned Windows 10/11 caption buttons (`Minimize`, `Maximize/Restore`, `Close`).
    Windows,
    /// Left-aligned macOS traffic-light circles (`Close`, `Minimize`, `Maximize/Zoom`).
    MacOs,
    /// Hides built-in platform caption buttons so callers can supply custom controls.
    None,
}

impl CaptionStyle {
    /// Resolves [`Self::Auto`] into a concrete platform style.
    pub const fn resolve(self) -> Self {
        match self {
            Self::Auto if cfg!(target_os = "macos") => Self::MacOs,
            Self::Auto => Self::Windows,
            other => other,
        }
    }
}

/// Semantic sub-part identifiers for [`TitleBar`] and [`WindowFrame`] customization via
/// [`PartModifiers<WindowChromePart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WindowChromePart {
    Root,
    TitleBar,
    DragSpacer,
    Leading,
    Center,
    Trailing,
    CaptionControls,
    MinimizeButton,
    MaximizeButton,
    CloseButton,
    Body,
}

/// Type-erased callback invoked when a titlebar drag or caption button emits a [`WindowAction`].
pub type WindowActionFn = Rc<dyn Fn(StateAccess<'_>, WindowAction, &mut Tx)>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct TitleBarRtState {
    maximized: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WindowFocusRtState {
    focused: bool,
}

impl Default for WindowFocusRtState {
    fn default() -> Self {
        Self { focused: true }
    }
}

fn win_caption_btn(
    key: String,
    tip: &str,
    w: f32,
    h: f32,
    hover_bg: Color,
    press_bg: Color,
    hover_group: bool,
    handler: TxHandler,
    glyph: El,
) -> El {
    let mut btn = el()
        .key(key)
        .role("button")
        .label(tip.to_owned())
        .help(tip.to_owned())
        .w(w)
        .h(h)
        .center()
        .fill(Color::TRANSPARENT)
        .hover_fill(hover_bg)
        .press_fill(press_bg)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .press_on_return()
        .on_press(handler)
        .child(glyph);
    if hover_group {
        btn = btn.hover_group_pointer();
    }
    btn
}

fn mac_traffic_dot(
    key: String,
    tip: &str,
    bg: Color,
    handler: TxHandler,
    glyph: El,
) -> El {
    let circle = el()
        .w(12.0)
        .h(12.0)
        .radius(6.0)
        .fill(bg)
        .center()
        .child(glyph);
    el().key(key)
        .role("button")
        .label(tip.to_owned())
        .help(tip.to_owned())
        .w(14.0)
        .h(14.0)
        .center()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .press_on_return()
        .on_press(handler)
        .child(circle)
}

/// Customizable desktop title bar with isolated interactive slots, a sibling drag spacer,
/// platform caption controls, focus/unfocused tinting, and lazy `DesktopLocale` tooltips.
pub struct TitleBar {
    key: String,
    title: Option<Slot>,
    icon: Option<IconSource>,
    leading: Option<Slot>,
    center: Option<Slot>,
    trailing: Option<Slot>,
    caption_style: CaptionStyle,
    focused: Option<bool>,
    maximized: Option<bool>,
    minimizable: bool,
    maximizable: bool,
    closable: bool,
    double_click_maximize: bool,
    height: Option<f32>,
    bg: Option<Color>,
    unfocused_bg: Option<Color>,
    show_bottom_border: bool,
    minimize_tooltip: Option<String>,
    maximize_tooltip: Option<String>,
    restore_tooltip: Option<String>,
    close_tooltip: Option<String>,
    on_action: Option<WindowActionFn>,
    parts: PartModifiers<WindowChromePart>,
}

impl TitleBar {
    /// Creates a new [`TitleBar`] keyed `key` with [`CaptionStyle::Auto`] and default caption controls.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: None,
            icon: None,
            leading: None,
            center: None,
            trailing: None,
            caption_style: CaptionStyle::Auto,
            focused: None,
            maximized: None,
            minimizable: true,
            maximizable: true,
            closable: true,
            double_click_maximize: false,
            height: None,
            bg: None,
            unfocused_bg: None,
            show_bottom_border: true,
            minimize_tooltip: None,
            maximize_tooltip: None,
            restore_tooltip: None,
            close_tooltip: None,
            on_action: None,
            parts: PartModifiers::new(),
        }
    }

    /// Title / icon / leading / center / trailing slots and caption style.
    pub fn title(mut self, title: impl Into<Slot>) -> Self { self.title = Some(title.into()); self }
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self { self.icon = Some(icon.into()); self }
    pub fn leading(mut self, slot: impl Into<Slot>) -> Self { self.leading = Some(slot.into()); self }
    pub fn center(mut self, slot: impl Into<Slot>) -> Self { self.center = Some(slot.into()); self }
    pub fn trailing(mut self, slot: impl Into<Slot>) -> Self { self.trailing = Some(slot.into()); self }
    pub fn caption_style(mut self, style: CaptionStyle) -> Self { self.caption_style = style; self }
    /// Controls active/unfocused window contrast tinting (when omitted on root `WindowFrame`, tracks `on_window_focus`).
    pub fn focused(mut self, focused: bool) -> Self { self.focused = Some(focused); self }
    /// Controlled maximized state (renders Restore when `true`, Maximize when `false`).
    pub fn maximized(mut self, maximized: bool) -> Self { self.maximized = Some(maximized); self }
    pub fn minimizable(mut self, enabled: bool) -> Self { self.minimizable = enabled; self }
    pub fn maximizable(mut self, enabled: bool) -> Self { self.maximizable = enabled; self }
    pub fn closable(mut self, enabled: bool) -> Self { self.closable = enabled; self }
    pub fn double_click_maximize(mut self, enabled: bool) -> Self { self.double_click_maximize = enabled; self }
    pub fn height(mut self, height: f32) -> Self {
        if height.is_finite() && height > 0.0 { self.height = Some(height); }
        self
    }
    pub fn bg(mut self, color: Color) -> Self { self.bg = Some(color); self }
    pub fn unfocused_bg(mut self, color: Color) -> Self { self.unfocused_bg = Some(color); self }
    pub fn show_bottom_border(mut self, show: bool) -> Self { self.show_bottom_border = show; self }
    pub fn minimize_tooltip(mut self, text: impl Into<String>) -> Self { self.minimize_tooltip = Some(text.into()); self }
    pub fn maximize_tooltip(mut self, text: impl Into<String>) -> Self { self.maximize_tooltip = Some(text.into()); self }
    pub fn restore_tooltip(mut self, text: impl Into<String>) -> Self { self.restore_tooltip = Some(text.into()); self }
    pub fn close_tooltip(mut self, text: impl Into<String>) -> Self { self.close_tooltip = Some(text.into()); self }

    /// Typed callback notified whenever a [`WindowAction`] is dispatched (in addition to `cx.host()`).
    pub fn on_action<S: 'static>(mut self, f: impl Fn(&mut S, WindowAction, &mut Tx) + 'static) -> Self {
        self.on_action = Some(Rc::new(move |s, action, tx| f(s.downcast::<S>(), action, tx)));
        self
    }

    /// State-independent callback notified whenever a [`WindowAction`] is dispatched.
    pub fn on_action_any(mut self, f: impl Fn(WindowAction, &mut Tx) + 'static) -> Self {
        self.on_action = Some(Rc::new(move |_, action, tx| f(action, tx)));
        self
    }

    /// Attaches a [`PartModifiers<WindowChromePart>`] collection.
    pub fn parts(mut self, parts: PartModifiers<WindowChromePart>) -> Self { self.parts.extend_from(parts); self }

    /// Appends a modifier targeting a specific [`WindowChromePart`].
    pub fn map_part(mut self, part: WindowChromePart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }

    fn default_height(theme: &AntTheme) -> f32 {
        match theme.density {
            DensityProfile::IdeDense => 30.0,
            DensityProfile::DesktopCompact => 34.0,
            DensityProfile::Compact => 36.0,
            DensityProfile::Standard => 40.0,
        }
    }

    fn resolved_colors(&self, theme: &AntTheme, focused: bool) -> (Color, Color, Color) {
        if focused {
            (self.bg.unwrap_or(theme.color_bg_container), theme.color_text, theme.color_text)
        } else {
            (self.unfocused_bg.unwrap_or(theme.color_bg_layout), theme.color_text_tertiary, theme.color_text_tertiary)
        }
    }

    fn build_drag_spacer(&self, cx: &UiCtx, spacer_key: String, drag_label: &str, bar_h: f32) -> El {
        let theme = cx.theme();
        let host = Rc::clone(cx.host());
        let on_act = self.on_action.clone();
        let has_cb = on_act.is_some();

        let mut spacer = el()
            .key(spacer_key)
            .label(drag_label.to_owned())
            .grow(1.0)
            .min_w(12.0)
            .h(bar_h)
            .cursor(Cursor::Default)
            .on_drag_handler(rune::DragHandler::from_erased(move |s, d: &mut Drag, tx| {
                if d.phase == Phase::Down {
                    host.window_action(WindowAction::StartDrag);
                    if let Some(cb) = &on_act {
                        cb(s, WindowAction::StartDrag, tx);
                    }
                }
                if !has_cb {
                    tx.live_only();
                }
            }));

        if self.double_click_maximize && self.maximizable {
            let host_dbl = Rc::clone(cx.host());
            let store = cx.store().clone();
            let scope = cx.scope().to_owned();
            let key = self.key.clone();
            let controlled_max = self.maximized.is_some();
            let on_act_dbl = self.on_action.clone();
            spacer = spacer.on_double_press(TxHandler::from_erased(move |s, tx| {
                if !controlled_max {
                    store.update(&scope, &key, TitleBarRtState::default, |st| st.maximized = !st.maximized);
                }
                host_dbl.window_action(WindowAction::ToggleMaximize);
                if let Some(cb) = &on_act_dbl {
                    cb(s, WindowAction::ToggleMaximize, tx);
                }
            }));
        }

        self.parts.apply_part(WindowChromePart::DragSpacer, spacer, theme)
    }

    fn action_press_handler(&self, cx: &UiCtx, action: WindowAction, toggle_max: bool) -> TxHandler {
        let host = Rc::clone(cx.host());
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key.clone();
        let controlled_max = self.maximized.is_some();
        let on_act = self.on_action.clone();

        TxHandler::from_erased(move |s, tx| {
            if toggle_max && !controlled_max {
                store.update(&scope, &key, TitleBarRtState::default, |st| st.maximized = !st.maximized);
            }
            host.window_action(action);
            if let Some(cb) = &on_act {
                cb(s, action, tx);
            }
        })
    }

    fn build_windows_controls(
        &self,
        cx: &UiCtx,
        bar_bg: Color,
        caption_ink: Color,
        bar_h: f32,
        is_maximized: bool,
        tips: (&str, &str, &str),
    ) -> El {
        let theme = cx.theme();
        let btn_w = if theme.density == DensityProfile::IdeDense { 38.0 } else { 46.0 };
        let (min_tip, max_tip, close_tip) = tips;
        let mut group = row().key(format!("{}/caption-controls", self.key)).h(bar_h).shrink_by(0.0);

        if self.minimizable {
            let icon = el().key(format!("{}/icon-minimize", self.key)).w(10.0).h(1.0).fill(caption_ink);
            let btn = win_caption_btn(
                format!("{}/minimize", self.key), min_tip, btn_w, bar_h,
                theme.color_bg_text_hover, theme.color_bg_text_active, false,
                self.action_press_handler(cx, WindowAction::Minimize, false), icon,
            );
            group = group.child(self.parts.apply_part(WindowChromePart::MinimizeButton, btn, theme));
        }

        if self.maximizable {
            let glyph = if is_maximized {
                let rear = el().w(8.0).h(8.0).border(1.0, caption_ink).radius(1.0).pin(None, Some(0.0), Some(0.0), None);
                let front = el().w(8.0).h(8.0).fill(bar_bg).border(1.0, caption_ink).radius(1.0).pin(Some(0.0), None, None, Some(0.0));
                el().key(format!("{}/icon-restore", self.key)).w(10.0).h(10.0).child(rear).child(front)
            } else {
                el().key(format!("{}/icon-maximize", self.key)).w(10.0).h(10.0).border(1.0, caption_ink).radius(1.0)
            };
            let btn = win_caption_btn(
                format!("{}/maximize", self.key), max_tip, btn_w, bar_h,
                theme.color_bg_text_hover, theme.color_bg_text_active, false,
                self.action_press_handler(cx, WindowAction::ToggleMaximize, true), glyph,
            );
            group = group.child(self.parts.apply_part(WindowChromePart::MaximizeButton, btn, theme));
        }

        if self.closable {
            let icon = AntIcon::new(&CLOSE)
                .size(10.0)
                .color(caption_ink)
                .group_color(theme.color_text_light_solid)
                .build(cx)
                .key(format!("{}/icon-close", self.key));
            let btn = win_caption_btn(
                format!("{}/close", self.key), close_tip, btn_w, bar_h,
                hex(0xC42B1C), hex(0xB12113), true,
                self.action_press_handler(cx, WindowAction::Close, false), icon,
            );
            group = group.child(self.parts.apply_part(WindowChromePart::CloseButton, btn, theme));
        }

        self.parts.apply_part(WindowChromePart::CaptionControls, group, theme)
    }

    fn build_macos_controls(
        &self,
        cx: &UiCtx,
        focused: bool,
        is_maximized: bool,
        tips: (&str, &str, &str),
    ) -> El {
        let theme = cx.theme();
        let (min_tip, max_tip, close_tip) = tips;
        let muted = if theme.dark { hex(0x434343) } else { hex(0xD9D9D9) };
        let mut capsule = row()
            .key(format!("{}/caption-controls", self.key))
            .pl(theme.padding_sm)
            .pr(theme.padding_xs)
            .gap(6.0)
            .center_y()
            .shrink_by(0.0);

        if self.closable {
            let glyph = AntIcon::new(&CLOSE).size(7.0).color(hex(0x4D0000)).build(cx)
                .key(format!("{}/icon-close", self.key));
            let bg = if focused { hex(0xFF5F57) } else { muted };
            let btn = mac_traffic_dot(format!("{}/close", self.key), close_tip, bg, self.action_press_handler(cx, WindowAction::Close, false), glyph);
            capsule = capsule.child(self.parts.apply_part(WindowChromePart::CloseButton, btn, theme));
        }

        if self.minimizable {
            let glyph = AntIcon::new(&MINUS).size(7.0).color(hex(0x995700)).build(cx)
                .key(format!("{}/icon-minimize", self.key));
            let bg = if focused { hex(0xFEBC2E) } else { muted };
            let btn = mac_traffic_dot(format!("{}/minimize", self.key), min_tip, bg, self.action_press_handler(cx, WindowAction::Minimize, false), glyph);
            capsule = capsule.child(self.parts.apply_part(WindowChromePart::MinimizeButton, btn, theme));
        }

        if self.maximizable {
            let (icon_ref, icon_key) = if is_maximized {
                (&COMPRESS, format!("{}/icon-restore", self.key))
            } else {
                (&EXPAND, format!("{}/icon-maximize", self.key))
            };
            let glyph = AntIcon::new(icon_ref).size(7.0).color(hex(0x006500)).build(cx).key(icon_key);
            let bg = if focused { hex(0x28C840) } else { muted };
            let btn = mac_traffic_dot(format!("{}/maximize", self.key), max_tip, bg, self.action_press_handler(cx, WindowAction::ToggleMaximize, true), glyph);
            capsule = capsule.child(self.parts.apply_part(WindowChromePart::MaximizeButton, btn, theme));
        }

        self.parts.apply_part(WindowChromePart::CaptionControls, capsule, theme)
    }

    /// Builds the title bar [`El`] using `cx.theme()`, `cx.locale_ext::<DesktopLocale>()`, and
    /// `cx.store()`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let dl = cx.locale_ext::<DesktopLocale>();
        let style = self.caption_style.resolve();
        let bar_h = self.height.unwrap_or_else(|| Self::default_height(theme));
        let focused = self.focused.unwrap_or(true);

        let controlled_rt = self.maximized.map(|maximized| TitleBarRtState { maximized });
        let is_maximized = cx.store().resolve_state(cx.scope(), &self.key, controlled_rt.as_ref(), TitleBarRtState::default).maximized;
        let (bar_bg, ink, caption_ink) = self.resolved_colors(theme, focused);

        let min_tip = self.minimize_tooltip.as_deref().unwrap_or(&dl.window_chrome.minimize);
        let max_tip = if is_maximized {
            self.restore_tooltip.as_deref().unwrap_or(&dl.window_chrome.restore)
        } else {
            self.maximize_tooltip.as_deref().unwrap_or(&dl.window_chrome.maximize)
        };
        let close_tip = self.close_tooltip.as_deref().unwrap_or(&dl.window_chrome.close);
        let drag_label = dl.window_chrome.drag_region.as_str();

        let mut bar = row().key(self.key.clone()).role("banner").w_full().h(bar_h).fill(bar_bg).center_y();
        if self.show_bottom_border {
            bar = bar.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);
        }

        if style == CaptionStyle::MacOs {
            bar = bar.child(self.build_macos_controls(cx, focused, is_maximized, (min_tip, max_tip, close_tip)));
        }

        if self.icon.is_some() || self.title.is_some() || self.leading.is_some() {
            let mut lead = row().key(format!("{}/leading", self.key)).pl(theme.padding_sm).pr(theme.padding_xs).gap(theme.margin_xs).h_full().center_y().shrink_by(0.0);
            if let Some(ref ic) = self.icon {
                lead = lead.child(AntIcon::new(ic.clone()).size(theme.font_size_lg).color(ink).build(cx));
            }
            if let Some(ref title_slot) = self.title {
                let title_style = TextStyle::new(theme.font_size.min(14.0), theme.font_weight_strong).lh(theme.line_height_base);
                lead = lead.child(title_slot.render_styled(cx, title_style, ink).key(format!("{}/title", self.key)));
            }
            if let Some(ref slot) = self.leading {
                lead = lead.child(slot.render_el(cx));
            }
            bar = bar.child(self.parts.apply_part(WindowChromePart::Leading, lead, theme));
        }

        bar = bar.child(self.build_drag_spacer(cx, format!("{}/drag-spacer", self.key), drag_label, bar_h));

        if let Some(ref center_slot) = self.center {
            let center_wrap = row().key(format!("{}/center", self.key)).h_full().center_y().shrink_by(0.0).child(center_slot.render_el(cx));
            bar = bar.child(self.parts.apply_part(WindowChromePart::Center, center_wrap, theme));
            bar = bar.child(self.build_drag_spacer(cx, format!("{}/drag-spacer-right", self.key), drag_label, bar_h));
        }

        if let Some(ref trailing_slot) = self.trailing {
            let trail = row().key(format!("{}/trailing", self.key)).px(theme.padding_xs).gap(theme.margin_xs).h_full().center_y().shrink_by(0.0).child(trailing_slot.render_el(cx));
            bar = bar.child(self.parts.apply_part(WindowChromePart::Trailing, trail, theme));
        }

        if style == CaptionStyle::Windows {
            bar = bar.child(self.build_windows_controls(cx, bar_bg, caption_ink, bar_h, is_maximized, (min_tip, max_tip, close_tip)));
        }

        let bar = self.parts.apply_part(WindowChromePart::TitleBar, bar, theme);
        self.parts.apply_root(bar, theme)
    }
}

/// Top-level frameless desktop window shell pairing a [`TitleBar`] with an inner body surface,
/// active/inactive border tinting, rounded corner clipping, and automatic `on_window_focus` tracking.
pub struct WindowFrame {
    key: String,
    title_bar: Option<TitleBar>,
    title: Option<Slot>,
    caption_style: CaptionStyle,
    focused: Option<bool>,
    maximized: Option<bool>,
    radius: Option<f32>,
    bg: Option<Color>,
    body: Option<El>,
    parts: PartModifiers<WindowChromePart>,
}

impl WindowFrame {
    /// Creates a new [`WindowFrame`] keyed `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title_bar: None,
            title: None,
            caption_style: CaptionStyle::Auto,
            focused: None,
            maximized: None,
            radius: None,
            bg: None,
            body: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn title_bar(mut self, bar: TitleBar) -> Self { self.title_bar = Some(bar); self }
    pub fn title(mut self, title: impl Into<Slot>) -> Self { self.title = Some(title.into()); self }
    pub fn caption_style(mut self, style: CaptionStyle) -> Self { self.caption_style = style; self }
    /// Controlled active/inactive window focus state (tracks root `on_window_focus` when mounted
    /// as the root element; when nested inside `AntApp`, pass `.focused(cx.window_focused())`).
    pub fn focused(mut self, focused: bool) -> Self { self.focused = Some(focused); self }
    pub fn maximized(mut self, maximized: bool) -> Self { self.maximized = Some(maximized); self }
    pub fn radius(mut self, radius: f32) -> Self { self.radius = Some(radius.max(0.0)); self }
    pub fn bg(mut self, color: Color) -> Self { self.bg = Some(color); self }
    pub fn body(mut self, body: El) -> Self { self.body = Some(body); self }
    pub fn parts(mut self, parts: PartModifiers<WindowChromePart>) -> Self { self.parts.extend_from(parts); self }
    pub fn map_part(mut self, part: WindowChromePart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Builds the frameless [`WindowFrame`] container around [`TitleBar`] and body content.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let focus_store_key = format!("{}/window-focus", self.key);
        let controlled_focus = self.focused.map(|focused| WindowFocusRtState { focused });
        let is_focused = cx.store().resolve_state(cx.scope(), &focus_store_key, controlled_focus.as_ref(), WindowFocusRtState::default).focused;

        let bar_key = self.title_bar.as_ref().map_or_else(|| format!("{}/title-bar", self.key), |tb| tb.key.clone());
        let is_maximized = self.maximized.unwrap_or_else(|| {
            cx.store().get::<TitleBarRtState>(cx.scope(), &bar_key).is_some_and(|st| st.maximized)
        });

        let bar = match self.title_bar {
            Some(mut tb) => {
                if tb.focused.is_none() { tb.focused = Some(is_focused); }
                if tb.maximized.is_none() && self.maximized.is_some() { tb.maximized = self.maximized; }
                tb
            }
            None => {
                let mut tb = TitleBar::new(format!("{}/title-bar", self.key)).caption_style(self.caption_style).focused(is_focused);
                if let Some(title) = self.title { tb = tb.title(title); }
                if let Some(max) = self.maximized { tb = tb.maximized(max); }
                tb
            }
        };

        let radius = if is_maximized { 0.0 } else { self.radius.unwrap_or(theme.border_radius_lg) };
        let border_c = if is_focused { theme.color_border } else { theme.color_border_secondary };
        let body_wrap = self.parts.apply_part(
            WindowChromePart::Body,
            col().key(format!("{}/body", self.key)).w_full().grow(1.0).min_h(0.0).children(self.body),
            theme,
        );

        let mut frame = col()
            .key(self.key.clone())
            .w_full()
            .h_full()
            .min_h(0.0)
            .radius(radius)
            .fill(self.bg.unwrap_or(theme.color_bg_container))
            .clip_x()
            .clip_y();
        if !is_maximized {
            frame = frame.border(1.0, border_c);
        }
        if self.focused.is_none() {
            let store = cx.store().clone();
            let scope = cx.scope().to_owned();
            frame = frame.on_window_focus_handler(BoolHandler::from_erased(move |_, active, _| {
                store.set(&scope, &focus_store_key, WindowFocusRtState { focused: active });
            }));
        }

        frame = frame.child(bar.build(cx)).child(body_wrap);
        self.parts.apply_root(frame, theme)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use rune::{el, row, text};

    use super::*;
    use antd_primitives::host::{DesktopHost, NoopHost};
    use antd_primitives::store::WidgetStore;
    use antd_primitives::testing::RuneTestHarness;
    use antd_tokens::locale::AntLocale;

    #[derive(Clone, Default)]
    struct ChromeState {
        tab: usize,
        focused: bool,
    }

    #[test]
    fn titlebar_drag_spacer_isolates_interactive_slots_and_dispatches_host_actions() {
        let mut h = RuneTestHarness::new(
            ChromeState { tab: 0, focused: true },
            |state, ui| {
                let tabs = row().gap(4.0)
                    .child(el().key("tab-0").size(64.0, 24.0).focusable(true).keyboard_focus_only().on_press(|s: &mut ChromeState| s.tab = 0).child(text("Files")))
                    .child(el().key("tab-1").size(64.0, 24.0).focusable(true).keyboard_focus_only().on_press(|s: &mut ChromeState| s.tab = 1).child(text("Search")));
                let tb = TitleBar::new("tb").title("Workbench").caption_style(CaptionStyle::Windows).focused(state.focused).center(Slot::el(tabs));
                WindowFrame::new("win").title_bar(tb).body(el().key("body").w_full().h_full()).build(ui)
            },
            (720.0, 360.0),
        );

        h.assert_no_duplicate_keys();
        h.click_key("tab-1");
        assert_eq!(h.state().tab, 1);
        assert!(h.host().window_actions().is_empty());
        h.assert_no_sticky_mouse_focus();

        h.drag_key("tb/drag-spacer", (36.0, 0.0), 3);
        assert_eq!(h.host().window_actions(), vec![WindowAction::StartDrag]);
        assert_eq!(h.state().tab, 1);

        h.host().clear_window_actions();
        h.click_key("tb/minimize");
        h.click_key("tb/maximize");
        h.click_key("tb/close");
        assert_eq!(h.host().window_actions(), vec![WindowAction::Minimize, WindowAction::ToggleMaximize, WindowAction::Close]);
        h.assert_no_sticky_mouse_focus();
    }

    #[test]
    fn maximized_state_and_macos_caption_styles_and_focus_tinting() {
        let mut h = RuneTestHarness::new(
            ChromeState { tab: 0, focused: true },
            |state, ui| {
                TitleBar::new("mac-tb").title("Studio").caption_style(CaptionStyle::MacOs).focused(state.focused).build(ui)
            },
            (600.0, 120.0),
        );

        let els = h.elements();
        let rect_of = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect;
        assert!(rect_of("mac-tb/close")[0] < rect_of("mac-tb/minimize")[0]);
        assert!(rect_of("mac-tb/minimize")[0] < rect_of("mac-tb/maximize")[0]);
        assert!(els.iter().any(|e| e.key.as_deref() == Some("mac-tb/icon-maximize")));

        h.click_key("mac-tb/maximize");
        assert_eq!(h.host().window_actions(), vec![WindowAction::ToggleMaximize]);
        assert!(h.elements().iter().any(|e| !e.exiting && e.key.as_deref() == Some("mac-tb/icon-restore")));

        let active_bg = h.elements().into_iter().find(|e| e.key.as_deref() == Some("mac-tb")).unwrap().fill;
        let active_ink = h.elements().into_iter().find(|e| e.key.as_deref() == Some("mac-tb/title")).and_then(|e| e.text_color).unwrap();
        h.state_mut().focused = false;
        h.pump_rendered_frames(1, 1.0 / 60.0);
        let inactive_bg = h.elements().into_iter().find(|e| e.key.as_deref() == Some("mac-tb")).unwrap().fill;
        let inactive_ink = h.elements().into_iter().find(|e| e.key.as_deref() == Some("mac-tb/title")).and_then(|e| e.text_color).unwrap();
        assert_ne!(active_bg, inactive_bg);
        assert_ne!(active_ink, inactive_ink);
        assert!(h.next_wake().is_none(), "TitleBar must remain 0-FPS idle");
    }

    #[test]
    fn locale_switching_updates_caption_tooltips_and_a11y_labels() {
        let mut h = RuneTestHarness::new(
            true,
            |maximized, ui| TitleBar::new("i18n-tb").caption_style(CaptionStyle::Windows).maximized(*maximized).build(ui),
            (520.0, 120.0),
        );

        let check = |els: &[rune::ElementInfo], min: &str, max: &str, close: &str| {
            let find = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap();
            assert_eq!(find("i18n-tb/minimize").help.as_deref(), Some(min));
            assert_eq!(find("i18n-tb/minimize").label.as_deref(), Some(min));
            assert_eq!(find("i18n-tb/maximize").help.as_deref(), Some(max));
            assert_eq!(find("i18n-tb/maximize").label.as_deref(), Some(max));
            assert_eq!(find("i18n-tb/close").help.as_deref(), Some(close));
            assert_eq!(find("i18n-tb/close").label.as_deref(), Some(close));
        };

        check(&h.elements(), "Minimize", "Restore", "Close");
        *h.state_mut() = false;
        h.pump_rendered_frames(1, 1.0 / 60.0);
        check(&h.elements(), "Minimize", "Maximize", "Close");

        h.set_locale(AntLocale::zh_cn());
        check(&h.elements(), "最小化", "最大化", "关闭");
        *h.state_mut() = true;
        h.pump_rendered_frames(1, 1.0 / 60.0);
        check(&h.elements(), "最小化", "还原", "关闭");
    }

    #[test]
    fn window_frame_tracks_window_focus_events_and_custom_action_callback() {
        let seen = Rc::new(Cell::new(0usize));
        let seen_ref = Rc::clone(&seen);
        let mut h = RuneTestHarness::with_cx(
            (),
            move |_, cx, ui| {
                let s = Rc::clone(&seen_ref);
                let tb = TitleBar::new("wf-tb").caption_style(CaptionStyle::Windows).on_action_any(move |act, _| {
                    if act == WindowAction::Close { s.set(s.get() + 1); }
                });
                WindowFrame::new("wf")
                    .title_bar(tb)
                    .focused(cx.window_focused())
                    .body(el().key("wf-body").w_full().h_full())
                    .build(ui)
            },
            (480.0, 240.0),
        );

        h.runtime_mut().window_focus(true);
        h.step(0.0);
        let active_border = h.elements().into_iter().find(|e| e.key.as_deref() == Some("wf")).unwrap().border_color;
        h.runtime_mut().window_focus(false);
        h.step(0.0);
        let inactive_border = h.elements().into_iter().find(|e| e.key.as_deref() == Some("wf")).unwrap().border_color;
        assert_ne!(active_border, inactive_border);

        let state = (WidgetStore::new(), Rc::new(NoopHost) as Rc<dyn DesktopHost>);
        let mut rt = rune::Runtime::new(state, |(store, host), _| {
            let ui = UiCtx::new(AntTheme::light(), AntLocale::en_us(), store.clone(), Rc::clone(host));
            let built = WindowFrame::new("root-wf").title("Standalone").build(&ui);
            let _ = ui.finish_frame();
            built
        }, (400.0, 200.0), rune::Env::default());
        rt.window_focus(true); rt.frame(0.0);
        let root_active = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("root-wf")).unwrap().border_color;
        rt.window_focus(false); rt.frame(0.0); rt.frame(0.0);
        let root_inactive = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("root-wf")).unwrap().border_color;
        assert_ne!(root_active, root_inactive);

        h.click_key("wf-tb/close");
        assert_eq!(seen.get(), 1);
        assert_eq!(h.host().window_actions(), vec![WindowAction::Close]);
    }
}
