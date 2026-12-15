//! Ant Design `Menu` (`Inline`, `Vertical`, `Horizontal` modes, `Light`/`Dark` themes,
//! floating hover/click popup submenus, collapsed tooltips, responsive horizontal overflow,
//! multi-level accordion, and uncontrolled fallback) (`Navigation`).

use rune::{Color, Curve, Easing, El, Tx, col, row};
use rune_headless::StrHandler;

use super::menu_horiz::{HorizBuildCfg, build_horizontal};
pub use super::menu_model::{MenuItem, MenuMode, MenuPart, MenuTheme, MenuTooltip, MenuTriggerAction};
use super::menu_model::MenuUiState;
use super::menu_popup::{
    PopupMenuCtx, build_local_submenu_popups, menu_hover_anim, push_collapsed_tooltip,
    push_submenu_popups,
};
use crate::context::UiCtx;
use crate::primitives::PartModifiers;

/// Ant Design `Menu` supporting `Inline`, `Vertical`, and `Horizontal` modes, `Light`/`Dark`
/// palettes (plus per-submenu theme override), floating popup submenus, collapsed tooltips,
/// multi-level accordion, responsive horizontal overflow, and uncontrolled fallback.
pub struct Menu {
    pub(super) key: String,
    pub(super) mode: MenuMode,
    pub(super) menu_theme: MenuTheme,
    pub(super) width: Option<f32>,
    pub(super) items: Vec<MenuItem>,
    pub(super) selected_keys: Vec<String>,
    pub(super) open_keys: Option<Vec<String>>,
    pub(super) default_open_keys: Vec<String>,
    pub(super) inline_collapsed: bool,
    pub(super) inline_indent: f32,
    pub(super) selectable: bool,
    pub(super) multiple: bool,
    pub(super) accordion: bool,
    pub(super) group_divider: bool,
    pub(super) trigger_action: MenuTriggerAction,
    pub(super) open_delay: f32,
    pub(super) close_delay: f32,
    pub(super) tooltip: MenuTooltip,
    pub(super) popup_in_parent: bool,
    pub(super) parts: PartModifiers<MenuPart>,
    pub(super) on_select: Option<StrHandler>,
    pub(super) on_click: Option<StrHandler>,
    pub(super) on_open_change: Option<StrHandler>,
}

impl Menu {
    pub fn new(key: impl Into<String>, items: Vec<MenuItem>) -> Self {
        Self {
            key: key.into(),
            mode: MenuMode::Inline,
            menu_theme: MenuTheme::Light,
            width: None,
            items,
            selected_keys: Vec::new(),
            open_keys: None,
            default_open_keys: Vec::new(),
            inline_collapsed: false,
            inline_indent: 24.0,
            selectable: true,
            multiple: false,
            accordion: false,
            group_divider: false,
            trigger_action: MenuTriggerAction::Hover,
            open_delay: 0.1,
            close_delay: 0.1,
            tooltip: MenuTooltip::Auto,
            popup_in_parent: false,
            parts: PartModifiers::default(),
            on_select: None,
            on_click: None,
            on_open_change: None,
        }
    }

    pub fn mode(mut self, mode: MenuMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn menu_theme(mut self, t: MenuTheme) -> Self {
        self.menu_theme = t;
        self
    }

    /// Explicit width for `Inline`/`Vertical` menus (collapses smoothly to `80px` when `inline_collapsed`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(40.0));
        self
    }

    pub fn selected(mut self, key: impl Into<String>) -> Self {
        self.selected_keys = vec![key.into()];
        self
    }

    pub fn selected_opt(mut self, key: Option<&str>) -> Self {
        self.selected_keys = key.map(|k| vec![k.to_owned()]).unwrap_or_default();
        self
    }

    pub fn selected_keys(mut self, keys: &[String]) -> Self {
        self.selected_keys = keys.to_vec();
        self
    }

    pub fn open_keys(mut self, keys: &[String]) -> Self {
        self.open_keys = Some(keys.to_vec());
        self
    }

    pub fn default_open_keys(mut self, keys: &[String]) -> Self {
        self.default_open_keys = keys.to_vec();
        self
    }

    pub fn inline_collapsed(mut self, collapsed: bool) -> Self {
        self.inline_collapsed = collapsed;
        self
    }

    pub fn inline_indent(mut self, px: f32) -> Self {
        self.inline_indent = px.max(8.0);
        self
    }

    /// Whether menu items can be selected (default `true`).
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Enables multi-item selection (`multiple` in Ant Design).
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Accordion mode: opening a submenu closes sibling submenus at the same or deeper level.
    pub fn accordion(mut self, accordion: bool) -> Self {
        self.accordion = accordion;
        self
    }

