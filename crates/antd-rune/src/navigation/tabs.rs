//! Ant Design `Tabs` (`Line`, `Card`, `EditableCard`) (`Navigation`).

use rune::{Color, Cursor, El, TextStyle, Tx, col, el, row, text};
use rune_headless::StrHandler;

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::IconSource;
use crate::types::ComponentSize;

/// Store-backed uncontrolled active tab key fallback when `Tabs` omits `on_change`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct TabsActiveState(String);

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

/// Horizontal alignment of a custom-width ink indicator bar (Ant Design v5.13 `indicator.align`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabIndicatorAlign {
    Start,
    #[default]
    Center,
    End,
}

/// One tab pane in `Tabs`.
pub struct TabPane {
    pub key: String,
    pub label: String,
    pub icon: Option<IconSource>,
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

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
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

/// Ant Design `Tabs` container with `Line`, `Card`, and `EditableCard` modes, `centered`,
/// `extra_left`/`extra`, `hide_add`, custom `indicator_size`/`indicator_align`, and uncontrolled fallback.
pub struct Tabs {
    key: String,
    active_key: String,
    tabs_type: TabsType,
    position: TabPosition,
    size: Option<ComponentSize>,
    centered: bool,
    hide_add: bool,
    tab_bar_gutter: Option<f32>,
    indicator_size: Option<f32>,
    indicator_align: TabIndicatorAlign,
    add_icon: IconSource,
    remove_icon: IconSource,
    items: Vec<TabPane>,
    extra_left: Option<El>,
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
            centered: false,
            hide_add: false,
            tab_bar_gutter: None,
            indicator_size: None,
            indicator_align: TabIndicatorAlign::Center,
            add_icon: (&crate::icons::PLUS).into(),
            remove_icon: (&crate::icons::CLOSE).into(),
            items,
            extra_left: None,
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

    /// Centers horizontal tab labels across the tab strip (matching Ant Design `centered`).
    pub fn centered(mut self, centered: bool) -> Self {
        self.centered = centered;
        self
    }

    /// Hides the built-in `+` button in `EditableCard` mode (`hideAdd`).
    pub fn hide_add(mut self, hide: bool) -> Self {
        self.hide_add = hide;
        self
    }

    /// Custom spacing in px between adjacent `Line` tabs (`tabBarGutter`).
    pub fn tab_bar_gutter(mut self, px: f32) -> Self {
        self.tab_bar_gutter = Some(px.max(0.0));
        self
    }

    /// Custom fixed width (in px) for the active Line ink bar (`indicator.size`, v5.13).
    pub fn indicator_size(mut self, px: f32) -> Self {
        self.indicator_size = Some(px.max(4.0));
        self
    }

    /// Alignment of a custom-width ink bar under the active tab (`indicator.align`, v5.13).
    pub fn indicator_align(mut self, align: TabIndicatorAlign) -> Self {
        self.indicator_align = align;
        self
    }

    pub fn add_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.add_icon = icon.into();
        self
    }

