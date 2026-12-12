//! Official Ant Design v6 Top Navbar (`64px`, Diamond Logo, Search, `设计 | 组件`, Version, Theme Controls).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cursor, El, col, el, row, text};

use crate::catalog::{ALL_COMPONENTS, SPEC_PAGES};
use crate::state::{GalleryState, TopNavMode};

/// Official multi-color Ant Design brand mark SVG (`KDpgvguMpGfqaHPjicRK.svg`).
pub fn ant_design_logo() -> El {
    el().w(32.0)
        .h(32.0)
        .center()
        .child(rune::icon(&icons::ANT_LOGO, 32.0))
}

pub fn render_navbar(s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let scr = theme.screens();
    let is_mobile = scr.is_mobile();
    let show_search = scr.lg;
    let show_swatches = scr.lg;
    let show_compact = scr.xl;
    let show_version = scr.md;
    let show_brand_text = scr.width >= 440.0;

    // ── Left: Optional Mobile Hamburger + Brand Logo ("Ant Design") aligned with Sidebar width ──
    let mut brand_btn = row()
        .key("nav-brand-home")
        .role("button")
        .label("Ant Design 首页")
        .h_full()
        .gap(10.0)
        .center_y()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .on_press(|st: &mut GalleryState| {
            st.open_doc("overview");
            st.search = rune::TextEdit::default();
            st.overview_search = rune::TextEdit::default();
        })
        .child(ant_design_logo());
    if show_brand_text {
        brand_btn = brand_btn.child(
            text("Ant Design")
                .font(rune::TextStyle::new(if is_mobile { 16.0 } else { 18.0 }, 600.0).lh(32.0))
                .color(theme.color_text),
        );
    }

    let brand_left = if is_mobile {
        row()
            .h_full()
            .pl(12.0)
            .pr(8.0)
            .gap(6.0)
            .center_y()
            .child(
                Button::icon_only(&icons::MENU)
                    .key("nav-mobile-menu-btn")
                    .text_btn()
                    .tooltip("导航菜单")
                    .on_press(|st: &mut GalleryState| st.mobile_nav_open = !st.mobile_nav_open)
                    .build(theme),
            )
            .child(brand_btn)
    } else {
        let (brand_w, brand_pl) = if scr.xl {
            (280.0, 40.0)
        } else if scr.lg {
            (232.0, 24.0)
        } else {
            (208.0, 20.0)
        };
        brand_btn.w(brand_w).pl(brand_pl).pr(12.0)
    };

    // ── Right-aligned Search (`输入关键字搜索...`, visible at lg/xl; accessible in Drawer on narrow screens) ──
    let search_trigger_key = "nav-search-anchor";
    let query = s.search.text.trim().to_owned();
    let search_w = if scr.xl { 220.0 } else { 152.0 };
    let search_box = row()
        .key(search_trigger_key)
        .w(search_w)
        .h(32.0)
        .px(8.0)
        .radius(theme.border_radius_sm)
        .hover_fill(theme.color_fill_tertiary)
        .center_y()
        .gap(6.0)
        .child(
            Input::new("gal-search", &s.search)
                .variant(Variant::Borderless)
                .size(ComponentSize::Middle)
                .padding_x(2.0)
                .placeholder("输入关键字搜索...")
                .prefix_icon(&icons::SEARCH)
                .allow_clear(true)
                .on_edit(|st: &mut GalleryState| &mut st.search)
                .on_change(|st: &mut GalleryState, _| {
                    st.search_popup_open = !st.search.text.trim().is_empty();
                })
                .on_clear(|st: &mut GalleryState, _| {
                    st.search = rune::TextEdit::default();
                    st.search_popup_open = false;
                })
                .on_submit(|st: &mut GalleryState, _| {
                    let q = st.search.text.trim().to_ascii_lowercase();
                    if q.is_empty() {
                        return;
                    }
                    if let Some(comp) = ALL_COMPONENTS.iter().find(|c| c.matches_query(&q)) {
                        st.open_doc(comp.slug);
                    } else if let Some(&(slug, _, _)) = SPEC_PAGES
                        .iter()
                        .find(|&&(sl, zh, desc)| sl.contains(&q) || zh.contains(&q) || desc.to_ascii_lowercase().contains(&q))
                    {
                        st.open_spec(slug);
                    }
                })
                .build(theme),
        );

    // Render quick-jump dropdown results when user types in navbar search outside overview
    if show_search
        && s.search_popup_open
        && !query.is_empty()
        && !(s.top_mode == TopNavMode::Components && s.active_doc == "overview")
    {
        let q_low = query.to_ascii_lowercase();
        let matched_specs: Vec<(&str, &str, &str)> = SPEC_PAGES
            .iter()
            .copied()
            .filter(|&(sl, zh, desc)| sl.contains(&q_low) || zh.contains(&q_low) || desc.to_ascii_lowercase().contains(&q_low))
            .collect();
        let matched_comps: Vec<_> = ALL_COMPONENTS
            .iter()
            .filter(|c| c.matches_query(&q_low))
            .take(8)
            .collect();

        layer.push_popup(rune_headless::scrim_handler(
            "nav-search-scrim",
            rune::TxHandler::new(|st: &mut GalleryState, _| st.search_popup_open = false),
        ));

        let mut list = col().w(300.0).padding(6.0).gap(2.0);
        if matched_specs.is_empty() && matched_comps.is_empty() {
            list = list.child(
                el().padding(12.0).child(
                    text(format!("未找到与 \"{query}\" 匹配的文档或组件"))
                        .font(theme.font_sm())
                        .color(theme.color_text_tertiary),
                ),
            );
        } else {
            for (slug, zh, desc) in matched_specs {
                let target_slug = slug.to_owned();
                list = list.child(
                    row()
                        .key(format!("nav-srch-spec-{slug}"))
                        .role("menuitem")
                        .label(format!("设计 {zh}"))
                        .w_full()
                        .px(10.0)
                        .py(6.0)
                        .radius(theme.border_radius_sm)
                        .hover_fill(theme.color_fill_tertiary)
                        .cursor(Cursor::Pointer)
                        .justify_between()
                        .center_y()
                        .on_press(move |st: &mut GalleryState| {
                            st.open_spec(&target_slug);
                            st.search = rune::TextEdit::default();
                        })
                        .child(text(format!("设计 · {zh}")).font(theme.font_strong()).color(theme.color_text))
                        .child(text(desc).font(theme.font_sm()).color(theme.color_text_tertiary).truncate()),
                );
            }
            for comp in matched_comps {
                let target_slug = comp.slug;
                list = list.child(
                    row()
                        .key(format!("nav-srch-comp-{}", comp.slug))
                        .role("menuitem")
                        .label(comp.display_title())
                        .w_full()
                        .px(10.0)
                        .py(6.0)
                        .radius(theme.border_radius_sm)
                        .hover_fill(theme.primary.bg)
                        .cursor(Cursor::Pointer)
                        .justify_between()
                        .center_y()
                        .on_press(move |st: &mut GalleryState| {
                            st.open_doc(target_slug);
                            st.search = rune::TextEdit::default();
                        })
                        .child(text(comp.display_title()).font(theme.font_base()).color(theme.color_text))
                        .child(Tag::new(comp.category).size_hint(theme)),
                );
            }
        }

        let mut popup = col()
            .key("nav-search-popup")
            .radius(theme.border_radius_lg)
            .fill(theme.color_bg_elevated)
            .border(1.0, theme.color_border_secondary)
            .anchored_fit(search_trigger_key, rune::Side::Bottom, rune::Align::Start, 6.0)
            .child(list);
        popup = theme.apply_shadow(popup, &theme.box_shadow_secondary);
        layer.push_popup(popup);
    }

    // ── Right: Top Nav Links (`设计` | `组件`), Version, Swatches, Compact & Dark
    let tab_px = if is_mobile { 10.0 } else { 14.0 };
    let nav_tab = |key: &'static str, label: &'static str, active: bool, mode: TopNavMode| {
        let fg = if active { theme.primary.base } else { theme.color_text };
        let mut item = row()
            .key(key)
            .role("tab")
            .label(label)
            .a11y_selected(active)
            .h(64.0)
            .px(tab_px)
            .center()
            .hover_group_pointer()
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .on_press(move |st: &mut GalleryState| {
                st.top_mode = mode;
                st.search_popup_open = false;
            })
            .child(
                text(label)
                    .font(if active { theme.font_strong() } else { theme.font_base() })
                    .color(fg)
                    .group_color(theme.primary.hover),
            );
        if active {
            item = item.border_sides([0.0, 0.0, 2.0, 0.0], theme.primary.base);
        }
        item
    };

    let nav_links = row()
        .h(64.0)
        .gap(4.0)
        .center_y()
        .child(nav_tab("nav-link-design", "设计", s.top_mode == TopNavMode::Design, TopNavMode::Design))
        .child(nav_tab("nav-link-components", "组件", s.top_mode == TopNavMode::Components, TopNavMode::Components));

    // Version dropdown (`6.7.0`)
    let version_dd = Dropdown::new(
        "nav-version-dd",
        Button::new(s.version.clone())
            .key("nav-version-btn")
            .size(ComponentSize::Small)
            .icon(&icons::DOWN)
            .icon_end(true)
            .on_press(|st: &mut GalleryState| st.version_open = !st.version_open)
            .build(theme),
        vec![
            DropdownItem::new("6.7.0", "6.7.0 (Latest)"),
            DropdownItem::new("6.0.0", "6.0.0"),
            DropdownItem::new("5.24.0", "5.24.x"),
        ],
    )
    .open(s.version_open)
    .on_close(|st: &mut GalleryState, _| st.version_open = false)
    .on_select(|st: &mut GalleryState, v, _| {
        st.version = v.to_owned();
        st.messages.info(format!("文档版本已切换至 v{v}"));
    })
    .build(theme, layer);

    // Brand PresetColor Swatches
    let presets = [
        (PresetColor::Blue, "Blue"),
        (PresetColor::Purple, "Purple"),
        (PresetColor::Cyan, "Cyan"),
        (PresetColor::Green, "Green"),
        (PresetColor::Pink, "Pink"),
        (PresetColor::Orange, "Orange"),
    ];
    let swatch_row = row().gap(5.0).center_y().children(presets.into_iter().map(|(preset, name)| {
        let active = s.preset == preset;
        el().key(format!("gal-preset-{name}"))
            .role("button")
            .label(format!("Brand color {name}"))
            .w(16.0)
            .h(16.0)
            .radius(8.0)
            .fill(preset.seed())
            .border(
                if active { 2.0 } else { 1.0 },
                if active { theme.color_text } else { theme.color_border_secondary },
            )
            .cursor(Cursor::Pointer)
            .focusable(true)
            .on_press(move |st: &mut GalleryState| st.preset = preset)
    }));

    let compact_ctrl = row()
        .gap(5.0)
        .center_y()
        .child(AntIcon::new(&icons::COMPRESS).size(14.0).color(if s.compact { theme.primary.base } else { theme.color_text_secondary }).build(theme))
        .child(
            Switch::new("gal-compact-sw", s.compact)
                .small(true)
                .label("Compact Mode")
                .on_change(|st: &mut GalleryState| st.compact = !st.compact)
                .build(theme),
        );

    let dark_icon = if s.dark { &icons::MOON } else { &icons::SUN };
    let dark_ctrl = row()
        .gap(5.0)
        .center_y()
        .child(AntIcon::new(dark_icon).size(14.0).color(if s.dark { theme.warning.base } else { theme.color_text_secondary }).build(theme))
        .child(
            Switch::new("gal-dark-sw", s.dark)
                .small(true)
                .label("Dark Mode")
                .on_change(|st: &mut GalleryState| st.dark = !st.dark)
                .build(theme),
        );

    let mut right_controls = row()
        .pr(if is_mobile { 12.0 } else if scr.xl { 24.0 } else { 16.0 })
        .gap(if is_mobile { 8.0 } else if scr.xl { 14.0 } else { 10.0 })
        .center_y();
    if show_search {
        right_controls = right_controls.child(search_box);
    }
    right_controls = right_controls.child(nav_links);
    if show_version {
        right_controls = right_controls.child(version_dd);
    }
    if show_swatches {
        right_controls = right_controls.child(swatch_row);
    }
    if show_compact {
        right_controls = right_controls.child(compact_ctrl);
    }
    right_controls = right_controls.child(dark_ctrl);

    let bar = row()
        .key("gal-theme-bar")
        .w_full()
        .h(64.0)
        .fill(theme.color_bg_container)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
        .center_y()
        .child(brand_left)
        .child(rune::spacer())
        .child(right_controls);
    theme.apply_shadow(bar, &theme.box_shadow_tertiary)
}