    /// Optional divider rule below group headers (used by docs navigation sidebar).
    pub fn group_divider(mut self, divider: bool) -> Self {
        self.group_divider = divider;
        self
    }

    /// Trigger action for floating submenus (`Hover` default or `Click`).
    pub fn trigger_sub_menu_action(mut self, action: MenuTriggerAction) -> Self {
        self.trigger_action = action;
        self
    }

    pub fn sub_menu_open_delay(mut self, seconds: f32) -> Self {
        self.open_delay = seconds.max(0.0);
        self
    }

    pub fn sub_menu_close_delay(mut self, seconds: f32) -> Self {
        self.close_delay = seconds.max(0.0);
        self
    }

    /// Configures hover tooltips when `inline_collapsed(true)` (`Auto`, `Disabled`, or custom `Placement`).
    pub fn tooltip(mut self, tooltip: MenuTooltip) -> Self {
        self.tooltip = tooltip;
        self
    }

    /// Renders open vertical/collapsed submenu popups inline beside the menu instead of `UiCtx::push_popup`
    /// (mirrors `getPopupContainer={(node) => node.parentNode}`).
    /// Keeps inline/vertical popup submenus mounted locally alongside the menu container instead of pushing to root overlay.
    pub fn popup_in_parent(mut self, in_parent: bool) -> Self {
        self.popup_in_parent = in_parent;
        self
    }

