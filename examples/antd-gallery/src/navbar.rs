//! Official Ant Design v6 Top Navbar (`64px`, Diamond Logo, Search, `设计 | 组件`, Version, Theme Controls).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cursor, El, col, el, row, text};

use crate::catalog::{ALL_COMPONENTS, SPEC_PAGES};
use crate::desktop_docs::DESKTOP_SUITES;
use crate::state::{GalleryShellLocale, GalleryState, TopNavMode};

/// Official multi-color Ant Design brand mark SVG (`KDpgvguMpGfqaHPjicRK.svg`).
pub fn ant_design_logo() -> El {
    ant_design_logo_sized(32.0)
}

fn ant_design_logo_sized(size: f32) -> El {
    el().w(size)
        .h(size)
        .center()
        .child(rune::icon(&icons::ANT_LOGO, size))
}

pub fn render_navbar(s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let shell_loc = cx.locale_ext::<GalleryShellLocale>();
    let scr = theme.screens();
    let is_mobile = scr.is_mobile();
    let compact_xl = scr.xl && scr.width < 1380.0;
    let show_search = scr.lg;
    let show_swatches = scr.lg;
    let show_compact = scr.xl;
    let show_version = scr.md;
    let show_brand_text = scr.width >= 520.0;

    // ── Left: Optional Mobile Hamburger + Brand Logo ("Ant Design Rune") aligned with Sidebar width ──
    let compact_mobile = scr.width < 520.0;
    let logo_size = if compact_mobile { 28.0 } else { 32.0 };
    let brand_font_size = if scr.xl {
        18.0
    } else if compact_mobile {
        14.0
    } else if is_mobile {
        15.5
    } else {
        16.0
    };
    let mut brand_btn = row()
        .key("nav-brand-home")
        .role("button")
        .label(shell_loc.brand_home_label)
        .h_full()
        .gap(if compact_mobile { 6.0 } else if scr.xl { 10.0 } else { 8.0 })
        .center_y()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .on_press(|st: &mut GalleryState| {
            st.open_doc("overview");
            st.search = rune::TextEdit::default();
            st.overview_search = rune::TextEdit::default();
        })
        .child(ant_design_logo_sized(logo_size));
    if show_brand_text {
        brand_btn = brand_btn.child(
            text(crate::APP_BRAND)
                .font(rune::TextStyle::new(brand_font_size, 600.0).lh(32.0))
                .color(theme.color_text),
        );
    }

    let brand_left = if is_mobile {
        row()
            .h_full()
            .pl(if compact_mobile { 10.0 } else { 12.0 })
            .pr(6.0)
            .gap(if compact_mobile { 4.0 } else { 6.0 })
            .center_y()
            .child(
                Button::icon_only(&icons::MENU)
                    .key("nav-mobile-menu-btn")
                    .text_btn()
                    .tooltip("导航菜单")
                    .on_press(|st: &mut GalleryState| st.mobile_nav_open = !st.mobile_nav_open)
                    .build(cx),
            )
            .child(brand_btn)
    } else {
        let (brand_w, brand_pl, brand_pr) = if compact_xl {
            (236.0, 24.0, 8.0)
        } else if scr.xl {
            (280.0, 40.0, 12.0)
        } else if scr.lg {
            (232.0, 20.0, 8.0)
        } else {
            (208.0, 16.0, 8.0)
        };
        brand_btn.w(brand_w).pl(brand_pl).pr(brand_pr)
    };

    // ── Right-aligned Search (`输入关键字搜索...`, visible at lg/xl; accessible in Drawer on narrow screens) ──
    let search_trigger_key = "nav-search-anchor";
    let query = s.search.text.trim().to_owned();
    let search_w = if compact_xl { 160.0 } else if scr.xl { 220.0 } else { 152.0 };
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
                .placeholder(shell_loc.search_placeholder)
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
                    } else if let Some(desk) = DESKTOP_SUITES.iter().find(|c| c.matches_query(&q)) {
                        st.open_desktop(desk.slug);
                    } else if let Some(&(slug, _, _)) = SPEC_PAGES
                        .iter()
                        .find(|&&(sl, zh, desc)| sl.contains(&q) || zh.contains(&q) || desc.to_ascii_lowercase().contains(&q))
                    {
                        st.open_spec(slug);
                    }
                })
                .build(cx),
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
        let matched_desktop: Vec<_> = DESKTOP_SUITES
            .iter()
            .filter(|c| c.matches_query(&q_low))
            .take(6)
            .collect();

        cx.push_popup(rune_headless::scrim_handler(
            "nav-search-scrim",
            rune::TxHandler::new(|st: &mut GalleryState, _| st.search_popup_open = false),
        ));

        let mut list = col().w(300.0).padding(6.0).gap(2.0);
        if matched_specs.is_empty() && matched_comps.is_empty() && matched_desktop.is_empty() {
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
                        .child(Tag::new(comp.category).size_hint(cx)),
                );
            }
            for desk in matched_desktop {
                let target_slug = desk.slug;
                list = list.child(
                    row()
                        .key(format!("nav-srch-desk-{}", desk.slug))
                        .role("menuitem")
                        .label(desk.display_title())
                        .w_full()
                        .px(10.0)
                        .py(6.0)
                        .radius(theme.border_radius_sm)
                        .hover_fill(theme.primary.bg)
                        .cursor(Cursor::Pointer)
                        .justify_between()
                        .center_y()
                        .on_press(move |st: &mut GalleryState| {
                            st.open_desktop(target_slug);
                            st.search = rune::TextEdit::default();
                        })
                        .child(text(desk.display_title()).font(theme.font_base()).color(theme.color_text))
                        .child(Tag::new("desktop").size_hint(cx)),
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
        cx.push_popup(popup);
    }

    // ── Right: Top Nav Links (`设计` | `组件` | `桌面`), Version, Swatches, Compact & Dark
    let tab_px = if compact_mobile {
        7.0
    } else if is_mobile || compact_xl {
        9.0
    } else {
        14.0
    };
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
            let mut ink = el()
                .key(format!("{key}-ink"))
                .matched("gal-nav-top-ink")
                .matched_motion(slide_anim(theme))
                .pin(Some(0.0), None, Some(0.0), Some(0.0))
                .h(2.0)
                .fill(theme.primary.base)
                .inert();
            if theme.motion {
                ink = ink.animated_changes();
            }
            item = item.child(ink);
        }
        item
    };

    let mut nav_links = row()
        .key("gal-nav-links")
        .h(64.0)
        .gap(if is_mobile { 2.0 } else { 4.0 })
        .center_y()
        .child(nav_tab("nav-link-design", shell_loc.nav_design, s.top_mode == TopNavMode::Design, TopNavMode::Design))
        .child(nav_tab("nav-link-components", shell_loc.nav_components, s.top_mode == TopNavMode::Components, TopNavMode::Components));
    if !compact_mobile {
        nav_links = nav_links.child(nav_tab(
            "nav-link-desktop",
            shell_loc.nav_desktop,
            s.top_mode == TopNavMode::Desktop,
            TopNavMode::Desktop,
        ));
    }

    // Version dropdown (local crate version)
    let version_dd = Dropdown::new(
        "nav-version-dd",
        Button::new(format!("v{}", s.version))
            .key("nav-version-btn")
            .size(ComponentSize::Small)
            .icon(&icons::DOWN)
            .icon_end(true)
            .on_press(|st: &mut GalleryState| st.version_open = !st.version_open)
            .build(cx),
        vec![
            DropdownItem::new(
                crate::APP_VERSION,
                format!("v{} {}", crate::APP_VERSION, shell_loc.current_version_suffix),
            ),
            DropdownItem::new("changelog", shell_loc.view_changelog),
        ],
    )
    .open(s.version_open)
    .trigger(DropdownTrigger::Click)
    .on_close(|st: &mut GalleryState, _| st.version_open = false)
    .on_select(|st: &mut GalleryState, v, _| {
        if v == "changelog" {
            st.open_doc("changelog");
        } else {
            st.version = v.to_owned();
            st.feedback.message.info(format!("{} v{v}", crate::APP_BRAND));
        }
    })
    .build(cx);

    // Brand PresetColor Swatches
    let presets = [
        (PresetColor::Blue, "Blue"),
        (PresetColor::Purple, "Purple"),
        (PresetColor::Cyan, "Cyan"),
        (PresetColor::Green, "Green"),
        (PresetColor::Pink, "Pink"),
        (PresetColor::Orange, "Orange"),
    ];
    let swatch_row = row().key("gal-swatch-row").gap(if compact_xl { 2.0 } else { 3.0 }).center_y().children(presets.into_iter().map(|(preset, name)| {
        render_brand_swatch(
            format!("gal-preset-{name}"),
            preset,
            name,
            s.preset == preset,
            theme.color_bg_container,
            theme,
        )
    }));

    let compact_ctrl = row()
        .key("gal-compact-ctrl")
        .gap(5.0)
        .center_y()
        .child(AntIcon::new(&icons::COMPRESS).size(14.0).color(if s.compact { theme.primary.base } else { theme.color_text_secondary }).build(cx))
        .child(
            Switch::new("gal-compact-sw", s.compact)
                .small(true)
                .label("Compact Mode")
                .on_change(|st: &mut GalleryState| {
                    st.compact = !st.compact;
                    st.density = if st.compact {
                        DensityProfile::Compact
                    } else {
                        DensityProfile::Standard
                    };
                })
                .build(cx),
        );

    let density_tag = match theme.density {
        DensityProfile::Standard => "Std",
        DensityProfile::Compact => "Cmp",
        DensityProfile::DesktopCompact => "Desk",
        DensityProfile::IdeDense => "IDE",
    };
    let mut density_btn = Button::new(density_tag)
        .key("gal-density-btn")
        .size(ComponentSize::Small)
        .tooltip("切换桌面密度 (Standard / Compact / DesktopCompact / IdeDense)")
        .on_press(|st: &mut GalleryState| st.cycle_density());
    if theme.density == DensityProfile::IdeDense {
        density_btn = density_btn.primary();
    }
    let density_ctrl = density_btn.build(cx);

    let is_zh = antd_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let locale_ctrl = Button::new(if is_zh { "EN" } else { "中文" })
        .key("gal-locale-btn")
        .size(ComponentSize::Small)
        .tooltip("切换语言 / Switch Language (zh-CN / en-US)")
        .on_press(|st: &mut GalleryState| st.toggle_locale())
        .build(cx);

    let (fps_dot, fps_fg, fps_bg, fps_bd) = match s.fps.color_tier() {
        0 => (
            theme.color_text_tertiary,
            theme.color_text_secondary,
            theme.color_fill_quaternary,
            theme.color_border_secondary,
        ),
        1 => (
            theme.info.base,
            theme.color_text_secondary,
            theme.color_fill_quaternary,
            theme.color_border_secondary,
        ),
        2 => (
            theme.success.base,
            theme.success.base,
            theme.success.bg,
            theme.success.border,
        ),
        3 => (
            theme.warning.base,
            theme.warning.base,
            theme.warning.bg,
            theme.warning.border,
        ),
        _ => (
            theme.error.base,
            theme.error.base,
            theme.error.bg,
            theme.error.border,
        ),
    };
    let fps_live = if scr.xl && !compact_xl {
        &s.fps.live_text
    } else {
        &s.fps.live_text_short
    };
    let fps_text = fps_live.get().to_string();
    let fps_help = if s.fps.continuous {
        "全局帧率监控（连续采样中，点击切换按需刷新）"
    } else {
        "按需刷新模式（静态页面 0 FPS 休眠，点击切换连续监控）"
    };
    let mut fps_font = theme.font_code().lh(16.0);
    fps_font.size = 11.5;
    let fps_ctrl = row()
        .key("gal-fps-pill")
        .role("button")
        .label(format!("全局帧率 {}", s.fps.live_text.get()))
        .help(fps_help)
        .h(24.0)
        .px(if scr.xl { 10.0 } else { 7.0 })
        .gap(if scr.xl { 6.0 } else { 4.0 })
        .center_y()
        .radius(12.0)
        .fill(fps_bg)
        .border(1.0, fps_bd)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .on_press(|st: &mut GalleryState| st.fps.toggle_continuous())
        .child(el().w(6.0).h(6.0).radius(3.0).fill(fps_dot))
        .child(
            text(fps_text)
                .font(fps_font)
                .color(fps_fg)
                .live_text_reflow(fps_live),
        );

    let dark_icon = if s.dark { &icons::MOON } else { &icons::SUN };
    let dark_ctrl = row()
        .key("gal-dark-ctrl")
        .gap(5.0)
        .center_y()
        .child(AntIcon::new(dark_icon).size(14.0).color(if s.dark { theme.warning.base } else { theme.color_text_secondary }).build(cx))
        .child(
            Switch::new("gal-dark-sw", s.dark)
                .small(true)
                .label("Dark Mode")
                .on_change(|st: &mut GalleryState| st.dark = !st.dark)
                .build(cx),
        );

    let mut right_controls = row()
        .key("gal-right-controls")
        .pr(if compact_mobile {
            8.0
        } else if is_mobile || compact_xl {
            12.0
        } else if scr.xl {
            24.0
        } else {
            16.0
        })
        .gap(if compact_mobile {
            5.0
        } else if is_mobile || compact_xl {
            7.0
        } else if scr.xl {
            12.0
        } else {
            9.0
        })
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
        right_controls = right_controls.child(compact_ctrl).child(density_ctrl);
    }
    right_controls = right_controls.child(locale_ctrl);
    right_controls = right_controls.child(fps_ctrl);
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
    bar.box_shadow(rune::Shadow {
        y: 1.0,
        blur: 4.0,
        color: rune::Color::BLACK.alpha(if theme.dark { 0.24 } else { 0.04 }),
        ..rune::Shadow::default()
    })
}