/// Compact search + theme controls embedded at the top of the mobile navigation `Drawer` (`< 768px`).
pub fn render_drawer_controls(s: &GalleryState, theme: &AntTheme) -> El {
    let presets = [
        (PresetColor::Blue, "Blue"),
        (PresetColor::Purple, "Purple"),
        (PresetColor::Cyan, "Cyan"),
        (PresetColor::Green, "Green"),
        (PresetColor::Pink, "Pink"),
        (PresetColor::Orange, "Orange"),
    ];
    let swatch_row = row().gap(8.0).center_y().children(presets.into_iter().map(|(preset, name)| {
        let active = s.preset == preset;
        el().key(format!("gal-drawer-preset-{name}"))
            .role("button")
            .label(format!("Brand color {name}"))
            .w(18.0)
            .h(18.0)
            .radius(9.0)
            .fill(preset.seed())
            .border(
                if active { 2.0 } else { 1.0 },
                if active { theme.color_text } else { theme.color_border_secondary },
            )
            .cursor(Cursor::Pointer)
            .focusable(true)
            .on_press(move |st: &mut GalleryState| st.preset = preset)
    }));

    col()
        .w_full()
        .px(16.0)
        .py(12.0)
        .gap(12.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
        .child(
            Input::new("gal-drawer-search", &s.search)
                .size(ComponentSize::Middle)
                .placeholder("搜索组件并回车跳转...")
                .prefix_icon(&icons::SEARCH)
                .allow_clear(true)
                .on_edit(|st: &mut GalleryState| &mut st.search)
                .on_clear(|st: &mut GalleryState, _| st.search = rune::TextEdit::default())
                .on_submit(|st: &mut GalleryState, _| {
                    let q = st.search.text.trim().to_ascii_lowercase();
                    if q.is_empty() {
                        return;
                    }
                    if let Some(comp) = ALL_COMPONENTS.iter().find(|c| c.matches_query(&q)) {
                        st.open_doc(comp.slug);
                    } else if let Some(&(slug, _, _)) = SPEC_PAGES
                        .iter()
                        .find(|&&(sl, zh, desc)| sl.contains(&q) || zh.contains(&q) || desc.to_ascii_lowercase().contains(&q))
                    {
                        st.open_spec(slug);
                    }
                })
                .build(theme),
        )
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(swatch_row)
                .child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(text("紧凑").font(theme.font_sm()).color(theme.color_text_secondary))
                        .child(
                            Switch::new("gal-drawer-compact-sw", s.compact)
                                .small(true)
                                .label("Compact Mode")
                                .on_change(|st: &mut GalleryState| st.compact = !st.compact)
                                .build(theme),
                        ),
                ),
        )
}

trait TagHelper {
    fn size_hint(self, theme: &AntTheme) -> El;
}

impl TagHelper for Tag {
    fn size_hint(self, theme: &AntTheme) -> El {
        self.bordered(false).build(theme)
    }
}