    /// Attaches semantic part style/attribute overrides via [`PartModifiers<MenuPart>`].
    pub fn parts(mut self, parts: PartModifiers<MenuPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    /// Click callback invoked on item press without forcing controlled selection.
    pub fn on_click<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_click = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    /// Builds `Menu` from `cx`, emitting floating submenus and collapsed tooltips via `cx.push_popup`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let dark_sider = self.menu_theme == MenuTheme::Dark;
        let bg = if dark_sider {
            theme.components.menu_dark_bg
        } else {
            theme.color_bg_container
        };

        let sel_controlled = self.on_select.is_some();
        let open_controlled = self.on_open_change.is_some();
        let ui_snap = cx
            .store()
            .get::<MenuUiState>(cx.scope(), &self.key)
            .unwrap_or_default();

        let active_selected_keys: Vec<String> = if !self.selectable {
            Vec::new()
        } else if sel_controlled {
            self.selected_keys.clone()
        } else if self.multiple {
            ui_snap
                .selected_keys
                .clone()
                .unwrap_or_else(|| self.selected_keys.clone())
        } else if let Some(sel) = ui_snap.selected.as_ref() {
            vec![sel.clone()]
        } else {
            self.selected_keys.clone()
        };

        let init_open = self
            .open_keys
            .clone()
            .unwrap_or_else(|| self.default_open_keys.clone());
        let active_open_keys = if open_controlled {
            init_open.clone()
        } else {
            ui_snap.open_keys.clone().unwrap_or_else(|| init_open.clone())
        };

        let use_popup_mode = matches!(self.mode, MenuMode::Horizontal | MenuMode::Vertical)
            || (self.mode == MenuMode::Inline && self.inline_collapsed);

        let active_popup_path: Vec<String> = if use_popup_mode {
            if open_controlled {
                collect_controlled_popup_path(&self.items, &active_open_keys)
            } else {
                ui_snap.popup_path.clone()
            }
        } else {
            Vec::new()
        };

        if self.mode == MenuMode::Horizontal {
            let ctx = self.popup_ctx(sel_controlled, open_controlled, &active_selected_keys);
            let cfg = HorizBuildCfg {
                key: &self.key,
                items: &self.items,
                dark_sider,
                bg,
                selectable: self.selectable,
                multiple: self.multiple,
                sel_controlled,
                open_controlled,
                trigger_action: self.trigger_action,
                open_delay: self.open_delay,
                close_delay: self.close_delay,
                selected_keys: &active_selected_keys,
                popup_path: &active_popup_path,
                horiz_width: ui_snap.horiz_width,
                horiz_bar_x: ui_snap.horiz_bar_x,
                item_widths: &ui_snap.horiz_item_widths,
                item_xs: &ui_snap.horiz_item_x,
                on_select: &self.on_select,
                on_click: &self.on_click,
                on_open_change: &self.on_open_change,
                parts: &self.parts,
                ctx,
            };
            let h_root = self.parts.apply_part(MenuPart::Root, build_horizontal(&cfg, cx), theme);
            self.parts.apply_root(h_root, theme)
        } else {
            self.build_vertical_inline(
                cx,
                dark_sider,
                bg,
                sel_controlled,
                open_controlled,
                &active_selected_keys,
                &active_open_keys,
                &active_popup_path,
                ui_snap.hovered_tooltip.as_deref(),
            )
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build_vertical_inline(
        &self,
        cx: &UiCtx,
        dark_sider: bool,
        bg: Color,
        sel_controlled: bool,
        open_controlled: bool,
        selected_keys: &[String],
        open_keys: &[String],
        popup_path: &[String],
        hovered_tooltip: Option<&str>,
    ) -> El {
        let theme = cx.theme();
        let collapsed = self.mode == MenuMode::Inline && self.inline_collapsed;
        let collapsed_w = (theme.control_height_lg * 2.0).round();
        let use_popup = self.mode == MenuMode::Vertical || collapsed;
        let width_anim = if theme.motion {
            Curve::tween(0.3, Easing::cubic(0.2, 0.0, 0.0, 1.0)).into()
        } else {
            rune::Anim::INSTANT
        };

        let ease = menu_hover_anim(theme);
        let mut list = col()
            .key(self.key.clone())
            .role("menu")
            .py(theme.padding_xxs)
            .gap(theme.margin_xxs)
            .fill(bg)
            .hover_motion_within(ease, ease)
            .frame_motion(width_anim);
        if self.mode == MenuMode::Inline {
            list = list.clip_x().clip_y();
            if theme.motion {
                list = list.animated_changes();
            }
        }

        list = if collapsed {
            list.w(collapsed_w)
        } else if let Some(w) = self.width {
            list.w(w)
        } else {
            list.w_full()
        };

        if !dark_sider {
            list = list.border_sides([0.0, 1.0, 0.0, 0.0], theme.color_split);
        }

        for item in &self.items {
            let mut item_el = self.render_item(
                cx,
                item,
                0,
                false,
                selected_keys,
                open_keys,
                popup_path,
                sel_controlled,
                open_controlled,
                use_popup,
            );
            if self.mode == MenuMode::Inline && theme.motion {
                item_el = item_el.instant_changes();
            }
            list = list.child(item_el);
        }

        if use_popup && !self.popup_in_parent {
            let ctx = self.popup_ctx(sel_controlled, open_controlled, selected_keys);
            push_submenu_popups(&ctx, &self.items, None, popup_path, cx);
        }
        if collapsed {
            push_collapsed_tooltip(&self.key, &self.items, hovered_tooltip, self.tooltip, cx);
        }
        let out = if use_popup && self.popup_in_parent && !popup_path.is_empty() {
            let ctx = self.popup_ctx(sel_controlled, open_controlled, selected_keys);
            let local_popups = build_local_submenu_popups(&ctx, &self.items, popup_path, cx);
            if !local_popups.is_empty() {
                row().items_start().gap(4.0).child(list).children(local_popups)
            } else {
                list
            }
        } else {
            list
        };
        let out = self.parts.apply_part(MenuPart::Root, out, theme);
        self.parts.apply_root(out, theme)
    }

    fn popup_ctx(
        &self,
        sel_controlled: bool,
        open_controlled: bool,
        selected_keys: &[String],
    ) -> PopupMenuCtx {
        PopupMenuCtx {
            menu_key: self.key.clone(),
            mode: self.mode,
            parent_theme: self.menu_theme,
            selectable: self.selectable,
            multiple: self.multiple,
            sel_controlled,
            open_controlled,
            trigger_action: self.trigger_action,
            open_delay: self.open_delay,
            close_delay: self.close_delay,
            selected_keys: selected_keys.to_vec(),
            parts: self.parts.clone(),
            on_select: self.on_select.clone(),
            on_click: self.on_click.clone(),
            on_open_change: self.on_open_change.clone(),
        }
    }
}

fn collect_controlled_popup_path(items: &[MenuItem], open_keys: &[String]) -> Vec<String> {
    fn walk(list: &[MenuItem], open_keys: &[String], out: &mut Vec<String>) -> bool {
        for item in list {
            if item.is_divider {
                continue;
            }
            if item.is_group {
                if walk(&item.children, open_keys, out) {
                    return true;
                }
                continue;
            }
            if !item.children.is_empty() && open_keys.iter().any(|k| k == &item.key) {
                out.push(item.key.clone());
                walk(&item.children, open_keys, out);
                return true;
            }
        }
        false
    }
    let mut path = Vec::new();
    walk(items, open_keys, &mut path);
    path
}
