//! Ant Design `Dropdown` and `DropdownButton` (`Navigation`).

use std::rc::Rc;

use rune::{El, StateAccess, Tx, el, row};
use rune_headless::{Acts, StrHandler};

use super::dropdown_menu::{
    DropdownRenderSpec, OpenChangeHandler, dropdown_open_state, render_dropdown,
    set_dropdown_open_state,
};
use crate::context::UiCtx;
use crate::general::{Button, ButtonType};
use crate::primitives::{IconSource, PartModifiers, Slot};
use crate::types::{ComponentSize, Placement};

/// Semantic part identifiers for `Dropdown` & `DropdownButton` overrides via `PartModifiers<DropdownPart>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DropdownPart {
    Root,
    Trigger,
    Popup,
    Item,
    GroupTitle,
    Divider,
    Arrow,
}

/// Custom popup wrapper/renderer (`popupRender(menu_el, cx)`).
pub type DropdownPopupRenderFn = Rc<dyn Fn(El, &UiCtx) -> El>;

/// Interaction mode that opens a [`Dropdown`] or [`DropdownButton`] menu
/// (aligned 1:1 with Ant Design `trigger?: ('click' | 'hover' | 'contextMenu')[]`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DropdownTrigger {
    #[default]
    Hover,
    Click,
    ContextMenu,
}

/// Reason a [`Dropdown`] open state change was requested
/// (aligned with Ant Design `onOpenChange(open, { source: 'trigger' | 'menu' })`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DropdownOpenSource {
    Trigger,
    Menu,
}

/// An entry, group, or submenu in a `Dropdown` menu.
#[derive(Clone)]
pub struct DropdownItem {
    pub key: String,
    pub label: String,
    pub label_slot: Option<Slot>,
    pub icon: Option<IconSource>,
    pub extra: Option<String>,
    pub selected: bool,
    pub disabled: bool,
    pub danger: bool,
    pub divider_before: bool,
    pub is_group: bool,
    pub children: Vec<DropdownItem>,
}

impl DropdownItem {
    pub fn new(key: impl Into<String>, label: impl Into<Slot>) -> Self {
        let slot = label.into();
        let plain = slot.search_text().unwrap_or("").to_owned();
        let label_slot = (!matches!(slot, Slot::Text(_))).then_some(slot);
        Self {
            key: key.into(),
            label: plain,
            label_slot,
            icon: None,
            extra: None,
            selected: false,
            disabled: false,
            danger: false,
            divider_before: false,
            is_group: false,
            children: Vec::new(),
        }
    }

    /// Creates a non-clickable section header with grouped child items (`type: 'group'`).
    pub fn group(
        key: impl Into<String>,
        label: impl Into<Slot>,
        children: Vec<DropdownItem>,
    ) -> Self {
        Self {
            is_group: true,
            children,
            ..Self::new(key, label)
        }
    }

    /// Creates a cascading submenu entry whose child list opens on hover/press (`children`).
    pub fn submenu(
        key: impl Into<String>,
        label: impl Into<Slot>,
        children: Vec<DropdownItem>,
    ) -> Self {
        Self {
            children,
            ..Self::new(key, label)
        }
    }