/// Compact search + theme controls embedded at the top of the mobile navigation `Drawer` (`< 768px`).
pub fn render_drawer_controls(s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let shell_loc = cx.locale_ext::<GalleryShellLocale>();
    let presets = [
        (PresetColor::Blue, "Blue"),
        (PresetColor::Purple, "Purple"),
        (PresetColor::Cyan, "Cyan"),
        (PresetColor::Green, "Green"),
        (PresetColor::Pink, "Pink"),
        (PresetColor::Orange, "Orange"),
    ];
    let swatch_row = row().gap(6.0).center_y().children(presets.into_iter().map(|(preset, name)| {
        render_brand_swatch(
            format!("gal-drawer-preset-{name}"),
            preset,
            name,
            s.preset == preset,
            theme.color_bg_elevated,
            theme,
        )
    }));

    let is_zh = antd_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let density_tag = match theme.density {
        DensityProfile::Standard => "Standard",
        DensityProfile::Compact => "Compact",
        DensityProfile::DesktopCompact => "Desktop",
        DensityProfile::IdeDense => "IdeDense",
    };

    let mode_val = match s.top_mode {
        TopNavMode::Design => "design",
        TopNavMode::Components => "components",
        TopNavMode::Desktop => "desktop",
    };

    col()
        .w_full()
        .px(16.0)
        .py(12.0)
        .gap(12.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
        .child(
            Segmented::new(
                "gal-drawer-mode-seg",
                vec![
                    SegmentedOption::new("design", shell_loc.nav_design),
                    SegmentedOption::new("components", shell_loc.nav_components),
                    SegmentedOption::new("desktop", shell_loc.nav_desktop),
                ],
                mode_val,
            )
            .block(true)
            .on_change(|st: &mut GalleryState, val, _| {
                st.top_mode = match val {
                    "design" => TopNavMode::Design,
                    "desktop" => TopNavMode::Desktop,
                    _ => TopNavMode::Components,
                };
            })
            .build(cx),
        )
        .child(
            Input::new("gal-drawer-search", &s.search)
                .size(ComponentSize::Middle)
                .placeholder(shell_loc.drawer_search_placeholder)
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
                    } else if let Some(desk) = DESKTOP_SUITES.iter().find(|c| c.matches_query(&q)) {
                        st.open_desktop(desk.slug);
                    } else if let Some(&(slug, _, _)) = SPEC_PAGES
                        .iter()
                        .find(|&&(sl, zh, desc)| sl.contains(&q) || zh.contains(&q) || desc.to_ascii_lowercase().contains(&q))
                    {
                        st.open_spec(slug);
                    }
                })
                .build(cx),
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
                                .on_change(|st: &mut GalleryState| {
                                    st.compact = !st.compact;
                                    st.density = if st.compact {
                                        DensityProfile::Compact
                                    } else {
                                        DensityProfile::Standard
                                    };
                                })
                                .build(cx),
                        ),
                ),
        )
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    Button::new(format!("密度: {density_tag}"))
                        .key("gal-drawer-density-btn")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| st.cycle_density())
                        .build(cx),
                )
                .child(
                    Button::new(if is_zh { "English" } else { "中文" })
                        .key("gal-drawer-locale-btn")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| st.toggle_locale())
                        .build(cx),
                ),
        )
}

