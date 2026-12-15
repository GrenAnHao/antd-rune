//! Dedicated 1:1 Official Ant Design v6.7.3 Documentation for `Steps`.

use std::cell::RefCell;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

thread_local! {
    static STEPS_CLICK_CUR: RefCell<usize> = const { RefCell::new(0) };
    static STEPS_PANEL_CUR: RefCell<usize> = const { RefCell::new(0) };
    static STEPS_MC_COUNT: RefCell<usize> = const { RefCell::new(7) };
    static STEPS_MC_CUR: RefCell<usize> = const { RefCell::new(3) };
    static STEPS_NAV_CUR: RefCell<usize> = const { RefCell::new(0) };
}

pub fn doc_steps(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    let click_cur = STEPS_CLICK_CUR.with(|c| *c.borrow());
    let panel_cur = STEPS_PANEL_CUR.with(|c| *c.borrow());
    let mc_count = STEPS_MC_COUNT.with(|c| *c.borrow());
    let mc_cur = STEPS_MC_CUR.with(|c| *c.borrow());
    let nav_cur = STEPS_NAV_CUR.with(|c| *c.borrow());

    let content = "This is a content.";
    let basic_items = vec![
        StepItem::new("Finished").content(content),
        StepItem::new("In Progress").content(content).sub_title("Left 00:00:08"),
        StepItem::new("Waiting").content(content),
    ];

    // 1. Simple (simple.tsx — default, outlined, small, small outlined)
    let d_simple = col()
        .w_full()
        .gap(24.0)
        .child(Steps::new("steps-simple-1", 1, basic_items.clone()).build(theme))
        .child(
            Steps::new("steps-simple-2", 1, basic_items.clone())
                .variant(StepsVariant::Outlined)
                .build(theme),
        )
        .child(Steps::new("steps-simple-3", 1, basic_items.clone()).small(true).build(theme))
        .child(
            Steps::new("steps-simple-4", 1, basic_items)
                .small(true)
                .variant(StepsVariant::Outlined)
                .build(theme),
        );

    // 2. Error (error.tsx)
    let d_error = Steps::new(
        "steps-err",
        1,
        vec![
            StepItem::new("Finished").content("This is a content"),
            StepItem::new("In Process").content("This is a content"),
            StepItem::new("Waiting").content("This is a content"),
        ],
    )
    .status(StepStatus::Error)
    .build(theme);

    // 3. Vertical (vertical.tsx — default & small side by side)
    let vert_items = vec![
        StepItem::new("Finished").content(content),
        StepItem::new("In Progress").content(content),
        StepItem::new("Waiting").content(content),
    ];
    let d_vertical = row()
        .w_full()
        .items_start()
        .child(
            el().grow(1.0).shrink().w(0.0).min_w(0.0).child(
                Steps::new("steps-vert-1", 1, vert_items.clone())
                    .orientation(StepsDirection::Vertical)
                    .build(theme),
            ),
        )
        .child(
            el().grow(1.0).shrink().w(0.0).min_w(0.0).child(
                Steps::new("steps-vert-2", 1, vert_items.clone())
                    .orientation(StepsDirection::Vertical)
                    .small(true)
                    .build(theme),
            ),
        );

    // 4. Clickable (clickable.tsx — horizontal + divider + vertical synchronized)
    let click_items = vec![
        StepItem::new("Step 1").content(content),
        StepItem::new("Step 2").content(content),
        StepItem::new("Step 3").content(content),
    ];
    let d_clickable = col()
        .w_full()
        .gap(0.0)
        .child(
            Steps::new("steps-click-h", click_cur, click_items.clone())
                .on_change(|_st: &mut GalleryState, idx, _| {
                    STEPS_CLICK_CUR.with(|c| *c.borrow_mut() = idx);
                })
                .build(theme),
        )
        .child(Divider::new().build(theme))
        .child(
            Steps::new("steps-click-v", click_cur, click_items)
                .orientation(StepsDirection::Vertical)
                .on_change(|_st: &mut GalleryState, idx, _| {
                    STEPS_CLICK_CUR.with(|c| *c.borrow_mut() = idx);
                })
                .build(theme),
        );

    // 5. Panel (panel.tsx — filled + small outlined with Step 2 error)
    let panel_items = vec![
        StepItem::new("Step 1").sub_title("00:00").content(content),
        StepItem::new("Step 2").content(content).status(StepStatus::Error),
        StepItem::new("Step 3").content(content),
    ];
    let d_panel = col()
        .w_full()
        .gap(16.0)
        .child(
            Steps::new("steps-panel-1", panel_cur, panel_items.clone())
                .steps_style(StepsStyle::Panel)
                .on_change(|_st: &mut GalleryState, idx, _| {
                    STEPS_PANEL_CUR.with(|c| *c.borrow_mut() = idx);
                })
                .build(theme),
        )
        .child(
            Steps::new("steps-panel-2", panel_cur, panel_items)
                .steps_style(StepsStyle::Panel)
                .small(true)
                .variant(StepsVariant::Outlined)
                .on_change(|_st: &mut GalleryState, idx, _| {
                    STEPS_PANEL_CUR.with(|c| *c.borrow_mut() = idx);
                })
                .build(theme),
        );

    // 6. Icon (icon.tsx — USER, SOLUTION, LOADING spin, SMILE)
    let d_icon = Steps::new(
        "steps-doc-icon",
        2,
        vec![
            StepItem::new("Login").icon(&icons::USER).status(StepStatus::Finish),
            StepItem::new("Verification").icon(&icons::SOLUTION).status(StepStatus::Finish),
            StepItem::new("Pay").icon(&icons::LOADING).icon_spin(true).status(StepStatus::Process),
            StepItem::new("Done").icon(&icons::SMILE).status(StepStatus::Wait),
        ],
    )
    .build(theme);

    // 7. Title Placement & Progress (title-placement.tsx)
    let d_title_placement = col()
        .w_full()
        .gap(21.0)
        .child(
            Steps::new("steps-tp-1", 1, vert_items.clone())
                .title_placement(StepsTitlePlacement::Vertical)
                .ellipsis(true)
                .build(theme),
        )
        .child(
            Steps::new("steps-tp-2", 1, vert_items.clone())
                .title_placement(StepsTitlePlacement::Vertical)
                .percent(60.0)
                .build(theme),
        )
        .child(
            Steps::new("steps-tp-3", 1, vert_items.clone())
                .title_placement(StepsTitlePlacement::Vertical)
                .percent(80.0)
                .small(true)
                .build(theme),
        );

    // 8. Max Count (max-count.tsx — 3..7 dynamic count, maxCount=5, interactive prev/next)
    let mc_items: Vec<StepItem> = (1..=mc_count).map(|i| StepItem::new(format!("Step {i}"))).collect();
    let d_max_count = col()
        .w_full()
        .gap(16.0)
        .child(Title::new("Number of Steps", 5).build(theme))
        .child(
            Steps::new("steps-mc", mc_cur, mc_items)
                .max_count(5)
                .on_change(|_st: &mut GalleryState, idx, _| {
                    STEPS_MC_CUR.with(|c| *c.borrow_mut() = idx);
                })
                .build(theme),
        )
        .child(
            row()
                .w_full()
                .justify_center()
                .center_y()
                .gap(8.0)
                .child(
                    Button::new("")
                        .key("steps-mc-prev")
                        .icon(&icons::LEFT)
                        .disabled(mc_cur == 0)
                        .on_press(|_st: &mut GalleryState| {
                            STEPS_MC_CUR.with(|c| {
                                let mut b = c.borrow_mut();
                                *b = b.saturating_sub(1);
                            });
                        })
                        .build(theme),
                )
                .child(
                    el().w(120.0).child(
                        InputNumber::new("steps-mc-num", mc_count as f64)
                            .min(3.0)
                            .max(7.0)
                            .precision(0)
                            .label("Number of Steps")
                            .on_change(|_st: &mut GalleryState, v, _| {
                                let next_cnt = (v.round() as usize).clamp(3, 7);
                                STEPS_MC_COUNT.with(|c| *c.borrow_mut() = next_cnt);
                                STEPS_MC_CUR.with(|c| *c.borrow_mut() = (next_cnt - 1) / 2);
                            })
                            .build(theme),
                    ),
                )
                .child(
                    Button::new("")
                        .key("steps-mc-next")
                        .icon(&icons::RIGHT)
                        .disabled(mc_cur + 1 >= mc_count)
                        .on_press(move |_st: &mut GalleryState| {
                            STEPS_MC_CUR.with(|c| {
                                let mut b = c.borrow_mut();
                                *b = (*b + 1).min(mc_count - 1);
                            });
                        })
                        .build(theme),
                ),
        );

    // 9. Progress Dot (progress-dot.tsx — horizontal + vertical, filled + outlined)
    let d_dot = col()
        .w_full()
        .gap(16.0)
        .child(
            Steps::new("steps-dot-1", 1, vert_items.clone())
                .steps_style(StepsStyle::Dot)
                .build(theme),
        )
        .child(
            Steps::new("steps-dot-2", 1, vert_items.clone())
                .steps_style(StepsStyle::Dot)
                .variant(StepsVariant::Outlined)
                .build(theme),
        )
        .child(Divider::new().build(theme))
        .child(
            row()
                .w_full()
                .gap(16.0)
                .items_start()
                .child(
                    el().grow(1.0).shrink().w(0.0).min_w(0.0).child(
                        Steps::new("steps-dot-v1", 1, vert_items.clone())
                            .steps_style(StepsStyle::Dot)
                            .orientation(StepsDirection::Vertical)
                            .build(theme),
                    ),
                )
                .child(
                    el().grow(1.0).shrink().w(0.0).min_w(0.0).child(
                        Steps::new("steps-dot-v2", 1, vert_items)
                            .steps_style(StepsStyle::Dot)
                            .orientation(StepsDirection::Vertical)
                            .variant(StepsVariant::Outlined)
                            .build(theme),
                    ),
                ),
        );

    // 10. Navigation (nav.tsx — 3 interactive navigation rows)
    let d_nav = col()
        .w_full()
        .gap(24.0)
        .child(
            Steps::new(
                "steps-nav-1",
                nav_cur,
                vec![
                    StepItem::new("Step 1").sub_title("00:00:05").status(StepStatus::Finish).content(content),
                    StepItem::new("Step 2").sub_title("00:01:02").status(StepStatus::Process).content(content),
                    StepItem::new("Step 3").sub_title("waiting for longlong time").status(StepStatus::Wait).content(content),
                ],
            )
            .steps_style(StepsStyle::Navigation)
            .small(true)
            .on_change(|_st: &mut GalleryState, idx, _| STEPS_NAV_CUR.with(|c| *c.borrow_mut() = idx))
            .build(theme),
        )
        .child(
            Steps::new(
                "steps-nav-2",
                nav_cur,
                vec![
                    StepItem::new("Step 1").status(StepStatus::Finish),
                    StepItem::new("Step 2").status(StepStatus::Process),
                    StepItem::new("Step 3").status(StepStatus::Wait),
                    StepItem::new("Step 4").status(StepStatus::Wait),
                ],
            )
            .steps_style(StepsStyle::Navigation)
            .on_change(|_st: &mut GalleryState, idx, _| STEPS_NAV_CUR.with(|c| *c.borrow_mut() = idx))
            .build(theme),
        )
        .child(
            Steps::new(
                "steps-nav-3",
                nav_cur,
                vec![
                    StepItem::new("finish 1").status(StepStatus::Finish),
                    StepItem::new("finish 2").status(StepStatus::Finish),
                    StepItem::new("current process").status(StepStatus::Process),
                    StepItem::new("wait").status(StepStatus::Wait).disabled(true),
                ],
            )
            .steps_style(StepsStyle::Navigation)
            .small(true)
            .on_change(|_st: &mut GalleryState, idx, _| STEPS_NAV_CUR.with(|c| *c.borrow_mut() = idx))
            .build(theme),
        );

    // 11. Inline (inline.tsx — embedded inside a list of 4 items with hover Tooltip)
    let inline_items = vec![
        StepItem::new("Step 1").content("This is Step 1"),
        StepItem::new("Step 2").content("This is Step 2"),
        StepItem::new("Step 3").content("This is Step 3"),
    ];
    let inline_rows = [
        ("Ant Design Title 1", 0usize, None),
        ("Ant Design Title 2", 1usize, Some(StepStatus::Error)),
        ("Ant Design Title 3", 2usize, None),
        ("Ant Design Title 4", 1usize, None),
    ];
    let inline_avatars = [
        (theme.primary.bg, theme.primary.base),
        (theme.success.bg, theme.success.base),
        (theme.warning.bg, theme.warning.base),
        (theme.error.bg, theme.error.base),
    ];
    let mut d_inline = col().w_full().gap(0.0);
    for (r_idx, (row_title, cur, st_ov)) in inline_rows.into_iter().enumerate() {
        let mut st_builder = Steps::new(format!("steps-inline-row-{r_idx}"), cur, inline_items.clone())
            .steps_style(StepsStyle::Inline);
        if let Some(st) = st_ov {
            st_builder = st_builder.status(st);
        }
        let (av_bg, av_fg) = inline_avatars[r_idx % inline_avatars.len()];
        let mut row_card = row()
            .w_full()
            .py(12.0)
            .px(16.0)
            .gap(16.0)
            .items_start()
            .child(Avatar::icon(&icons::USER).bg(av_bg).fg(av_fg).build(theme))
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(0.0)
                    .child(
                        el().w_fit()
                            .hover_group()
                            .cursor(rune::Cursor::Pointer)
                            .child(
                                text(row_title)
                                    .font(theme.font_base())
                                    .color(theme.link.base)
                                    .group_color(theme.link.hover),
                            ),
                    )
                    .child(
                        text("Ant Design, a design language for background applications, is refined by Ant UED Team")
                            .font(theme.font_base())
                            .color(theme.color_text_tertiary)
                            .wrap(),
                    )
                    .child(el().w_full().mt(8.0).child(st_builder.build_with_layer(theme, layer))),
            );
        if r_idx + 1 < 4 {
            row_card = row_card.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);
        }
        d_inline = d_inline.child(row_card);
    }

    // 12. Inline Variant (inline-variant.tsx — 5 items, colorPrimaryText=#1677ff / colorPrimaryTextActive=#0958d9, offset=2)
    let iv_items: Vec<StepItem> = (1..=5)
        .map(|i| StepItem::new(format!("Step {i}")).sub_title("Sub Title").content(format!("This is Step {i}")))
        .collect();
    let d_inline_variant = col()
        .w_full()
        .gap(0.0)
        .child(
            Steps::new("steps-iv-1", 1, iv_items.clone())
                .steps_style(StepsStyle::Inline)
                .build_with_layer(theme, layer),
        )
        .child(
            Steps::new("steps-iv-2", 4, iv_items.clone())
                .steps_style(StepsStyle::Inline)
                .status(StepStatus::Finish)
                .styles(
                    StepsStyles::new()
                        .item_title_color(theme.primary.base)
                        .item_subtitle_color(theme.primary.active),
                )
                .build_with_layer(theme, layer),
        )
        .child(
            Steps::new("steps-iv-3", 1, iv_items[2..].to_vec())
                .steps_style(StepsStyle::Inline)
                .offset(2)
                .build_with_layer(theme, layer),
        );

    // 13. Style Class (style-class.tsx v6.0.0 — semantic root & item styles object / styles_fn)
    let sc_items = vec![
        StepItem::new("Finished").content("This is a content."),
        StepItem::new("In Progress").content("This is a content."),
        StepItem::new("Waiting").content("This is a content."),
    ];
    let sc_root = StepsStyles::new()
        .root_border(2.0, theme.color_border)
        .root_border_dashed(true)
        .root_border_radius(theme.border_radius)
        .root_padding(theme.padding);
    let d_style_class = col()
        .w_full()
        .gap(16.0)
        .child(
            Steps::new("steps-sc-obj", 1, sc_items.clone())
                .styles(
                    sc_root
                        .clone()
                        .item_icon_radius_pct(0.30)
                        .item_content_italic(true),
                )
                .build(theme),
        )
        .child(
            Steps::new("steps-sc-fn", 1, sc_items)
                .steps_style(StepsStyle::Navigation)
                .styles(sc_root)
                .styles_fn(|info| {
                    if info.steps_style == StepsStyle::Navigation {
                        StepsStyles::new().root_border_color(hex(0x1890FF))
                    } else {
                        StepsStyles::new()
                    }
                })
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new("steps-simple", "基本用法", "简单的步骤条（包含 Filled / Outlined 变体与 Medium / Small 尺寸）。", "Steps::new(\"steps\", 1, items).variant(StepsVariant::Outlined).build(theme)", d_simple),
            CodeBoxSpec::new("steps-error", "步骤运行错误", "使用 Steps 的 status 属性来指定当前步骤的状态。", "Steps::new(\"steps\", 1, items).status(StepStatus::Error).build(theme)", d_error),
            CodeBoxSpec::new("steps-vertical", "竖直方向的步骤条", "简单的竖直方向的步骤条（含默认与 small 尺寸）。", "Steps::new(\"steps\", 1, items).orientation(StepsDirection::Vertical).build(theme)", d_vertical),
            CodeBoxSpec::new("steps-clickable", "可点击", "设置 on_change 后，Steps 变为可点击状态，水平与垂直步骤条联动切换。", "Steps::new(\"steps\", cur, items).on_change(|st, idx, _| ...).build(theme)", d_clickable),
            CodeBoxSpec::new("steps-panel", "面板式步骤", "面板式步骤条（支持 Filled 与 Outlined 变体、小号尺寸及单步错误态）。", "Steps::new(\"panel\", cur, items).steps_style(StepsStyle::Panel).build(theme)", d_panel),
            CodeBoxSpec::new("steps-icon", "带图标的步骤条", "通过设置 StepItem::icon 属性，可以启用自定义图标。", "StepItem::new(\"Pay\").icon(&icons::LOADING).icon_spin(true)", d_icon),
            CodeBoxSpec::new("steps-title-placement", "标签放置位置与进度", "标题放于图标下方（Vertical），支持 ellipsis 省略与 percent 进度圆环。", "Steps::new(\"tp\", 1, items).title_placement(StepsTitlePlacement::Vertical).percent(60.0).build(theme)", d_title_placement),
            CodeBoxSpec::new("steps-max-count", "限量展示", "通过 max_count(5) 限制最多展示的步骤项数，超出部分自动折叠为禁用省略号。", "Steps::new(\"mc\", cur, items).max_count(5).on_change(...).build(theme)", d_max_count),
            CodeBoxSpec::new("steps-progress-dot", "点状步骤条", "包含步骤点的进度条（水平与垂直、Filled 与 Outlined）。", "Steps::new(\"dot\", 1, items).steps_style(StepsStyle::Dot).build(theme)", d_dot),
            CodeBoxSpec::new("steps-nav", "导航步骤", "导航类型的步骤条，含带子标题小号、四步标准及含禁用态多组联动。", "Steps::new(\"nav\", cur, items).steps_style(StepsStyle::Navigation).build(theme)", d_nav),
            CodeBoxSpec::new("steps-inline", "内联步骤", "内联类型的步骤条，适合嵌在列表项底部展示微型步骤（悬停显示步骤说明 Tooltip）。", "Steps::new(\"inline\", cur, items).steps_style(StepsStyle::Inline).build_with_layer(theme, layer)", d_inline),
            CodeBoxSpec::new("steps-inline-variant", "内联样式组合", "结合标题、子标题、连接线色覆盖以及 offset(2) 偏移展示丰富的内联组合。", "Steps::new(\"iv\", 1, items).steps_style(StepsStyle::Inline).offset(2).build_with_layer(theme, layer)", d_inline_variant),
            CodeBoxSpec::new("steps-style-class", "自定义语义结构的样式和类", "通过 styles 与 styles_fn 函数，定制 Steps 内部 root、item_icon、item_content 等语义化结构样式。", "Steps::new(\"sc\", 1, items).styles(StepsStyles::new().root_border(2.0, theme.color_border).item_icon_radius_pct(0.30).item_content_italic(true)).build(theme)", d_style_class).ribbon("6.0.0"),
        ],
        vec![
            ApiRow::new("current / initial", "当前步骤索引（0 基准）/ 起始序号偏移", "usize / usize", "0 / 0"),
            ApiRow::new("steps_style / variant", "步骤形态 (Default | Dot | Navigation | Panel | Inline) / 变体 (6.7.0)", "StepsStyle / StepsVariant", "Default / Filled"),
            ApiRow::new("orientation / title_placement", "步骤条方向 (Horizontal | Vertical) / 标题位置", "StepsDirection / StepsTitlePlacement", "Horizontal / Horizontal"),
            ApiRow::new("status / percent", "指定当前步骤状态 / 进行中圆环进度百分比 (0..=100)", "Option<StepStatus> / Option<f32>", "None / None"),
            ApiRow::new("max_count / ellipsis / offset", "最大展示步骤数 (>=3) / 文本省略 / Inline 偏移槽位", "Option<usize> / bool / usize", "None / false / 0"),
            ApiRow::new("styles / styles_fn", "自定义各语义化结构样式对象与状态回调 (6.0.0)", "StepsStyles / Fn(&StepsStyleInfo) -> StepsStyles", "-"),
            ApiRow::new("small / responsive", "迷你尺寸 (24px) / 窄屏 (<576px) 自动转垂直", "bool / bool", "false / true"),
            ApiRow::new("on_change / clickable", "步骤切换回调 / 无回调时允许非受控点击切换", "Fn(&mut S, usize, &mut Tx) / bool", "None / false"),
            ApiRow::new("StepItem::{icon, icon_spin, status, disabled, sub_title, content}", "单步图标、旋转、状态覆盖、禁用与描述文案", "StepItem", "-"),
        ],
        vec![
            TokenRow::new("control_height / control_height_sm", "标准 / 迷你步骤序号圆圈直径 (iconSize)", "f32", "32.0 / 24.0"),
            TokenRow::new("color_primary", "进行中填充、完成连线及激活指示条主色", "Color", "#1677FF"),
            TokenRow::new("color_primary_bg", "已完成/进行中 Filled 图标底色 (finishIconBgColor)", "Color", "#E6F4FF"),
            TokenRow::new("color_error", "错误状态图标、连线与文案颜色", "Color", "#FF4D4F"),
        ],
    )
}
