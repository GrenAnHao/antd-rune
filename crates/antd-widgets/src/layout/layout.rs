//! Ant Design `Layout` page structure (`Layout`, `Header`, `Sider`, `Content`, `Footer`).

use rune::{BoolHandler, Color, Cursor, El, Spring, col, el, row};

use super::grid::Breakpoint;
use crate::context::UiCtx;
use crate::theme::AntThemeExt;
use crate::icons::AntIcon;
use crate::primitives::PartModifiers;

/// Semantic sub-parts of [`Layout`] / [`Sider`] customisable via [`PartModifiers<LayoutPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LayoutPart {
    Root,
    Header,
    Sider,
    Content,
    Footer,
    Trigger,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SiderCollapsedState(bool);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SiderTheme {
    #[default]
    Dark,
    Light,
}

/// Top-level `Layout` container (`vertical` by default, or `has_sider(true)` horizontal).
pub struct Layout {
    key: Option<String>,
    has_sider: bool,
    transparent: bool,
    bg: Option<Color>,
    children: Vec<El>,
    parts: PartModifiers<LayoutPart>,
}

impl Layout {
    pub fn new() -> Self {
        Self {
            key: None,
            has_sider: false,
            transparent: false,
            bg: None,
            children: Vec::new(),
            parts: PartModifiers::default(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn has_sider(mut self, has_sider: bool) -> Self {
        self.has_sider = has_sider;
        self
    }

    /// Omits the default `color_bg_layout` background fill when children already tile 100% of the box.
    pub fn transparent(mut self) -> Self {
        self.transparent = true;
        self
    }

    /// Overrides the background fill color (`theme.color_bg_layout` by default).
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self.transparent = false;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Customises semantic sub-parts (`Root`).
    pub fn parts(mut self, parts: PartModifiers<LayoutPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let mut container = if self.has_sider {
            row().grow(1.0)
        } else {
            col().grow(1.0)
        }
        .min_h(0.0)
        .min_w(0.0);
        if !self.transparent {
            container = container.fill(self.bg.unwrap_or(theme.color_bg_layout));
        }
        if let Some(key) = self.key {
            container = container.key(key);
        }
        let root = self.parts.apply_part(LayoutPart::Root, container.children(self.children), theme);
        self.parts.apply_root(root, theme)
    }
}

impl Default for Layout {
    fn default() -> Self {
        Self::new()
    }
}

/// Page top `Layout.Header` (`64pt` default height).
pub struct Header {
    key: Option<String>,
    bg: Option<Color>,
    height: Option<f32>,
    sticky: bool,
    children: Vec<El>,
    parts: PartModifiers<LayoutPart>,
}

impl Header {
    pub fn new() -> Self {
        Self {
            key: None,
            bg: None,
            height: None,
            sticky: false,
            children: Vec::new(),
            parts: PartModifiers::default(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn bg(mut self, bg: Color) -> Self {
        self.bg = Some(bg);
        self
    }

    pub fn height(mut self, h: f32) -> Self {
        self.height = Some(h);
        self
    }

    /// Adds fixed/sticky header elevation shadow (`layout/demo/fixed.tsx`).
    pub fn sticky(mut self, sticky: bool) -> Self {
        self.sticky = sticky;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn parts(mut self, parts: PartModifiers<LayoutPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let h = self.height.unwrap_or(theme.components.layout_header_height);
        let bg = self.bg.unwrap_or(theme.components.layout_header_bg);
        let mut hdr = row()
            .w_full()
            .h(h)
            .px(theme.padding_lg)
            .center_y()
            .fill(bg);
        if self.sticky {
            hdr = theme.apply_shadow(hdr, &theme.box_shadow_tertiary);
        }
        if let Some(key) = self.key {
            hdr = hdr.key(key);
        }
        let hdr = self.parts.apply_part(LayoutPart::Header, hdr.children(self.children), theme);
        self.parts.apply_root(hdr, theme)
    }
}

impl Default for Header {
    fn default() -> Self {
        Self::new()
    }
}

/// Collapsible `Layout.Sider` (`200pt` expanded ↔ `64pt` collapsed) with optional built-in/custom trigger,
/// floating `overlay` mode, `reverse_arrow`, responsive `breakpoint`, and uncontrolled fallback.
pub struct Sider {
    key: String,
    width: f32,
    collapsed_width: f32,
    collapsed: Option<bool>,
    default_collapsed: bool,
    collapsible: bool,
    hide_trigger: bool,
    custom_trigger: Option<El>,
    overlay: bool,
    reverse_arrow: bool,
    breakpoint: Option<Breakpoint>,
    sider_theme: SiderTheme,
    children: Vec<El>,
    on_collapse: Option<rune::TxHandler>,
    on_breakpoint: Option<BoolHandler>,
    parts: PartModifiers<LayoutPart>,
}

impl Sider {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            width: 200.0,
            collapsed_width: 64.0,
            collapsed: None,
            default_collapsed: false,
            collapsible: false,
            hide_trigger: false,
            custom_trigger: None,
            overlay: false,
            reverse_arrow: false,
            breakpoint: None,
            sider_theme: SiderTheme::Dark,
            children: Vec::new(),
            on_collapse: None,
            on_breakpoint: None,
            parts: PartModifiers::default(),
        }
    }

    pub fn width(mut self, w: f32) -> Self {
        self.width = w;
        self
    }

    pub fn collapsed_width(mut self, w: f32) -> Self {
        self.collapsed_width = w;
        self
    }

    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = Some(collapsed);
        self
    }

    pub fn default_collapsed(mut self, collapsed: bool) -> Self {
        self.default_collapsed = collapsed;
        self
    }

    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// Hides the built-in bottom trigger bar (matching Ant Design `trigger={null}` for custom triggers).
    pub fn hide_trigger(mut self, hide: bool) -> Self {
        self.hide_trigger = hide;
        self
    }

    /// Supplies a custom toggle trigger element inside the sider footer/tab (`layout/demo/custom-trigger.tsx`).
    pub fn custom_trigger(mut self, trigger: El) -> Self {
        self.custom_trigger = Some(trigger);
        self.hide_trigger = false;
        self
    }

    /// Floats the expanded sidebar over content without shifting content width (`layout/demo/collapsible-overlay.tsx`).
    pub fn overlay(mut self, overlay: bool) -> Self {
        self.overlay = overlay;
        self
    }

    /// Reverses the collapse arrow direction (for right-side `Sider`).
    pub fn reverse_arrow(mut self, reverse: bool) -> Self {
        self.reverse_arrow = reverse;
        self
    }

    /// Automatically collapses the `Sider` when the viewport is narrower than `bp`.
    pub fn breakpoint(mut self, bp: Breakpoint) -> Self {
        self.breakpoint = Some(bp);
        self
    }

    pub fn sider_theme(mut self, theme: SiderTheme) -> Self {
        self.sider_theme = theme;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn on_collapse<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_collapse = Some(rune::TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_breakpoint<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut rune::Tx) + 'static) -> Self {
        self.on_breakpoint = Some(BoolHandler::from_erased(move |s, broken, tx| {
            f(s.downcast::<S>(), broken, tx);
        }));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<LayoutPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let bp_collapsed = self.breakpoint.is_some_and(|bp| theme.breakpoint() < bp);
        let def_col = self.default_collapsed || bp_collapsed;
        let is_collapsed = self.collapsed.unwrap_or_else(|| {
            store
                .get::<SiderCollapsedState>(scope, &self.key)
                .map_or(def_col, |st| st.0)
        });
        let w = if is_collapsed { self.collapsed_width } else { self.width };
        let (bg, trigger_bg, trigger_fg) = match self.sider_theme {
            SiderTheme::Dark => (
                theme.components.layout_sider_bg,
                crate::types::hex(0x002140),
                theme.color_text_light_solid,
            ),
            SiderTheme::Light => (
                theme.color_bg_container,
                theme.color_bg_container,
                theme.color_text,
            ),
        };

        let zero_collapsed = w <= 0.5;
        let mut body = col()
            .key(format!("{}/body", self.key))
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .clip_rounded(0.0);
        if !zero_collapsed {
            body = body.children(self.children);
        }
        if theme.motion {
            body = body.instant_changes();
        }

        let mut root = col()
            .key(self.key.clone())
            .w(w)
            .h_full()
            .min_h(0.0)
            .fill(bg)
            .motion(Spring::snappy(0.28, 0.0));
        if theme.motion {
            root = root.animated_changes();
        }
        if self.overlay && !is_collapsed {
            root = theme.apply_shadow(root, &theme.box_shadow_secondary).raise();
        }

        if self.sider_theme == SiderTheme::Light {
            root = root.border_sides([0.0, 1.0, 0.0, 0.0], theme.color_border_secondary);
        }

        root = root.child(body);

        let show_floating_tab = self.collapsible && !self.hide_trigger && self.collapsed_width <= 1.0 && self.custom_trigger.is_none();
        let floating_tab = if show_floating_tab {
            let show_right = is_collapsed ^ self.reverse_arrow;
            let icon_glyph = if show_right { &crate::icons::RIGHT } else { &crate::icons::LEFT };
            let store_toggle = store.clone();
            let scope_toggle = scope.to_owned();
            let key_for_toggle = self.key.clone();
            let controlled = self.collapsed.is_some();
            let user_h = self.on_collapse.clone();
            let user_bp = self.on_breakpoint.clone();
            let tab = el()
                .key(format!("{}/zero-trigger", self.key))
                .role("button")
                .label(if is_collapsed { "Expand sidebar" } else { "Collapse sidebar" })
                .pin(Some(w), Some(44.0), None, None)
                .w(40.0)
                .h(40.0)
                .corners([0.0, theme.border_radius_lg, theme.border_radius_lg, 0.0])
                .center()
                .fill(bg)
                .hover_fill(theme.primary.base)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .raise()
                .child(AntIcon::new(icon_glyph).size(15.0).color(trigger_fg).build(cx))
                .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                    if !controlled {
                        store_toggle.update(
                            &scope_toggle,
                            &key_for_toggle,
                            || SiderCollapsedState(def_col),
                            |st| st.0 = !st.0,
                        );
                    }
                    if let Some(bp_h) = &user_bp {
                        bp_h.call(s.reborrow(), bp_collapsed, tx);
                    }
                    if let Some(h) = &user_h {
                        h.call(s, tx);
                    }
                }));
            Some(self.parts.apply_part(LayoutPart::Trigger, tab, theme))
        } else {
            None
        };

        if self.collapsible && !self.hide_trigger && !show_floating_tab {
            let show_right = is_collapsed ^ self.reverse_arrow;
            let icon_glyph = if show_right {
                &crate::icons::RIGHT
            } else {
                &crate::icons::LEFT
            };
            let store_toggle = store.clone();
            let scope_toggle = scope.to_owned();
            let key_for_toggle = self.key.clone();
            let controlled = self.collapsed.is_some();
            let user_h = self.on_collapse;
            let user_bp = self.on_breakpoint;
            let inner_icon = self.custom_trigger.unwrap_or_else(|| {
                AntIcon::new(icon_glyph).size(14.0).color(trigger_fg).build(cx)
            });
            let mut trigger = el()
                .key(format!("{}/trigger", self.key))
                .role("button")
                .label(if is_collapsed { "Expand sidebar" } else { "Collapse sidebar" })
                .w_full()
                .h(48.0)
                .center()
                .fill(trigger_bg)
                .hover_fill(if self.sider_theme == SiderTheme::Dark {
                    crate::types::hex(0x002C55)
                } else {
                    theme.color_fill_tertiary
                })
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .child(inner_icon)
                .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                    if !controlled {
                        store_toggle.update(
                            &scope_toggle,
                            &key_for_toggle,
                            || SiderCollapsedState(def_col),
                            |st| st.0 = !st.0,
                        );
                    }
                    if let Some(bp_h) = &user_bp {
                        bp_h.call(s.reborrow(), bp_collapsed, tx);
                    }
                    if let Some(h) = &user_h {
                        h.call(s, tx);
                    }
                }));
            if self.sider_theme == SiderTheme::Light {
                trigger = trigger.border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary);
            }
            root = root.child(self.parts.apply_part(LayoutPart::Trigger, trigger, theme));
        }

        let styled_sider = self.parts.apply_part(LayoutPart::Sider, root, theme);
        let out = if self.overlay {
            el().key(format!("{}/overlay-slot", self.key))
                .w(self.collapsed_width)
                .h_full()
                .min_h(0.0)
                .child(styled_sider.pin(Some(0.0), Some(0.0), None, Some(0.0)))
                .children(floating_tab)
        } else if floating_tab.is_some() {
            el().key(format!("{}/slot", self.key))
                .w(w)
                .h_full()
                .min_h(0.0)
                .child(styled_sider)
                .children(floating_tab)
        } else {
            styled_sider
        };
        self.parts.apply_root(out, theme)
    }
}