    /// Sets a custom [`Slot`] renderer for this item label.
    pub fn label_slot(mut self, slot: impl Into<Slot>) -> Self {
        let s = slot.into();
        if let Some(txt) = s.search_text() {
            self.label = txt.to_owned();
        }
        self.label_slot = Some(s);
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Right-aligned shortcut hint or metadata (Ant Design v5.21 `extra`).
    pub fn extra(mut self, extra: impl Into<String>) -> Self {
        self.extra = Some(extra.into());
        self
    }

    /// Marks this item as selected (Ant Design `selectable` menu highlight).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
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

/// Anchored `Dropdown` menu emitted via [`UiCtx::push_popup`] with `Hover` default trigger,
/// `Click`, `ContextMenu`, cascading submenus, item groups, and centered/corner arrow support.
pub struct Dropdown {
    key: String,
    trigger: El,
    items: Vec<DropdownItem>,
    open: Option<bool>,
    placement: Placement,
    arrow: bool,
    arrow_point_at_center: bool,
    disabled: bool,
    auto_close: bool,
    block: bool,
    triggers: Vec<DropdownTrigger>,
    mouse_enter_delay: f32,
    mouse_leave_delay: f32,
    popup_footer: Option<El>,
    popup_render: Option<DropdownPopupRenderFn>,
    parts: PartModifiers<DropdownPart>,
    on_close: Option<rune::TxHandler>,
    on_open_change: Option<OpenChangeHandler>,
    on_select: Option<StrHandler>,
}

impl Dropdown {
    pub fn new(key: impl Into<String>, trigger: El, items: Vec<DropdownItem>) -> Self {
        Self {
            key: key.into(),
            trigger,
            items,
            open: None,
            placement: Placement::BottomLeft,
            arrow: false,
            arrow_point_at_center: false,
            disabled: false,
            auto_close: true,
            block: false,
            triggers: vec![DropdownTrigger::Hover],
            mouse_enter_delay: 0.15,
            mouse_leave_delay: 0.10,
            popup_footer: None,
            popup_render: None,
            parts: PartModifiers::default(),
            on_close: None,
            on_open_change: None,
            on_select: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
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

    /// Shows the arrow and aligns it with the trigger's center (`arrow={{ pointAtCenter }}`).
    pub fn arrow_point_at_center(mut self, point_at_center: bool) -> Self {
        self.arrow = true;
        self.arrow_point_at_center = point_at_center;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controls whether selecting an item automatically closes the menu (default `true`).
    pub fn auto_close(mut self, auto_close: bool) -> Self {
        self.auto_close = auto_close;
        self
    }

    /// Stretches the trigger wrapper to fill container width (`w_full` instead of `w_fit`),
    /// ideal for full-width right-click `ContextMenu` regions.
    pub fn block(mut self, block: bool) -> Self {
        self.block = block;
        self
    }

    /// Sets a single interaction trigger mode (`Hover`, `Click`, or `ContextMenu`).
    pub fn trigger(mut self, mode: DropdownTrigger) -> Self {
        self.triggers = vec![mode];
        self
    }

    /// Sets multiple interaction trigger modes (e.g. `[DropdownTrigger::Hover, DropdownTrigger::Click]`).
    pub fn triggers(mut self, modes: impl IntoIterator<Item = DropdownTrigger>) -> Self {
        self.triggers = modes.into_iter().collect();
        self
    }

    /// Delay in seconds before opening on hover (Ant Design default `0.15`).
    pub fn mouse_enter_delay(mut self, secs: f32) -> Self {
        self.mouse_enter_delay = secs.max(0.0);
        self
    }

    /// Delay in seconds before closing after pointer leaves trigger and menu (Ant Design default `0.10`).
    pub fn mouse_leave_delay(mut self, secs: f32) -> Self {
        self.mouse_leave_delay = secs.max(0.0);
        self
    }

    /// Appends a custom footer block beneath the menu items (matching Ant Design `popupRender`).
    pub fn popup_footer(mut self, footer: El) -> Self {
        self.popup_footer = Some(footer);
        self
    }

    /// Customizes or wraps the rendered popup menu container (`popupRender`).
    pub fn popup_render(
        mut self,
        f: impl Fn(El, &UiCtx) -> El + 'static,
    ) -> Self {
        self.popup_render = Some(Rc::new(f));
        self
    }

    /// Attaches semantic part style/attribute overrides via [`PartModifiers<DropdownPart>`].
    pub fn parts(mut self, parts: PartModifiers<DropdownPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_open_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, DropdownOpenSource, &mut Tx) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(move |s: StateAccess<'_>, open, source, tx| {
            f(s.downcast::<S>(), open, source, tx);
        }));
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s: StateAccess<'_>, val, tx| {
            f(s.downcast::<S>(), val, tx);
        }));
        self
    }

    pub(crate) fn on_select_raw(mut self, h: StrHandler) -> Self {
        self.on_select = Some(h);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        render_dropdown(
            DropdownRenderSpec {
                key: self.key,
                trigger: self.trigger,
                items: self.items,
                open: self.open,
                placement: self.placement,
                arrow: self.arrow,
                arrow_point_at_center: self.arrow_point_at_center,
                disabled: self.disabled,
                auto_close: self.auto_close,
                block: self.block,
                triggers: self.triggers,
                mouse_enter_delay: self.mouse_enter_delay,
                mouse_leave_delay: self.mouse_leave_delay,
                popup_footer: self.popup_footer,
                popup_render: self.popup_render,
                parts: self.parts,
                on_close: self.on_close,
                on_open_change: self.on_open_change,
                on_select: self.on_select,
            },
            cx,
        )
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
    loading: bool,
    icon: IconSource,
    placement: Placement,
    arrow: bool,
    open: Option<bool>,
    items: Vec<DropdownItem>,
    triggers: Option<Vec<DropdownTrigger>>,
    mouse_enter_delay: f32,
    mouse_leave_delay: f32,
    parts: PartModifiers<DropdownPart>,
    acts: Acts,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_open_change: Option<OpenChangeHandler>,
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
            loading: false,
            icon: (&crate::icons::DOWN).into(),
            placement: Placement::BottomRight,
            arrow: false,
            open: None,
            items,
            triggers: None,
            mouse_enter_delay: 0.15,
            mouse_leave_delay: 0.10,
            parts: PartModifiers::default(),
            acts: Acts::new(),
            on_toggle: None,
            on_close: None,
            on_open_change: None,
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

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = icon.into();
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

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn trigger(mut self, mode: DropdownTrigger) -> Self {
        self.triggers = Some(vec![mode]);
        self
    }

    pub fn triggers(mut self, modes: impl IntoIterator<Item = DropdownTrigger>) -> Self {
        self.triggers = Some(modes.into_iter().collect());
        self
    }

    pub fn mouse_enter_delay(mut self, secs: f32) -> Self {
        self.mouse_enter_delay = secs.max(0.0);
        self
    }

    pub fn mouse_leave_delay(mut self, secs: f32) -> Self {
        self.mouse_leave_delay = secs.max(0.0);
        self
    }

    /// Attaches semantic part style/attribute overrides via [`PartModifiers<DropdownPart>`].
    pub fn parts(mut self, parts: PartModifiers<DropdownPart>) -> Self {
        self.parts = parts;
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

    pub fn on_open_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, DropdownOpenSource, &mut Tx) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(move |s: StateAccess<'_>, open, source, tx| {
            f(s.downcast::<S>(), open, source, tx);
        }));
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s: StateAccess<'_>, val, tx| {
            f(s.downcast::<S>(), val, tx);
        }));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let sz = self.size.unwrap_or(theme.component_size);
        let r = match sz {
            ComponentSize::Small => theme.border_radius_sm,
            ComponentSize::Middle => theme.border_radius,
            ComponentSize::Large => theme.border_radius_lg,
        };
        let h = theme.size_height(sz);
        let controlled = self.open.is_some();

        let left_btn = Button::new(self.label)
            .key(format!("{}/action", self.key))
            .button_type(self.button_type)
            .size(sz)
            .danger(self.danger)
            .loading(self.loading)
            .disabled(self.disabled)
            .corners([r, 0.0, 0.0, r]);
        let mut left = left_btn.build(cx);
        left = self.acts.apply(left, !self.disabled && !self.loading);

        let mut right_btn = Button::icon_only(self.icon)
            .key(format!("{}/more", self.key))
            .tooltip(cx.locale().common.more.clone())
            .button_type(self.button_type)
            .size(sz)
            .danger(self.danger)
            .disabled(self.disabled)
            .corners([0.0, r, r, 0.0]);
        if matches!(self.button_type, ButtonType::Default | ButtonType::Dashed) {
            right_btn = right_btn.border_sides([1.0, 1.0, 1.0, 0.0]);
        }

        let has_on_toggle = self.on_toggle.is_some();
        if let Some(t) = self.on_toggle {
            right_btn = right_btn.on_press_handler(t);
        }

        let triggers = self.triggers.unwrap_or_else(|| {
            if has_on_toggle {
                vec![DropdownTrigger::Click]
            } else {
                vec![DropdownTrigger::Hover, DropdownTrigger::Click]
            }
        });

        let effective_open = if controlled {
            self.open
        } else {
            Some(dropdown_open_state(cx, &self.key))
        };
        let effective_close = if controlled {
            self.on_close
        } else {
            let store = cx.store().clone();
            let scope = cx.scope().to_owned();
            let k_cl = self.key.clone();
            Some(rune::TxHandler::any(move |_| {
                set_dropdown_open_state(&store, &scope, &k_cl, false);
            }))
        };
        let effective_open_change = self.on_open_change.or_else(|| {
            if controlled {
                None
            } else {
                let store = cx.store().clone();
                let scope = cx.scope().to_owned();
                let k_oc = self.key.clone();
                Some(Rc::new(move |_: StateAccess<'_>, next, _, _| {
                    set_dropdown_open_state(&store, &scope, &k_oc, next);
                }))
            }
        });

        // Wrap only the right icon button in `Dropdown` (matching official `Dropdown.Button` ->
        // `Space.Compact` + `<Dropdown>{rightButton}</Dropdown>`), so hovering/clicking the left
        // action button only triggers its own `on_press` action without opening the dropdown.
        let right_dd = Dropdown {
            key: self.key,
            trigger: right_btn.build(cx),
            items: self.items,
            open: effective_open,
            placement: self.placement,
            arrow: self.arrow,
            arrow_point_at_center: false,
            disabled: self.disabled,
            auto_close: true,
            block: false,
            triggers,
            mouse_enter_delay: self.mouse_enter_delay,
            mouse_leave_delay: self.mouse_leave_delay,
            popup_footer: None,
            popup_render: None,
            parts: self.parts.clone(),
            on_close: effective_close,
            on_open_change: effective_open_change,
            on_select: self.on_select,
        }
        .build(cx);

        let mut wrap = row().gap(0.0).center_y().child(left);
        if self.button_type == ButtonType::Primary && !self.disabled {
            wrap = wrap.child(
                el().w(1.0)
                    .h(h)
                    .fill(theme.components.button_primary_color.alpha(0.25)),
            );
        }
        let out = self.parts.apply_part(DropdownPart::Root, wrap.child(right_dd), theme);
        self.parts.apply_root(out, theme)
    }
}
