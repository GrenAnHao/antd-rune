//! Ant Design `Anchor` table-of-contents navigation (`Navigation`).

use rune::{Color, Cursor, El, Tx, col, el, row, text};
use rune_headless::StrHandler;

use crate::theme::AntTheme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AnchorDirection {
    #[default]
    Vertical,
    Horizontal,
}

/// One TOC link entry in `Anchor`.
#[derive(Clone)]
pub struct AnchorLink {
    pub key: String,
    pub title: String,
    pub target_key: String,
    pub children: Vec<AnchorLink>,
}

impl AnchorLink {
    pub fn new(key: impl Into<String>, title: impl Into<String>, target_key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            target_key: target_key.into(),
            children: Vec::new(),
        }
    }

    pub fn children(mut self, children: Vec<AnchorLink>) -> Self {
        self.children = children;
        self
    }
}

/// Sticky outline indicator (`Anchor`).
pub struct Anchor {
    key: String,
    active_key: String,
    direction: AnchorDirection,
    items: Vec<AnchorLink>,
    on_click: Option<StrHandler>,
}

impl Anchor {
    pub fn new(key: impl Into<String>, active_key: impl Into<String>, items: Vec<AnchorLink>) -> Self {
        Self {
            key: key.into(),
            active_key: active_key.into(),
            direction: AnchorDirection::Vertical,
            items,
            on_click: None,
        }
    }

    pub fn direction(mut self, dir: AnchorDirection) -> Self {
        self.direction = dir;
        self
    }

    pub fn on_click<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_click = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        if self.direction == AnchorDirection::Horizontal {
            let mut r = row()
                .key(self.key.clone())
                .role("navigation")
                .label("Anchor")
                .w_full()
                .gap(theme.padding)
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);

            for item in &self.items {
                let active = item.key == self.active_key;
                let a11y_label = if item.title.trim().is_empty() {
                    item.key.clone()
                } else {
                    item.title.clone()
                };
                let fg = if active {
                    theme.primary.base
                } else {
                    theme.color_text
                };

                let mut label_el = text(item.title.clone()).font(theme.font_base()).color(fg);
                if !active {
                    label_el = label_el.group_color(theme.primary.hover);
                }

                let mut link = el()
                    .key(format!("{}/{}", self.key, item.key))
                    .role("link")
                    .label(a11y_label)
                    .py(theme.padding_xs)
                    .border_sides(
                        [0.0, 0.0, 2.0, 0.0],
                        if active { theme.primary.base } else { Color::TRANSPARENT },
                    )
                    .hover_group_pointer()
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .focus_ring(2.0, 1.0, theme.primary.border)
                    .child(label_el);

                let k = item.key.clone();
                let target = item.target_key.clone();
                let cb = self.on_click.clone();
                link = link.on_press(rune::TxHandler::from_erased(move |s, tx| {
                    tx.scroll_into_view(&target);
                    if let Some(h) = &cb {
                        h(s, &k, tx);
                    }
                }));
                r = r.child(link);
            }
            return r;
        }

        // Seamless vertical 2px rail: zero gap between link rows so the left border forms a continuous line.
        let mut list = col()
            .key(self.key.clone())
            .role("navigation")
            .label("Anchor")
            .w_full()
            .gap(0.0);
        for item in &self.items {
            list = list.child(self.render_link(item, 0, theme));
        }
        list
    }

    fn render_link(&self, item: &AnchorLink, depth: usize, theme: &AntTheme) -> El {
        let active = item.key == self.active_key;
        let k = item.key.clone();
        let target = item.target_key.clone();
        let cb = self.on_click.clone();

        let a11y_label = if item.title.trim().is_empty() {
            item.key.clone()
        } else {
            item.title.clone()
        };

        let pad_block = if depth == 0 {
            theme.padding_xxs
        } else {
            (theme.padding_xxs * 0.5).max(2.0)
        };
        let indent = theme.padding_sm + (depth as f32) * theme.padding_sm;
        let fg = if active {
            theme.primary.base
        } else if depth == 0 {
            theme.color_text
        } else {
            theme.color_text_secondary
        };

        let mut label_el = text(item.title.clone())
            .truncate()
            .font(theme.font_base())
            .color(fg);
        if !active {
            label_el = label_el.group_color(theme.primary.hover);
        }

        let link = row()
            .key(format!("{}/{}", self.key, item.key))
            .role("link")
            .label(a11y_label)
            .w_full()
            .min_w(0.0)
            .pl(indent)
            .py(pad_block)
            .border_sides(
                [0.0, 0.0, 0.0, 2.0],
                if active { theme.primary.base } else { theme.color_split },
            )
            .hover_group_pointer()
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .focus_ring(2.0, 1.0, theme.primary.border)
            .on_press(rune::TxHandler::from_erased(move |s, tx| {
                tx.scroll_into_view(&target);
                if let Some(h) = &cb {
                    h(s, &k, tx);
                }
            }))
            .child(label_el);

        if item.children.is_empty() {
            link
        } else {
            let mut c = col().w_full().gap(0.0).child(link);
            for child in &item.children {
                c = c.child(self.render_link(child, depth + 1, theme));
            }
            c
        }
    }
}