trait TagHelper {
    fn size_hint(self, cx: &UiCtx) -> El;
}

impl TagHelper for Tag {
    fn size_hint(self, cx: &UiCtx) -> El {
        self.bordered(false).build(cx)
    }
}

/// Renders a circular brand color swatch using a fixed concentric 2-layer structure
/// (`ring` + `core`) so toggling active presets never swaps tree depth or leaves ghosted exit nodes.
fn render_brand_swatch(
    key: String,
    preset: PresetColor,
    name: &'static str,
    active: bool,
    gap_bg: rune::Color,
    theme: &AntTheme,
) -> El {
    let seed = preset.seed();
    let anim = if theme.motion {
        rune::Anim::from(rune::Curve::tween(0.18, rune::Easing::EASE_OUT))
    } else {
        rune::Anim::INSTANT
    };

    let mut ring = el()
        .key(format!("{key}-ring"))
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(10.0)
        .fill(seed)
        .center()
        .scale(if active { 1.0 } else { 0.72 })
        .scale_motion(anim.clone())
        .opacity(if active { 1.0 } else { 0.0 })
        .opacity_motion(anim.clone())
        .inert()
        .child(el().w(16.0).h(16.0).radius(8.0).fill(gap_bg).inert());

    let mut core = el()
        .key(format!("{key}-core"))
        .w(14.0)
        .h(14.0)
        .radius(7.0)
        .fill(seed)
        .scale(if active { 12.0 / 14.0 } else { 1.0 })
        .scale_motion(anim)
        .inert();
    if theme.motion {
        ring = ring.animated_changes();
        core = core.animated_changes();
    }

    el().key(key)
        .role("button")
        .label(format!("Brand color {name}"))
        .a11y_selected(active)
        .w(20.0)
        .h(20.0)
        .radius(10.0)
        .center()
        .hover_scale(1.08)
        .press_scale(0.92)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .on_press(move |st: &mut GalleryState| st.preset = preset)
        .child(ring)
        .child(core)
}
