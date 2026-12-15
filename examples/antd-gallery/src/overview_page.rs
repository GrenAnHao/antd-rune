//! Mode B — `组件总览 - Ant Design` (`overview`) & `更新日志 v6.7.0` (`changelog`) (1:1 Screenshot 1).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cursor, El, TextStyle, col, el, row, text};

use crate::catalog::{ALL_COMPONENTS, CATEGORY_GROUPS, ComponentMeta};
use crate::miniatures::render_miniature;
use crate::official_covers::official_cover;
use crate::state::{GalleryChromeTokens, GalleryShellLocale, GalleryState};

pub fn render_overview(s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let shell_loc = cx.locale_ext::<GalleryShellLocale>();
    let chrome_tok = cx.theme_ext::<GalleryChromeTokens>();
    let active_query = if !s.overview_search.text.trim().is_empty() {
        s.overview_search.text.trim().to_owned()
    } else {
        s.search.text.trim().to_owned()
    };

    let sel_tint = theme.primary.base.alpha(0.22);

    let intro_el = if theme.screens().is_mobile() {
        row()
            .w_full()
            .items_start()
            .gap(6.0)
            .child(Text::new("antd-rune").code(true).build(cx))
            .child(
                text("为应用提供了丰富的基础 UI 组件，我们还将持续探索企业级应用的最佳 UI 实践。除了官方组件，我们也提供了社区精选组件作为必要的补充，全部 71 个组件均基于 Rune WGPU 原生渲染。")
                    .grow(1.0)
                    .min_w(0.0)
                    .font(theme.font_base())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            )
    } else {
        row()
            .w_full()
            .flex_wrap()
            .gap(4.0)
            .center_y()
            .child(Text::new("antd-rune").code(true).build(cx))
            .child(
                text("为应用提供了丰富的基础 UI 组件，我们还将持续探索企业级应用的最佳 UI 实践。除了官方组件，我们也提供了")
                    .font(theme.font_base())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            )
            .child(
                text("社区精选组件")
                    .font(theme.font_base())
                    .color(theme.primary.base)
                    .selectable(true)
                    .selection_color(sel_tint),
            )
            .child(
                text("作为必要的补充，全部 71 个组件均基于 Rune WGPU 原生渲染。")
                    .font(theme.font_base())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            )
    };

    // 1. H1 "组件总览" + Intro Paragraph matching Screenshot 3 & ComponentOverview
    let header = col()
        .key("gal-doc-top")
        .w_full()
        .selection_group(true)
        .gap(16.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .center_y()
                .gap(8.0)
                .child(
                    text(shell_loc.overview_title)
                        .font(TextStyle::new(if theme.screens().is_mobile() { 24.0 } else { 30.0 }, 600.0).lh(if theme.screens().is_mobile() { 32.0 } else { 38.0 }))
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(
                    Tag::new(format!("{} · {}", chrome_tok.density_label, cx.locale().lang_tag()))
                        .key("ov-ctx-badge")
                        .preset(s.preset)
                        .build(cx),
                ),
        )
        .child(intro_el);

    // 2. Full-width Borderless 20px "搜索组件" Live Search Bar between top/bottom split lines
    //    (1:1 `.dumi/theme/builtins/ComponentOverview/index.tsx`: zero blue focus box!)
    let search_bar = col()
        .w_full()
        .py(10.0)
        .border_sides([1.0, 0.0, 1.0, 0.0], theme.color_split)
        .child(
            Input::new("ov-search-input", &s.overview_search)
                .variant(Variant::Borderless)
                .font_size(20.0)
                .padding_x(0.0)
                .placeholder(shell_loc.overview_search_placeholder)
                .allow_clear(true)
                .suffix(
                    AntIcon::new(&icons::SEARCH)
                        .size(18.0)
                        .color(theme.color_text_quaternary)
                        .build(cx),
                )
                .on_edit(|st: &mut GalleryState| &mut st.overview_search)
                .on_clear(|st: &mut GalleryState, _| st.overview_search = rune::TextEdit::default())
                .build(cx),
        );

    // 3. Category Sections (`通用 4`, `布局 7`, `导航 7`, `数据录入 18`, `数据展示 21`, `反馈 11`, `其他 3`)
    let mut sections_col = col().w_full().gap(32.0);
    let mut total_matched = 0usize;

    for cat in CATEGORY_GROUPS {
        let comps: Vec<&'static ComponentMeta> = ALL_COMPONENTS
            .iter()
            .filter(|c| c.category == cat.key && c.matches_query(&active_query))
            .collect();

        if comps.is_empty() {
            continue;
        }
        total_matched += comps.len();

        let count_badge = el()
            .px(7.0)
            .h(20.0)
            .radius(4.0)
            .fill(theme.color_fill_tertiary)
            .border(1.0, theme.color_border_secondary)
            .center()
            .child(
                text(format!("{}", comps.len()))
                    .font(TextStyle::new(12.0, 500.0).mono())
                    .color(theme.color_text_secondary),
            );

        let cat_header = row()
            .gap(10.0)
            .center_y()
            .child(
                text(cat.zh)
                    .font(TextStyle::new(24.0, 500.0).lh(32.0))
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint),
            )
            .child(count_badge);

        // Responsive 4 / 3 / 2 / 1-column Ant Design Grid (`xs=24, sm=12, lg=8, xl=6`, `gutter={[20..24]}`)
        let g_xy = if theme.screens().is_mobile() { 14.0 } else { 24.0 };
        let grid_rows = Row::new()
            .gutter(g_xy, g_xy)
            .cols(comps.into_iter().map(|comp| {
                Col::new(6, render_preview_card(comp, cx))
                    .xs(24)
                    .sm(12)
                    .lg(8)
                    .xl(6)
            }))
            .build(cx);

        sections_col = sections_col.child(
            col()
                .key(format!("ov-cat-{}", cat.key))
                .w_full()
                .gap(20.0)
                .child(cat_header)
                .child(grid_rows),
        );
    }

    if total_matched == 0 {
        sections_col = sections_col.child(
            Empty::new()
                .key("ov-empty")
                .description(format!("未找到匹配 \"{active_query}\" 的组件"))
                .build(cx),
        );
    }

    let right_pad = if theme.screens().xl { 44.0 } else { 0.0 };
    col()
        .w_full()
        .min_w(0.0)
        .pr(right_pad)
        .pb(48.0)
        .gap(24.0)
        .child(header)
        .child(search_bar)
        .child(sections_col)
}