/// Main scrolling `Layout.Content` region (`.grow(1.0).min_h(0.0)`).
pub struct Content {
    key: Option<String>,
    padding: Option<f32>,
    bg: Option<Color>,
    children: Vec<El>,
}

impl Content {
    pub fn new() -> Self {
        Self {
            key: None,
            padding: None,
            bg: None,
            children: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn padding(mut self, p: f32) -> Self {
        self.padding = Some(p);
        self
    }

    pub fn bg(mut self, bg: Color) -> Self {
        self.bg = Some(bg);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let mut c = col()
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .padding(self.padding.unwrap_or(theme.padding_lg))
            .children(self.children);
        if let Some(bg) = self.bg {
            c = c.fill(bg);
        }
        if let Some(key) = self.key {
            c = c.key(key);
        }
        c
    }
}

impl Default for Content {
    fn default() -> Self {
        Self::new()
    }
}

/// Page `Layout.Footer`.
pub struct Footer {
    key: Option<String>,
    bg: Option<Color>,
    children: Vec<El>,
}

impl Footer {
    pub fn new() -> Self {
        Self {
            key: None,
            bg: None,
            children: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn bg(mut self, bg: Color) -> Self {
        self.bg = Some(bg);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let mut f = col()
            .w_full()
            .px(theme.padding_lg)
            .py(theme.padding)
            .items_center()
            .fill(self.bg.unwrap_or(theme.color_bg_layout))
            .children(self.children);
        if let Some(key) = self.key {
            f = f.key(key);
        }
        f
    }
}

impl Default for Footer {
    fn default() -> Self {
        Self::new()
    }
}
