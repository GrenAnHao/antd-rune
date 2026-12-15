//! Ant Design `Collapse` (`Data Display`) with accordion mode, sizes, ghost/borderless variants,
//! disabled panels, custom arrow placement, and uncontrolled fallback.

use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, col, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::IconSource;
use crate::types::ComponentSize;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CollapseState(Vec<String>);

/// One expandable panel in `Collapse`.
pub struct CollapsePanel {
    pub key: String,
    pub label: String,
    pub content: El,
    pub extra: Option<El>,
    pub disabled: bool,
    pub show_arrow: bool,
}

impl CollapsePanel {
    pub fn new(key: impl Into<String>, label: impl Into<String>, content: El) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            content,
            extra: None,
            disabled: false,
            show_arrow: true,
        }
    }

    pub fn extra(mut self, extra: El) -> Self {
        self.extra = Some(extra);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }
}

/// Ant Design `Collapse` accordion / multi-panel disclosure list with sizes and uncontrolled fallback.
pub struct Collapse {
    key: String,
    active_keys: Vec<String>,
    items: Vec<CollapsePanel>,
    bordered: bool,
    ghost: bool,
    accordion: bool,
    size: ComponentSize,
    expand_icon_end: bool,
    expand_icon: Option<IconSource>,
    on_toggle: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
}

impl Collapse {
    pub fn new(key: impl Into<String>, active_keys: Vec<String>, items: Vec<CollapsePanel>) -> Self {
        Self {
            key: key.into(),
            active_keys,
            items,
            bordered: true,
            ghost: false,
            accordion: false,
            size: ComponentSize::Middle,
            expand_icon_end: false,
            expand_icon: None,
            on_toggle: None,
        }
    }

    /// Helper to toggle a panel key in `active_keys` honoring `accordion` mode.
    pub fn toggle_key(keys: &mut Vec<String>, target: &str, accordion: bool) {
        if let Some(p) = keys.iter().position(|x| x == target) {
            keys.remove(p);
        } else if accordion {
            keys.clear();
            keys.push(target.to_owned());
        } else {
            keys.push(target.to_owned());
        }
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn ghost(mut self, ghost: bool) -> Self {
        self.ghost = ghost;
        self
    }

    pub fn accordion(mut self, accordion: bool) -> Self {
        self.accordion = accordion;
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = size;
        self
    }

    pub fn expand_icon_end(mut self, end: bool) -> Self {
        self.expand_icon_end = end;
        self
    }

    /// Customizes the expand/collapse indicator icon (defaults to `RightOutlined`).
    pub fn expand_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.expand_icon = Some(icon.into());
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let effective_active = if self.on_toggle.is_some() {
            self.active_keys.clone()
        } else {
            store
                .get::<CollapseState>(scope, &self.key)
                .map(|st| st.0)
                .unwrap_or_else(|| self.active_keys.clone())
        };

        let (hdr_px, hdr_py, body_pad) = match self.size {
            ComponentSize::Small => (12.0, 8.0, 12.0),
            ComponentSize::Middle => (16.0, 12.0, 16.0),
            ComponentSize::Large => (20.0, 16.0, 20.0),
        };
        let hdr_font = match self.size {
            ComponentSize::Small => theme.font_sm(),
            ComponentSize::Middle => theme.font_base(),
            ComponentSize::Large => theme.font_lg(),
        };

        let mut root = col().key(self.key.clone()).w_full();
        if self.bordered && !self.ghost {
            root = root
                .radius(theme.border_radius_lg)
                .border(1.0, theme.color_border_secondary)
                .border_layout()
                .fill(theme.color_bg_container)
                .clip_soft(0.0);
        } else if !self.bordered && !self.ghost {
            root = root
                .radius(theme.border_radius_lg)
                .fill(theme.color_fill_alter)
                .clip_soft(0.0);
        }

        let len = self.items.len();
        let accordion = self.accordion;
        let init_keys = self.active_keys;
        let base_expand_ic: IconSource = self.expand_icon.unwrap_or_else(|| (&crate::icons::RIGHT).into());
        for (idx, item) in self.items.into_iter().enumerate() {
            let expanded = effective_active.iter().any(|k| k == &item.key);
            let k = item.key.clone();
            let col_key = self.key.clone();
            let toggle_h = self.on_toggle.clone();
            let init_clone = init_keys.clone();
            let hdr_fg = if item.disabled { theme.color_text_disabled } else { theme.color_text };
            let arrow_fg = if item.disabled { theme.color_text_disabled } else { theme.color_text_tertiary };

            let arrow_el = item.show_arrow.then(|| {
                let mut ic = AntIcon::new(base_expand_ic.clone())
                    .size(12.0)
                    .color(arrow_fg)
                    .rotate(if expanded { 90.0 } else { 0.0 })
                    .build(cx);
                if theme.motion {
                    ic = ic.animated_changes();
                }
                ic
            });

            let mut hdr = row()
                .key(format!("{}/hdr-{}", self.key, item.key))
                .role("button")
                .label(item.label.clone())
                .expanded(expanded)
                .w_full()
                .px(hdr_px)
                .py(hdr_py)
                .gap(12.0)
                .center_y()
                .fill(if self.ghost { Color::TRANSPARENT } else { theme.color_fill_alter })
                .cursor(if item.disabled { Cursor::NotAllowed } else { Cursor::Pointer })
                .focusable(!item.disabled)
                .keyboard_focus_only();

            if !self.expand_icon_end {
                if let Some(a) = arrow_el {
                    hdr = hdr.child(a);
                }
                hdr = hdr.child(text(item.label).grow(1.0).min_w(0.0).font(hdr_font).color(hdr_fg));
                if let Some(ex) = item.extra {
                    hdr = hdr.child(ex);
                }
            } else {
                hdr = hdr.child(text(item.label).grow(1.0).min_w(0.0).font(hdr_font).color(hdr_fg));
                if let Some(ex) = item.extra {
                    hdr = hdr.child(ex);
                }
                if let Some(a) = arrow_el {
                    hdr = hdr.child(a);
                }
            }

            if !item.disabled {
                hdr = hdr.hover_fill(if self.ghost {
                    theme.color_fill_quaternary
                } else {
                    theme.color_fill_tertiary
                });
                if let Some(h) = toggle_h {
                    hdr = hdr.on_press(rune::TxHandler::from_erased(move |s, tx| h(s, &k, tx)));
                } else {
                    let st = store.clone();
                    let sc = scope.to_owned();
                    hdr = hdr.on_press(rune::TxHandler::from_erased(move |_, _| {
                        let init = init_clone.clone();
                        st.update(&sc, &col_key, || CollapseState(init), |entry| {
                            Self::toggle_key(&mut entry.0, &k, accordion);
                        });
                    }));
                }
            }

            let mut panel = col().w_full().child(hdr);
            if expanded {
                let mut body = col().w_full().child(item.content);
                if self.ghost {
                    body = body.px(hdr_px).py(body_pad * 0.75);
                } else if self.bordered {
                    body = body
                        .padding(body_pad)
                        .fill(theme.color_bg_container)
                        .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary);
                } else {
                    body = body.pt(4.0).px(hdr_px).pb(body_pad);
                }
                panel = panel.child(body);
            }
            if !self.ghost && idx + 1 < len {
                panel = panel.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);
            }
            root = root.child(panel);
        }
        root
    }
}
