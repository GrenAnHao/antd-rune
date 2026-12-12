//! Ant Design `Tabs` (`Line`, `Card`, `EditableCard`) (`Navigation`).

use rune::{Color, Cursor, El, TextStyle, Tx, col, el, row, text};
use rune_headless::StrHandler;

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabsType {
    #[default]
    Line,
    Card,
    EditableCard,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabPosition {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

/// One tab pane in `Tabs`.
pub struct TabPane {
    pub key: String,
    pub label: String,
    pub icon: Option<&'static rune::Icon>,
    pub disabled: bool,
    pub closable: bool,
    pub content: El,
}

impl TabPane {
    pub fn new(key: impl Into<String>, label: impl Into<String>, content: El) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            closable: true,
            content,
        }
    }

    pub fn icon(mut self, icon: &'static rune::Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }
}

/// Ant Design `Tabs` container with `Line`, `Card`, and `EditableCard` modes.
pub struct Tabs {
    key: String,
    active_key: String,
    tabs_type: TabsType,
    position: TabPosition,
    size: Option<ComponentSize>,
    items: Vec<TabPane>,
    extra: Option<El>,
    on_change: Option<StrHandler>,
    on_close: Option<StrHandler>,
    on_add: Option<rune::TxHandler>,
}

impl Tabs {
    pub fn new(key: impl Into<String>, active_key: impl Into<String>, items: Vec<TabPane>) -> Self {
        Self {
            key: key.into(),
            active_key: active_key.into(),
            tabs_type: TabsType::Line,
            position: TabPosition::Top,
            size: None,
            items,
            extra: None,
            on_change: None,
            on_close: None,
            on_add: None,
        }
    }

    pub fn tabs_type(mut self, ty: TabsType) -> Self {
        self.tabs_type = ty;
        self
    }

    pub fn position(mut self, pos: TabPosition) -> Self {
        self.position = pos;
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn extra(mut self, extra: El) -> Self {
        self.extra = Some(extra);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_close = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn on_add<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_add = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(mut self, theme: &AntTheme) -> El {
        let is_card = matches!(self.tabs_type, TabsType::Card | TabsType::EditableCard);
        let vertical = matches!(self.position, TabPosition::Left | TabPosition::Right);
        let size = self.size.unwrap_or(ComponentSize::Middle);

        // Official Ant Design v6 `tabs/style/index.ts`:
        // cardHeight: SM = controlHeight (32), MD = controlHeightLG (40), LG = controlHeightLG + 8 (48)
        let (card_h, card_px, card_r, line_py, title_font) = match size {
            ComponentSize::Small => (
                theme.control_height,
                theme.padding_xs,
                theme.border_radius,
                theme.padding_xs,
                theme.font_base(),
            ),
            ComponentSize::Middle => (
                theme.control_height_lg,
                theme.padding,
                theme.border_radius_lg,
                theme.padding_sm,
                theme.font_base(),
            ),
            ComponentSize::Large => (
                theme.control_height_lg + 8.0,
                theme.padding,
                theme.border_radius_lg,
                theme.padding,
                theme.font_lg(),
            ),
        };
        let active_font = TextStyle::new(title_font.size, 500.0).lh(title_font.line_height);
        let icon_sz = if size == ComponentSize::Large { 16.0 } else { 14.0 };
        let line_gap = if size == ComponentSize::Small || theme.compact {
            24.0
        } else {
            32.0
        };

        let strip_border = match self.position {
            TabPosition::Top => [0.0, 0.0, 1.0, 0.0],
            TabPosition::Bottom => [1.0, 0.0, 0.0, 0.0],
            TabPosition::Left => [0.0, 1.0, 0.0, 0.0],
            TabPosition::Right => [0.0, 0.0, 0.0, 1.0],
        };
        let card_corners = match self.position {
            TabPosition::Top => [card_r, card_r, 0.0, 0.0],
            TabPosition::Bottom => [0.0, 0.0, card_r, card_r],
            TabPosition::Left => [card_r, 0.0, 0.0, card_r],
            TabPosition::Right => [0.0, card_r, card_r, 0.0],
        };
        let active_card_sides = match self.position {
            TabPosition::Top => [1.0, 1.0, 0.0, 1.0],
            TabPosition::Bottom => [0.0, 1.0, 1.0, 1.0],
            TabPosition::Left => [1.0, 0.0, 1.0, 1.0],
            TabPosition::Right => [1.0, 1.0, 1.0, 0.0],
        };
        let ink_sides = match self.position {
            TabPosition::Top => [0.0, 0.0, 2.0, 0.0],
            TabPosition::Bottom => [2.0, 0.0, 0.0, 0.0],
            TabPosition::Left => [0.0, 2.0, 0.0, 0.0],
            TabPosition::Right => [0.0, 0.0, 0.0, 2.0],
        };

        let make_card_seam = || {
            if vertical {
                el().w_full()
                    .h(2.0)
                    .border_sides(strip_border, theme.color_border_secondary)
            } else {
                el().w(2.0)
                    .h(card_h)
                    .border_sides(strip_border, theme.color_border_secondary)
            }
        };

        let mut active_content: Option<El> = None;
        let mut tab_strip = if vertical {
            col().min_w(140.0).gap(if is_card { 0.0 } else { theme.margin })
        } else {
            row()
                .w_full()
                .center_y()
                .gap(if is_card { 0.0 } else { line_gap })
        }
        .role("tablist");

        // For Line tabs, draw the strip baseline directly.
        // For Card/EditableCard tabs, each inactive tab + 2px seam + trailing spacer draws the 1px line
        // so the active card's panel-facing edge merges seamlessly into the container surface below.
        if !is_card {
            tab_strip = tab_strip.border_sides(strip_border, theme.color_border_secondary);
        }

        let items = std::mem::take(&mut self.items);
        let item_count = items.len();
        for (idx, pane) in items.into_iter().enumerate() {
            if is_card && idx > 0 {
                tab_strip = tab_strip.child(make_card_seam());
            }

            let is_active = pane.key == self.active_key;
            if is_active {
                active_content = Some(pane.content);
            }
            let fg = if pane.disabled {
                theme.color_text_disabled
            } else if is_active {
                theme.primary.base
            } else {
                theme.color_text
            };
            let a11y_label = if pane.label.trim().is_empty() {
                pane.key.clone()
            } else {
                pane.label.clone()
            };

            let mut tab = row()
                .key(format!("{}/tab-{}", self.key, pane.key))
                .role("tab")
                .label(a11y_label.clone())
                .a11y_selected(is_active)
                .center_y()
                .gap(8.0)
                .focusable(!pane.disabled)
                .keyboard_focus_only();

            if is_card {
                let card_sides = if is_active {
                    active_card_sides
                } else {
                    [1.0, 1.0, 1.0, 1.0]
                };
                tab = tab
                    .px(card_px)
                    .h(card_h)
                    .corners(card_corners)
                    .border_sides(card_sides, theme.color_border_secondary)
                    .border_layout()
                    .fill(if is_active {
                        theme.color_bg_container
                    } else {
                        theme.color_fill_alter
                    });
                if vertical {
                    tab = tab.w_full();
                }
            } else {
                if vertical {
                    tab = tab.w_full().py(theme.padding_xs).px(theme.padding_lg);
                } else {
                    tab = tab.py(line_py);
                }
                tab = tab.border_sides(
                    ink_sides,
                    if is_active {
                        theme.components.tabs_ink_bar_color
                    } else {
                        Color::TRANSPARENT
                    },
                );
            }

            let hover_tint = (!pane.disabled && !is_active).then_some(theme.primary.hover);
            if let Some(ic) = pane.icon {
                let mut builder = AntIcon::new(ic).size(icon_sz).color(fg);
                if let Some(hc) = hover_tint {
                    builder = builder.group_color(hc);
                }
                tab = tab.child(builder.build(theme));
            }
            let mut label_el = text(pane.label)
                .font(if is_active { active_font } else { title_font })
                .color(fg);
            if let Some(hc) = hover_tint {
                label_el = label_el.group_color(hc);
            }
            tab = tab.child(label_el);

            if self.tabs_type == TabsType::EditableCard && pane.closable && !pane.disabled {
                let close_k = pane.key.clone();
                let mut x_btn = el()
                    .key(format!("{}/close-{}", self.key, pane.key))
                    .role("button")
                    .label(format!("Close {a11y_label}"))
                    .w(16.0)
                    .h(16.0)
                    .center()
                    .radius(4.0)
                    .hover_group_pointer()
                    .hover_fill(theme.color_fill_secondary)
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .focus_ring(2.0, 1.0, theme.primary.border)
                    .child(
                        AntIcon::new(&crate::icons::CLOSE)
                            .size(10.0)
                            .color(theme.color_text_tertiary)
                            .group_color(theme.color_text)
                            .build(theme),
                    );
                if let Some(close_h) = self.on_close.clone() {
                    x_btn = x_btn.on_press(rune::TxHandler::from_erased(move |s, tx| close_h(s, &close_k, tx)));
                }
                tab = tab.child(x_btn);
            }

            if !pane.disabled {
                tab = tab
                    .hover_group_pointer()
                    .cursor(Cursor::Pointer)
                    .focus_ring(2.0, 1.0, theme.primary.border);
                if let Some(chg_h) = self.on_change.clone() {
                    let k = pane.key.clone();
                    tab = tab.on_press(rune::TxHandler::from_erased(move |s, tx| chg_h(s, &k, tx)));
                }
            } else {
                tab = tab.disabled(true).cursor(Cursor::NotAllowed);
            }

            tab_strip = tab_strip.child(tab);
        }

        if self.tabs_type == TabsType::EditableCard {
            if item_count > 0 {
                tab_strip = tab_strip.child(make_card_seam());
            }
            let mut add_btn = el()
                .key(format!("{}/add", self.key))
                .role("button")
                .label("Add tab")
                .w(card_h)
                .h(card_h)
                .center()
                .corners(card_corners)
                .border(1.0, theme.color_border_secondary)
                .border_layout()
                .fill(Color::TRANSPARENT)
                .hover_group_pointer()
                .hover_fill(theme.color_fill_quaternary)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .focus_ring(2.0, 1.0, theme.primary.border)
                .child(
                    AntIcon::new(&crate::icons::PLUS)
                        .size(13.0)
                        .color(theme.color_text)
                        .group_color(theme.primary.hover)
                        .build(theme),
                );
            if let Some(add_h) = self.on_add {
                add_btn = add_btn.on_press(add_h);
            }
            tab_strip = tab_strip.child(add_btn);
        }

        if !vertical {
            if is_card {
                let mut tail = row()
                    .grow(1.0)
                    .h(card_h)
                    .center_y()
                    .justify_end()
                    .border_sides(strip_border, theme.color_border_secondary);
                if let Some(extra) = self.extra {
                    tail = tail.child(extra);
                }
                tab_strip = tab_strip.child(tail);
            } else {
                tab_strip = tab_strip.child(rune::spacer());
                if let Some(extra) = self.extra {
                    tab_strip = tab_strip.child(extra);
                }
            }
        }

        let panel = col()
            .key(format!("{}/panel", self.key))
            .role("tabpanel")
            .w_full()
            .pt(if vertical || self.position == TabPosition::Bottom {
                0.0
            } else {
                theme.margin
            })
            .children(active_content);

        match self.position {
            TabPosition::Top => col().key(self.key).w_full().child(tab_strip).child(panel),
            TabPosition::Bottom => col()
                .key(self.key)
                .w_full()
                .gap(theme.margin)
                .child(panel)
                .child(tab_strip),
            TabPosition::Left => row()
                .key(self.key)
                .w_full()
                .gap(theme.padding_lg)
                .items_start()
                .child(tab_strip)
                .child(panel.grow(1.0).min_w(0.0)),
            TabPosition::Right => row()
                .key(self.key)
                .w_full()
                .gap(theme.padding_lg)
                .items_start()
                .child(panel.grow(1.0).min_w(0.0))
                .child(tab_strip),
        }
    }
}
