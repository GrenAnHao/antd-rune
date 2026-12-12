//! Ant Design `Dropdown` and `DropdownButton` (`Navigation`).

use rune::{Color, Cursor, El, ScrollSpec, Side, Transition, Tx, col, el, row, text};
use rune_headless::{Acts, StrHandler};

use crate::general::{Button, ButtonType};
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, Placement};

/// An entry in a `Dropdown` menu.
#[derive(Clone)]
pub struct DropdownItem {
    pub key: String,
    pub label: String,
    pub icon: Option<&'static rune::Icon>,
    pub disabled: bool,
    pub danger: bool,
    pub divider_before: bool,
}

impl DropdownItem {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            danger: false,
            divider_before: false,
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

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn divider_before(mut self) -> Self {
        self.divider_before = true;
        self
    }
}

/// Anchored `Dropdown` menu mounted into `OverlayLayer::popups`.
pub struct Dropdown {
    key: String,
    trigger: El,
    items: Vec<DropdownItem>,
    open: bool,
    placement: Placement,
    arrow: bool,
    on_close: Option<rune::TxHandler>,
    on_select: Option<StrHandler>,
}

impl Dropdown {
    pub fn new(key: impl Into<String>, trigger: El, items: Vec<DropdownItem>) -> Self {
        Self {
            key: key.into(),
            trigger,
            items,
            open: false,
            placement: Placement::BottomLeft,
            arrow: false,
            on_close: None,
            on_select: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = arrow;
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, val, tx| {
            f(s.downcast::<S>(), val, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let trigger_key = format!("{}/trigger", self.key);
        // Critical: `.w_fit().h_fit()` hugs trigger bounds so anchored popups never drift horizontally.
        let trigger = el().key(trigger_key.clone()).w_fit().h_fit().child(self.trigger);

        if self.open {
            if let Some(close_h) = self.on_close.clone() {
                layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_h));
            }

            let item_h = theme.control_height;
            let item_px = theme.padding_sm;
            let icon_sz = if theme.compact { 12.0 } else { 14.0 };

            let mut list = col().w_full().min_w(140.0).gap(2.0);

            for (idx, item) in self.items.into_iter().enumerate() {
                if item.divider_before {
                    list = list.child(el().w_full().h(1.0).my(theme.margin_xxs).fill(theme.color_split));
                }
                let fg = if item.disabled {
                    theme.color_text_disabled
                } else if item.danger {
                    theme.error.base
                } else {
                    theme.color_text
                };
                // Official Ant Design v6 `dropdown/style/status.ts`:
                // danger hover fills solid `colorError` with `colorTextLightSolid` foreground.
                let (hover_bg, press_bg, hover_fg) = if item.disabled {
                    (Color::TRANSPARENT, Color::TRANSPARENT, None)
                } else if item.danger {
                    (theme.error.base, theme.error.active, Some(theme.color_text_light_solid))
                } else {
                    (theme.color_fill_tertiary, theme.color_fill_secondary, None)
                };

                let a11y_label = if item.label.trim().is_empty() {
                    item.key.clone()
                } else {
                    item.label.clone()
                };
                let mut row_el = row()
                    .key(format!("{}/item-{idx}", self.key))
                    .role("menuitem")
                    .label(a11y_label)
                    .w_full()
                    .h(item_h)
                    .px(item_px)
                    .gap(theme.margin_xs)
                    .center_y()
                    .radius(theme.border_radius_sm)
                    .focusable(!item.disabled)
                    .keyboard_focus_only();

                if !item.disabled {
                    row_el = row_el
                        .hover_group_pointer()
                        .hover_fill(hover_bg)
                        .press_fill(press_bg)
                        .cursor(Cursor::Pointer)
                        .focus_ring(2.0, 1.0, theme.primary.border);
                } else {
                    row_el = row_el.disabled(true).cursor(Cursor::NotAllowed);
                }

                if let Some(ic) = item.icon {
                    let mut ic_b = AntIcon::new(ic).size(icon_sz).color(fg);
                    if let Some(hfg) = hover_fg {
                        ic_b = ic_b.group_color(hfg);
                    }
                    row_el = row_el.child(ic_b.build(theme));
                }
                let mut lbl = text(item.label).font(theme.font_base()).color(fg);
                if let Some(hfg) = hover_fg {
                    lbl = lbl.group_color(hfg);
                }
                row_el = row_el.child(lbl);

                if !item.disabled {
                    let item_key = item.key.clone();
                    let on_select = self.on_select.clone();
                    let on_close = self.on_close.clone();
                    row_el = row_el.on_press(
                        rune::TxHandler::from_erased(move |mut s: rune::StateAccess<'_>, tx: &mut Tx| {
                            if let Some(sel) = &on_select {
                                sel(s.reborrow(), &item_key, tx);
                            }
                            if let Some(close) = &on_close {
                                close.call(s, tx);
                            }
                        }),
                    );
                }
                list = list.child(row_el);
            }

            let (side, align) = self.placement.to_side_align();
            let offset_px = if self.arrow { 8.0 } else { 4.0 };
            let scrolled_list = list.max_h(312.0).scroll(ScrollSpec { stick_bottom: false });
            let mut card = col()
                .key(format!("{}/menu", self.key))
                .role("menu")
                .padding(theme.padding_xxs)
                .radius(theme.border_radius_lg)
                .fill(theme.color_bg_elevated)
                .child(scrolled_list)
                .anchored_fit(trigger_key, side, align, offset_px);
            if self.arrow {
                let mut diamond = el()
                    .w(8.0)
                    .h(8.0)
                    .radius(1.5)
                    .fill(theme.color_bg_elevated)
                    .rotate(std::f32::consts::FRAC_PI_4);
                if theme.dark {
                    diamond = diamond.border(1.0, theme.color_border_secondary);
                }
                let arrow_wrap = match side {
                    Side::Bottom => el().pin(Some(0.0), Some(-4.0), Some(0.0), None).h(8.0).center().child(diamond),
                    Side::Top => el().pin(Some(0.0), None, Some(0.0), Some(-4.0)).h(8.0).center().child(diamond),
                    Side::Right => el().pin(Some(-4.0), Some(0.0), None, Some(0.0)).w(8.0).center().child(diamond),
                    Side::Left => el().pin(None, Some(0.0), Some(-4.0), Some(0.0)).w(8.0).center().child(diamond),
                };
                card = card.child(arrow_wrap);
            }
            if theme.motion {
                let (ox, oy) = match side {
                    Side::Bottom => (0.0, -4.0),
                    Side::Top => (0.0, 4.0),
                    Side::Right => (-4.0, 0.0),
                    Side::Left => (4.0, 0.0),
                };
                card = card.transition(Transition::offset(ox, oy).combined(Transition::opacity()));
            }
            if theme.dark {
                card = card.border(1.0, theme.color_border_secondary);
            }
            card = theme.apply_shadow(card, &theme.box_shadow_secondary);
            if let Some(close_h) = self.on_close {
                card = card.on_escape_handler(close_h);
            }
            layer.push_popup(card);
        }

        trigger
    }
}