#[inline(never)]
fn render_preview_card(comp: &'static ComponentMeta, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let slug = comp.slug;
    let title = comp.display_title();

    let mut hdr = row()
        .w_full()
        .h(44.0)
        .px(18.0)
        .center_y()
        .justify_between()
        .gap(6.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
        .child(
            text(title.clone())
                .grow(1.0)
                .min_w(0.0)
                .truncate()
                .font(TextStyle::new(13.5, 600.0).lh(22.0))
                .color(theme.color_text),
        );

    if let Some(ver) = comp.version_tag {
        hdr = hdr.child(Tag::new(ver).color(TagColor::Success).bordered(false).build(cx));
    }

    let preview_visual = if let Some(cover_svg) = official_cover(comp.slug, theme.dark) {
        let icon_sz = cover_svg.view_box().map_or(144.0, |[_, _, vw, vh]| vw.max(vh));
        rune::icon(cover_svg, icon_sz)
    } else {
        render_miniature(comp.slug, cx)
    };

    // 1:1 `ComponentOverview/index.tsx`: Card size="small" body padding (12px) + `.componentsOverviewImg` (152px) = 176px
    let body = el()
        .w_full()
        .h(176.0)
        .padding(12.0)
        .center()
        .clip_soft(0.0)
        .child(preview_visual);

    // 1:1 `ComponentOverview/index.tsx`: crisp 1px border at rest (NO muddy static drop-shadow)
    col()
        .key(format!("ov-card-{}", comp.slug))
        .role("button")
        .label(title)
        .w_full()
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_container)
        .border(1.0, theme.color_border_secondary)
        .hover_border(theme.primary.border_hover)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .on_press(move |st: &mut GalleryState| st.open_doc(slug))
        .child(hdr)
        .child(body)
}

/// Renders the `"更新日志 v6.7.0"` page when selected from the left sidebar.
pub fn render_changelog(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let shell_loc = cx.locale_ext::<GalleryShellLocale>();
    let sel_tint = theme.primary.base.alpha(0.22);
    let right_pad = if theme.screens().xl { 44.0 } else { 0.0 };
    col()
        .key("gal-doc-top")
        .w_full()
        .min_w(0.0)
        .selection_group(true)
        .pr(right_pad)
        .pb(36.0)
        .gap(20.0)
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(
                    text(shell_loc.changelog_title)
                        .font(TextStyle::new(30.0, 600.0).lh(38.0))
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(Tag::new(crate::APP_VERSION_TAG).color(TagColor::Success).build(cx)),
        )
        .child(
            Alert::new("Ant Design Rune (antd-rune) 严格遵循语义化版本控制（SemVer 2.0），版本号以当前仓库发布版本为准，组件与设计规范持续对齐 Ant Design v6。")
                .alert_type(AlertType::Info)
                .show_icon(true)
                .build(cx),
        )
        .child(
            Card::new()
                .key("cl-card-current")
                .title(format!("v{} (2026-12-14)", crate::APP_VERSION))
                .extra(Tag::new("Current").preset(PresetColor::Blue).build(cx))
                .child(
                    Timeline::new(vec![
                        TimelineItem::new("色彩管线：IEC 61966-2-1 精确 sRGB <-> Linear-sRGB 硬件级色彩对齐，#1677FF 与 #141414 像素零偏差。")
                            .label("Tokens")
                            .color(TimelineColor::Blue),
                        TimelineItem::new("Button：完整支持 6x6 color × variant 二维变体矩阵（Solid / Outlined / Dashed / Filled / Text / Link）。")
                            .label("General")
                            .color(TimelineColor::Green),
                        TimelineItem::new("Masonry 瀑布流与 Listy 虚拟列表：基于 Rune GPU 布局引擎实现零 DOM 开销高性能虚拟渲染。")
                            .label("Layout")
                            .color(TimelineColor::Green),
                        TimelineItem::new("全量 71 个官方组件独立交互文档页、API 属性表与 Design Token 主题变量表全覆盖，并集成 UiCtx / WidgetStore / AntLocale / IdeDense。")
                            .label("Foundation")
                            .color(TimelineColor::Blue),
                    ])
                    .build(cx),
                )
                .build(cx),
        )
}
