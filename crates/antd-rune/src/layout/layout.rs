//! Ant Design `Layout` page structure (`Layout`, `Header`, `Sider`, `Content`, `Footer`).

use rune::{Color, Cursor, El, Spring, col, el, row};

use crate::icons::AntIcon;
use crate::theme::AntTheme;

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
    children: Vec<El>,
}

impl Layout {
    pub fn new() -> Self {
        Self {
            key: None,
            has_sider: false,
            children: Vec::new(),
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

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let mut container = if self.has_sider {
            row().grow(1.0)
        } else {
            col().grow(1.0)
        }
        .min_h(0.0)
        .min_w(0.0)
        .fill(theme.color_bg_layout);
        if let Some(key) = self.key {
            container = container.key(key);
        }
        container.children(self.children)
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
    children: Vec<El>,
}

impl Header {
    pub fn new() -> Self {
        Self {
            key: None,
            bg: None,
            height: None,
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

    pub fn height(mut self, h: f32) -> Self {
        self.height = Some(h);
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

    pub fn build(self, theme: &AntTheme) -> El {
        let h = self.height.unwrap_or(theme.components.layout_header_height);
        let bg = self.bg.unwrap_or(theme.components.layout_header_bg);
        let mut hdr = row()
            .w_full()
            .h(h)
            .px(theme.padding_lg)
            .center_y()
            .fill(bg)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);
        if let Some(key) = self.key {
            hdr = hdr.key(key);
        }
        hdr.children(self.children)
    }
}

impl Default for Header {
    fn default() -> Self {
        Self::new()
    }
}

/// Collapsible `Layout.Sider` (`200pt` expanded ↔ `64pt` collapsed) with built-in trigger footer.
pub struct Sider {
    key: String,
    width: f32,
    collapsed_width: f32,
    collapsed: bool,
    collapsible: bool,
    sider_theme: SiderTheme,
    children: Vec<El>,
    on_collapse: Option<rune::TxHandler>,
}

impl Sider {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            width: 200.0,
            collapsed_width: 64.0,
            collapsed: false,
            collapsible: false,
            sider_theme: SiderTheme::Dark,
            children: Vec::new(),
            on_collapse: None,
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
        self.collapsed = collapsed;
        self
    }

    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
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

    pub fn build(self, theme: &AntTheme) -> El {
        let w = if self.collapsed { self.collapsed_width } else { self.width };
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

        let body = col()
            .key(format!("{}/body", self.key))
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .children(self.children);

        let mut root = col()
            .key(self.key.clone())
            .w(w)
            .h_full()
            .min_h(0.0)
            .fill(bg)
            .motion(Spring::snappy(0.28, 0.0));

        if self.sider_theme == SiderTheme::Light {
            root = root.border_sides([0.0, 1.0, 0.0, 0.0], theme.color_border_secondary);
        }

        root = root.child(body);

        if self.collapsible {
            let icon_glyph = if self.collapsed {
                &crate::icons::RIGHT
            } else {
                &crate::icons::LEFT
            };
            let mut trigger = el()
                .key(format!("{}/trigger", self.key))
                .role("button")
                .label(if self.collapsed { "Expand sidebar" } else { "Collapse sidebar" })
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
                .child(AntIcon::new(icon_glyph).size(14.0).color(trigger_fg).build(theme));
            if self.sider_theme == SiderTheme::Light {
                trigger = trigger.border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary);
            }
            if let Some(h) = self.on_collapse {
                trigger = trigger.on_press(h);
            }
            root = root.child(trigger);
        }

        root
    }
}

/// Main scrolling `Layout.Content` region (`.grow(1.0).min_h(0.0)`).
pub struct Content {
    key: Option<String>,
    padding: Option<f32>,
    children: Vec<El>,
}

impl Content {
    pub fn new() -> Self {
        Self {
            key: None,
            padding: None,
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

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let mut c = col()
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .padding(self.padding.unwrap_or(theme.padding_lg))
            .children(self.children);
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
    children: Vec<El>,
}

impl Footer {
    pub fn new() -> Self {
        Self {
            key: None,
            children: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let mut f = col()
            .w_full()
            .px(theme.padding_lg)
            .py(theme.padding)
            .items_center()
            .fill(theme.color_bg_layout)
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