/// Split button pairing a primary action button with a `Dropdown` trigger (`Dropdown.Button`).
pub struct DropdownButton {
    key: String,
    label: String,
    button_type: ButtonType,
    size: Option<ComponentSize>,
    danger: bool,
    disabled: bool,
    open: bool,
    items: Vec<DropdownItem>,
    acts: Acts,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_select: Option<StrHandler>,
}

impl DropdownButton {
    pub fn new(key: impl Into<String>, label: impl Into<String>, items: Vec<DropdownItem>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            button_type: ButtonType::Default,
            size: None,
            danger: false,
            disabled: false,
            open: false,
            items,
            acts: Acts::new(),
            on_toggle: None,
            on_close: None,
            on_select: None,
        }
    }

    pub fn button_type(mut self, ty: ButtonType) -> Self {
        self.button_type = ty;
        self
    }

    pub fn primary(mut self) -> Self {
        self.button_type = ButtonType::Primary;
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(rune::TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, val, tx| {
            f(s.downcast::<S>(), val, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let sz = self.size.unwrap_or(theme.component_size);
        let r = match sz {
            ComponentSize::Small => theme.border_radius_sm,
            ComponentSize::Middle => theme.border_radius,
            ComponentSize::Large => theme.border_radius_lg,
        };
        let h = theme.size_height(sz);

        let left_btn = Button::new(self.label)
            .key(format!("{}/action", self.key))
            .button_type(self.button_type)
            .size(sz)
            .danger(self.danger)
            .disabled(self.disabled)
            .corners([r, 0.0, 0.0, r]);
        let mut left = left_btn.build(theme);
        left = self.acts.apply(left, !self.disabled);

        let mut right_btn = Button::icon_only(&crate::icons::DOWN)
            .key(format!("{}/more", self.key))
            .tooltip("More actions")
            .button_type(self.button_type)
            .size(sz)
            .danger(self.danger)
            .disabled(self.disabled)
            .corners([0.0, r, r, 0.0]);
        if matches!(self.button_type, ButtonType::Default | ButtonType::Dashed) {
            right_btn = right_btn.border_sides([1.0, 1.0, 1.0, 0.0]);
        }
        if let Some(t) = self.on_toggle {
            right_btn = right_btn.on_press_handler(t);
        }

        let mut trigger = row().gap(0.0).center_y().child(left);
        if self.button_type == ButtonType::Primary && !self.disabled {
            trigger = trigger.child(
                el().w(1.0)
                    .h(h)
                    .fill(theme.components.button_primary_color.alpha(0.25)),
            );
        }
        trigger = trigger.child(right_btn.build(theme));

        Dropdown {
            key: self.key,
            trigger,
            items: self.items,
            open: self.open,
            placement: Placement::BottomRight,
            arrow: false,
            on_close: self.on_close,
            on_select: self.on_select,
        }
        .build(theme, layer)
    }
}