    pub fn remove_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.remove_icon = icon.into();
        self
    }

    /// Extra content mounted to the left of horizontal tabs (`tabBarExtraContent.left`).
    pub fn extra_left(mut self, extra: El) -> Self {
        self.extra_left = Some(extra);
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

    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let close_word = cx.locale().common.close.clone();
        let controlled = self.on_change.is_some();
        let active_key = if controlled {
            self.active_key.clone()
        } else {
            store
                .get::<TabsActiveState>(&scope, &self.key)
                .map_or_else(|| self.active_key.clone(), |s| s.0)
        };

        let is_card = matches!(self.tabs_type, TabsType::Card | TabsType::EditableCard);
        let vertical = matches!(self.position, TabPosition::Left | TabPosition::Right);
        let size = self.size.unwrap_or(ComponentSize::Middle);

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
        let line_gap = self.tab_bar_gutter.unwrap_or(if size == ComponentSize::Small || theme.compact {
            24.0
        } else {
            32.0
        });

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

        let make_card_seam = || {
            if vertical {
                el().w_full().h(2.0).border_sides(strip_border, theme.color_border_secondary)
            } else {
                el().w(2.0).h(card_h).border_sides(strip_border, theme.color_border_secondary)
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

        if !is_card {
            tab_strip = tab_strip.border_sides(strip_border, theme.color_border_secondary);
        }
        if !vertical {
            if let Some(left_ex) = self.extra_left {
                tab_strip = tab_strip.child(left_ex);
            }
            if self.centered {
                tab_strip = tab_strip.child(rune::spacer());
            }
        }

        let items = std::mem::take(&mut self.items);
        let item_count = items.len();
        let custom_ind = !is_card && !vertical && self.indicator_size.is_some();

        for (idx, pane) in items.into_iter().enumerate() {
            if is_card && idx > 0 {
                tab_strip = tab_strip.child(make_card_seam());
            }

            let is_active = pane.key == active_key;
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

            let mut tab_row = row().center_y().gap(8.0);
            let hover_tint = (!pane.disabled && !is_active).then_some(theme.primary.hover);
            if let Some(ic) = pane.icon {
                let mut builder = AntIcon::new(ic).size(icon_sz).color(fg);
                if let Some(hc) = hover_tint {
                    builder = builder.group_color(hc);
                }
                tab_row = tab_row.child(builder.build(cx));
            }
            let mut label_el = text(pane.label)
                .font(if is_active { active_font } else { title_font })
                .color(fg);
            if let Some(hc) = hover_tint {
                label_el = label_el.group_color(hc);
            }
            tab_row = tab_row.child(label_el);

            if self.tabs_type == TabsType::EditableCard && pane.closable && !pane.disabled {
                let close_k = pane.key.clone();
                let mut x_btn = el()
                    .key(format!("{}/close-{}", self.key, pane.key))
                    .role("button")
                    .label(format!("{close_word} {a11y_label}"))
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
                        AntIcon::new(self.remove_icon.clone())
                            .size(10.0)
                            .color(theme.color_text_tertiary)
                            .group_color(theme.color_text)
                            .build(cx),
                    );
                if let Some(close_h) = self.on_close.clone() {
                    x_btn = x_btn.on_press(rune::TxHandler::from_erased(move |s, tx| close_h(s, &close_k, tx)));
                }
                tab_row = tab_row.child(x_btn);
            }

            let mut tab = if custom_ind {
                let ind_w = self.indicator_size.unwrap_or(20.0);
                let mut ind_bar = el().w(ind_w).h(2.0);
                if is_active {
                    let mut bar = el()
                        .key(format!("{}/ink-{}", self.key, pane.key))
                        .matched(format!("tabs-ink:{}", self.key))
                        .matched_motion(crate::motion::slide_anim(theme))
                        .w(ind_w)
                        .h(2.0)
                        .radius(1.0)
                        .fill(theme.components.tabs_ink_bar_color)
                        .inert();
                    if theme.motion {
                        bar = bar.animated_changes();
                    }
                    ind_bar = ind_bar.child(bar);
                }
                let mut c = col().py(line_py).gap(4.0);
                c = match self.indicator_align {
                    TabIndicatorAlign::Start => c.items_start(),
                    TabIndicatorAlign::Center => c.items_center(),
                    TabIndicatorAlign::End => c.items_end(),
                };
                if self.position == TabPosition::Bottom {
                    c.child(ind_bar).child(tab_row)
                } else {
                    c.child(tab_row).child(ind_bar)
                }
            } else if is_card {
                let card_sides = if is_active { active_card_sides } else { [1.0, 1.0, 1.0, 1.0] };
                let mut c = tab_row
                    .px(card_px)
                    .h(card_h)
                    .corners(card_corners)
                    .border_sides(card_sides, theme.color_border_secondary)
                    .border_layout()
                    .fill(if is_active { theme.color_bg_container } else { theme.color_fill_alter });
                if vertical {
                    c = c.w_full();
                }
                c
            } else {
                let mut c = if vertical {
                    tab_row.w_full().py(theme.padding_xs).px(theme.padding_lg)
                } else {
                    tab_row.py(line_py)
                };
                if is_active {
                    let mut ink = el()
                        .key(format!("{}/ink-{}", self.key, pane.key))
                        .matched(format!("tabs-ink:{}", self.key))
                        .matched_motion(crate::motion::slide_anim(theme))
                        .fill(theme.components.tabs_ink_bar_color)
                        .inert();
                    ink = match self.position {
                        TabPosition::Top => ink.pin(Some(0.0), None, Some(0.0), Some(0.0)).h(2.0),
                        TabPosition::Bottom => ink.pin(Some(0.0), Some(0.0), Some(0.0), None).h(2.0),
                        TabPosition::Left => ink.pin(None, Some(0.0), Some(0.0), Some(0.0)).w(2.0),
                        TabPosition::Right => ink.pin(Some(0.0), Some(0.0), None, Some(0.0)).w(2.0),
                    };
                    if theme.motion {
                        ink = ink.animated_changes();
                    }
                    c = c.child(ink);
                }
                c
            };

            tab = tab
                .key(format!("{}/tab-{}", self.key, pane.key))
                .role("tab")
                .label(a11y_label)
                .a11y_selected(is_active)
                .focusable(!pane.disabled)
                .keyboard_focus_only();

            if !pane.disabled {
                let tabs_id = self.key.clone();
                let k = pane.key.clone();
                let chg_h = self.on_change.clone();
                let store = store.clone();
                let scope = scope.clone();
                tab = tab
                    .hover_group_pointer()
                    .cursor(Cursor::Pointer)
                    .focus_ring(2.0, 1.0, theme.primary.border)
                    .on_press(rune::TxHandler::from_erased(move |s, tx| {
                        if !controlled {
                            store.set(&scope, &tabs_id, TabsActiveState(k.clone()));
                        }
                        if let Some(h) = &chg_h {
                            h(s, &k, tx);
                        }
                    }));
            } else {
                tab = tab.disabled(true).cursor(Cursor::NotAllowed);
            }

            tab_strip = tab_strip.child(tab);
        }

        if self.tabs_type == TabsType::EditableCard && !self.hide_add {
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
                    AntIcon::new(self.add_icon)
                        .size(13.0)
                        .color(theme.color_text)
                        .group_color(theme.primary.hover)
                        .build(cx),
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
            .pt(if vertical || self.position == TabPosition::Bottom { 0.0 } else { theme.margin })
            .children(active_content);

        match self.position {
            TabPosition::Top => col().key(self.key).w_full().child(tab_strip).child(panel),
            TabPosition::Bottom => col().key(self.key).w_full().gap(theme.margin).child(panel).child(tab_strip),
            TabPosition::Left => row().key(self.key).w_full().gap(theme.padding_lg).items_start().child(tab_strip).child(panel.grow(1.0).min_w(0.0)),
            TabPosition::Right => row().key(self.key).w_full().gap(theme.padding_lg).items_start().child(panel.grow(1.0).min_w(0.0)).child(tab_strip),
        }
    }
}
