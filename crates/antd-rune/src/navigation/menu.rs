//! Ant Design `Menu` (`Vertical`, `Horizontal`, `Inline`, `Light`/`Dark` themes) (`Navigation`).

use rune::{Color, Cursor, El, Tx, col, el, row, text};
use rune_headless::StrHandler;

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::PresetColor;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuMode {
    #[default]
    Inline,
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuTheme {
    #[default]
    Light,
    Dark,
}

/// One node in an Ant Design `Menu` (leaf item, expandable submenu, group header, or divider).
#[derive(Clone)]
pub struct MenuItem {
    pub key: String,
    pub label: String,
    pub sub_label: Option<String>,
    pub icon: Option<&'static rune::Icon>,
    pub disabled: bool,
    pub danger: bool,
    pub badge: Option<String>,
    pub tag: Option<String>,
    pub tag_color: Option<PresetColor>,
    pub children: Vec<MenuItem>,
    pub is_group: bool,
    pub is_divider: bool,
}

impl MenuItem {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            sub_label: None,
            icon: None,
            disabled: false,
            danger: false,
            badge: None,
            tag: None,
            tag_color: None,
            children: Vec::new(),
            is_group: false,
            is_divider: false,
        }
    }

    pub fn submenu(key: impl Into<String>, label: impl Into<String>, children: Vec<MenuItem>) -> Self {
        Self {
            children,
            ..Self::new(key, label)
        }
    }

    pub fn group(key: impl Into<String>, label: impl Into<String>, children: Vec<MenuItem>) -> Self {
        Self {
            children,
            is_group: true,
            ..Self::new(key, label)
        }
    }

    pub fn divider(key: impl Into<String>) -> Self {
        Self {
            is_divider: true,
            ..Self::new(key, "")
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

    pub fn sub_label(mut self, sub_label: impl Into<String>) -> Self {
        self.sub_label = Some(sub_label.into());
        self
    }

    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    pub fn tag_color(mut self, color: PresetColor) -> Self {
        self.tag_color = Some(color);
        self
    }

    fn contains_selected(&self, selected: &str) -> bool {
        self.children
            .iter()
            .any(|c| (!c.is_group && !c.is_divider && c.key == selected) || c.contains_selected(selected))
    }
}

/// Ant Design `Menu` supporting `Inline`, `Vertical`, and `Horizontal` modes plus `Light` / `Dark` palettes.
pub struct Menu {
    key: String,
    mode: MenuMode,
    menu_theme: MenuTheme,
    items: Vec<MenuItem>,
    selected_key: Option<String>,
    open_keys: Vec<String>,
    inline_collapsed: bool,
    inline_indent: f32,
    on_select: Option<StrHandler>,
    on_open_change: Option<StrHandler>,
}

impl Menu {
    pub fn new(key: impl Into<String>, items: Vec<MenuItem>) -> Self {
        Self {
            key: key.into(),
            mode: MenuMode::Inline,
            menu_theme: MenuTheme::Light,
            items,
            selected_key: None,
            open_keys: Vec::new(),
            inline_collapsed: false,
            inline_indent: 16.0,
            on_select: None,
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

    pub fn selected(mut self, key: impl Into<String>) -> Self {
        self.selected_key = Some(key.into());
        self
    }

    pub fn selected_opt(mut self, key: Option<&str>) -> Self {
        self.selected_key = key.map(str::to_owned);
        self
    }

    pub fn open_keys(mut self, keys: &[String]) -> Self {
        self.open_keys = keys.to_vec();
        self
    }

    pub fn inline_collapsed(mut self, collapsed: bool) -> Self {
        self.inline_collapsed = collapsed;
        self
    }

    /// Sets the horizontal start padding for top-level inline items and group titles (default `16px`;
    /// Ant Design docs sidebar uses `32px`).
    pub fn inline_indent(mut self, px: f32) -> Self {
        self.inline_indent = px.max(8.0);
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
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

    pub fn build(self, theme: &AntTheme) -> El {
        let dark_sider = self.menu_theme == MenuTheme::Dark;
        let bg = if dark_sider {
            theme.components.menu_dark_bg
        } else {
            theme.color_bg_container
        };

        if self.mode == MenuMode::Horizontal {
            // Official Ant Design v6: horizontalLineHeight = controlHeightLG * 1.15 (46px normal / 41px compact)
            let h_bar = (theme.control_height_lg * 1.15).round();
            let icon_gap = (theme.control_height_sm - theme.font_size).clamp(6.0, 10.0);
            let mut r = row()
                .key(self.key.clone())
                .role("menubar")
                .w_full()
                .h(h_bar)
                .px(theme.padding)
                .gap(4.0)
                .center_y()
                .fill(bg);
            if !dark_sider {
                r = r.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);
            }

            for item in &self.items {
                if item.is_divider {
                    continue;
                }
                let is_sel = self.selected_key.as_deref() == Some(item.key.as_str());
                let (fg, hover_fg) = if item.disabled {
                    (
                        if dark_sider {
                            Color::WHITE.alpha(0.25)
                        } else {
                            theme.color_text_disabled
                        },
                        None,
                    )
                } else if item.danger {
                    if is_sel && dark_sider {
                        (theme.color_text_light_solid, None)
                    } else {
                        (theme.error.base, Some(theme.error.hover))
                    }
                } else if is_sel {
                    if dark_sider {
                        (theme.color_text_light_solid, None)
                    } else {
                        (theme.primary.base, None)
                    }
                } else if dark_sider {
                    (Color::WHITE.alpha(0.65), Some(theme.color_text_light_solid))
                } else {
                    (theme.color_text, Some(theme.primary.base))
                };

                let a11y_label = if item.label.trim().is_empty() {
                    item.key.clone()
                } else {
                    item.label.clone()
                };
                let mut tab = row()
                    .key(format!("{}/h-{}", self.key, item.key))
                    .role("menuitem")
                    .label(a11y_label)
                    .h_full()
                    .px(theme.padding)
                    .gap(icon_gap)
                    .center_y()
                    .focusable(!item.disabled)
                    .keyboard_focus_only();

                if dark_sider {
                    if is_sel {
                        tab = tab.fill(if item.danger {
                            theme.error.base
                        } else {
                            theme.primary.base
                        });
                    }
                } else {
                    let bar_c = if is_sel {
                        if item.danger {
                            theme.error.base
                        } else {
                            theme.primary.base
                        }
                    } else {
                        Color::TRANSPARENT
                    };
                    tab = tab.border_sides([0.0, 0.0, 2.0, 0.0], bar_c);
                    if !item.disabled && !is_sel {
                        tab = tab.hover_border(if item.danger {
                            theme.error.base
                        } else {
                            theme.primary.base
                        });
                    }
                }

                if !item.disabled {
                    tab = tab
                        .hover_group_pointer()
                        .cursor(Cursor::Pointer)
                        .focus_ring(2.0, 1.0, theme.primary.border);
                    if let Some(sel_h) = self.on_select.clone() {
                        let k = item.key.clone();
                        tab = tab.on_press(rune::TxHandler::from_erased(move |s, tx| sel_h(s, &k, tx)));
                    }
                } else {
                    tab = tab.disabled(true).cursor(Cursor::NotAllowed);
                }

                if let Some(ic) = item.icon {
                    let mut ic_b = AntIcon::new(ic).size(theme.font_size).color(fg);
                    if let Some(hc) = hover_fg {
                        ic_b = ic_b.group_color(hc);
                    }
                    tab = tab.child(ic_b.build(theme));
                }
                let mut lbl = text(item.label.clone()).font(theme.font_base()).color(fg);
                if let Some(hc) = hover_fg {
                    lbl = lbl.group_color(hc);
                }
                tab = tab.child(lbl);
                r = r.child(tab);
            }
            return r;
        }

        let mut list = col()
            .key(self.key.clone())
            .role("menu")
            .w_full()
            .px(8.0)
            .py(theme.padding_xxs)
            .gap(theme.margin_xxs)
            .fill(bg);

        for item in &self.items {
            list = list.child(self.render_item(item, 0, theme));
        }
        list
    }

    fn render_item(&self, item: &MenuItem, depth: usize, theme: &AntTheme) -> El {
        let dark_sider = self.menu_theme == MenuTheme::Dark;

        if item.is_divider {
            return el()
                .key(format!("{}/div-{}", self.key, item.key))
                .w_full()
                .h(1.0)
                .my(theme.margin_xxs)
                .fill(if dark_sider {
                    Color::WHITE.alpha(0.12)
                } else {
                    theme.color_split
                });
        }

        if item.is_group {
            let mut g = col()
                .key(format!("{}/grp-{}", self.key, item.key))
                .w_full()
                .gap(theme.margin_xxs);
            if !self.inline_collapsed {
                let split_c = if dark_sider {
                    Color::WHITE.alpha(0.12)
                } else {
                    theme.color_split
                };
                let grp_pl = self.inline_indent;
                let hdr = col()
                    .w_full()
                    .pt(if theme.compact { 12.0 } else { 16.0 })
                    .pb(6.0)
                    .gap(10.0)
                    .child(
                        text(item.label.clone())
                            .pl(grp_pl)
                            .pr(12.0)
                            .font(rune::TextStyle::new(13.0, 400.0).lh(20.0))
                            .color(if dark_sider {
                                Color::WHITE.alpha(0.45)
                            } else {
                                theme.color_text_tertiary
                            }),
                    )
                    .child(
                        el().w_full()
                            .pl(grp_pl)
                            .pr(16.0)
                            .child(el().w_full().h(1.0).fill(split_c)),
                    );
                g = g.child(hdr);
            }
            for child in &item.children {
                g = g.child(self.render_item(child, depth, theme));
            }
            return g;
        }

        let is_selected = self.selected_key.as_deref() == Some(item.key.as_str());
        let has_children = !item.children.is_empty();
        let has_selected_child = has_children
            && self
                .selected_key
                .as_deref()
                .is_some_and(|sel| item.contains_selected(sel));
        let is_open = self.open_keys.iter().any(|k| k == &item.key);
        let item_h = theme.components.menu_item_height;
        let indent = if self.inline_collapsed {
            0.0
        } else {
            self.inline_indent + (depth as f32) * 24.0
        };

        let (item_bg, hover_bg, press_bg, fg, hover_fg) = if item.disabled {
            (
                Color::TRANSPARENT,
                Color::TRANSPARENT,
                Color::TRANSPARENT,
                if dark_sider {
                    Color::WHITE.alpha(0.25)
                } else {
                    theme.color_text_disabled
                },
                None,
            )
        } else if is_selected && !has_children {
            if item.danger {
                if dark_sider {
                    (
                        theme.error.base,
                        theme.error.base,
                        theme.error.active,
                        theme.color_text_light_solid,
                        None,
                    )
                } else {
                    (theme.error.bg, theme.error.bg, theme.error.bg, theme.error.base, None)
                }
            } else if dark_sider {
                (
                    theme.primary.base,
                    theme.primary.base,
                    theme.primary.active,
                    theme.color_text_light_solid,
                    None,
                )
            } else {
                (theme.primary.bg, theme.primary.bg, theme.primary.bg, theme.primary.base, None)
            }
        } else if has_selected_child {
            if dark_sider {
                (
                    Color::TRANSPARENT,
                    Color::WHITE.alpha(0.06),
                    Color::WHITE.alpha(0.10),
                    theme.color_text_light_solid,
                    None,
                )
            } else {
                (
                    Color::TRANSPARENT,
                    theme.color_bg_text_hover,
                    theme.primary.bg,
                    theme.primary.base,
                    None,
                )
            }
        } else if item.danger {
            if dark_sider {
                (
                    Color::TRANSPARENT,
                    Color::WHITE.alpha(0.06),
                    theme.error.base,
                    theme.error.base,
                    Some(theme.error.hover),
                )
            } else {
                (
                    Color::TRANSPARENT,
                    theme.color_bg_text_hover,
                    theme.error.bg,
                    theme.error.base,
                    None,
                )
            }
        } else if dark_sider {
            (
                Color::TRANSPARENT,
                Color::WHITE.alpha(0.06),
                Color::WHITE.alpha(0.10),
                Color::WHITE.alpha(0.65),
                Some(theme.color_text_light_solid),
            )
        } else {
            (
                Color::TRANSPARENT,
                theme.color_bg_text_hover,
                theme.primary.bg,
                theme.color_text,
                None,
            )
        };

        let a11y_label = if item.label.trim().is_empty() {
            item.key.clone()
        } else {
            item.label.clone()
        };
        let pill_radius = if theme.wireframe { 0.0 } else { theme.border_radius_lg };
        let icon_gap = (theme.control_height_sm - theme.font_size).clamp(6.0, 10.0);
        let icon_sz = if self.inline_collapsed {
            theme.font_size_lg
        } else {
            theme.font_size
        };

        let mut r = row()
            .key(format!("{}/item-{}", self.key, item.key))
            .role("menuitem")
            .label(a11y_label)
            .w_full()
            .h(item_h)
            .radius(pill_radius)
            .fill(item_bg)
            .center_y()
            .gap(icon_gap)
            .focusable(!item.disabled)
            .keyboard_focus_only();

        if self.inline_collapsed {
            r = r.justify_center().help(item.label.clone());
        } else {
            r = r.pl(indent).pr(12.0);
        }

        if let Some(ic) = item.icon {
            let mut ic_b = AntIcon::new(ic).size(icon_sz).color(fg);
            if let Some(hc) = hover_fg {
                ic_b = ic_b.group_color(hc);
            }
            r = r.child(ic_b.build(theme));
        }

        if !self.inline_collapsed {
            if let Some(sub) = &item.sub_label {
                let sub_fg = if item.disabled {
                    fg
                } else if is_selected && !has_children && !dark_sider {
                    theme.primary.base.alpha(0.75)
                } else if dark_sider {
                    Color::WHITE.alpha(0.45)
                } else {
                    theme.color_text_tertiary
                };
                let mut main_lbl = text(item.label.clone())
                    .truncate()
                    .font(theme.font_base())
                    .color(fg);
                if let Some(hc) = hover_fg {
                    main_lbl = main_lbl.group_color(hc);
                }
                r = r.child(
                    row()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(6.0)
                        .center_y()
                        .child(main_lbl)
                        .child(text(sub.clone()).truncate().font(theme.font_sm()).color(sub_fg)),
                );
            } else {
                let mut main_lbl = text(item.label.clone())
                    .grow(1.0)
                    .truncate()
                    .font(theme.font_base())
                    .color(fg);
                if let Some(hc) = hover_fg {
                    main_lbl = main_lbl.group_color(hc);
                }
                r = r.child(main_lbl);
            }

            if let Some(tag_text) = &item.tag {
                let ramp = item
                    .tag_color
                    .map(|c| theme.preset(c))
                    .unwrap_or(theme.success);
                r = r.child(
                    el()
                        .px(6.0)
                        .py(1.0)
                        .radius(theme.border_radius_sm)
                        .fill(ramp.bg)
                        .border(1.0, ramp.border)
                        .child(
                            text(tag_text.clone())
                                .font(rune::TextStyle::new(11.0, 500.0).lh(16.0))
                                .color(ramp.base),
                        ),
                );
            } else if let Some(badge) = &item.badge {
                let is_version = badge.starts_with('v') || badge.contains('.');
                if is_version {
                    r = r.child(
                        el()
                            .px(6.0)
                            .py(1.0)
                            .radius(theme.border_radius_sm)
                            .fill(theme.success.bg)
                            .border(1.0, theme.success.border)
                            .child(
                                text(badge.clone())
                                    .font(rune::TextStyle::new(11.0, 500.0).lh(16.0))
                                    .color(theme.success.base),
                            ),
                    );
                } else {
                    r = r.child(
                        el()
                            .px(6.0)
                            .py(1.0)
                            .radius(8.0)
                            .fill(theme.primary.bg)
                            .child(text(badge.clone()).font(theme.font_sm()).color(theme.primary.base)),
                    );
                }
            }

            if has_children {
                let arrow = if is_open { &crate::icons::UP } else { &crate::icons::DOWN };
                let mut arr_b = AntIcon::new(arrow).size(11.0).color(fg);
                if let Some(hc) = hover_fg {
                    arr_b = arr_b.group_color(hc);
                }
                r = r.child(arr_b.build(theme));
            }
        }

        if !item.disabled {
            r = r
                .hover_group_pointer()
                .hover_fill(hover_bg)
                .press_fill(press_bg)
                .cursor(Cursor::Pointer)
                .focus_ring(2.0, 1.0, theme.primary.border);
            let k = item.key.clone();
            if has_children {
                if let Some(open_h) = self.on_open_change.clone() {
                    r = r.on_press(rune::TxHandler::from_erased(move |s, tx| open_h(s, &k, tx)));
                }
            } else if let Some(sel_h) = self.on_select.clone() {
                r = r.on_press(rune::TxHandler::from_erased(move |s, tx| sel_h(s, &k, tx)));
            }
        } else {
            r = r.disabled(true).cursor(Cursor::NotAllowed);
        }

        if has_children && is_open && !self.inline_collapsed {
            let sub_bg = if dark_sider {
                theme.components.menu_dark_item_bg
            } else {
                theme.color_fill_alter
            };
            let mut sub_list = col()
                .w_full()
                .py(2.0)
                .gap(theme.margin_xxs)
                .fill(sub_bg)
                .radius(pill_radius);
            for child in &item.children {
                sub_list = sub_list.child(self.render_item(child, depth + 1, theme));
            }
            col()
                .key(format!("{}/sub-{}", self.key, item.key))
                .w_full()
                .gap(theme.margin_xxs)
                .child(r)
                .child(sub_list)
        } else {
            r
        }
    }
}
