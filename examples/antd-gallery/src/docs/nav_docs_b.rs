//! Dedicated 1:1 Official Ant Design v6 docs for Navigation Part B (`pagination`, `steps`, `tabs`).

use std::cell::RefCell;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

thread_local! {
    static PG_CHANGER_PAGE: RefCell<usize> = const { RefCell::new(1) };
    static PG_CHANGER_SIZE: RefCell<usize> = const { RefCell::new(20) };
    static TABS_SIZE_DEMO: RefCell<ComponentSize> = const { RefCell::new(ComponentSize::Middle) };
    static TABS_POS_DEMO: RefCell<TabPosition> = const { RefCell::new(TabPosition::Top) };
    static TABS_IND_ALIGN: RefCell<TabIndicatorAlign> = const { RefCell::new(TabIndicatorAlign::Center) };
    static TABS_EXTRA_LEFT: RefCell<bool> = const { RefCell::new(true) };
    static TABS_EXTRA_RIGHT: RefCell<bool> = const { RefCell::new(true) };
}

pub fn doc_pagination(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let chg_page = PG_CHANGER_PAGE.with(|c| *c.borrow());
    let chg_size = PG_CHANGER_SIZE.with(|c| *c.borrow());

    // 1. Basic + More ±5 jump + Quick Jumper + Total
    let d_more = Pagination::new("pg-doc-full", s.page, 500)
        .show_total(format!("共 500 条 · 当前第 {} 页", s.page))
        .quick_jumper_label("跳至", "页")
        .on_change(|st: &mut GalleryState, p, _| st.page = p)
        .build(theme);

    // 2. Align (v5.19.0: Start / Center / End, uncontrolled!)
    let d_align = col()
        .w_full()
        .gap(12.0)
        .child(Pagination::new("pg-al-start", 1, 50).align(PaginationAlign::Start).build(theme))
        .child(Pagination::new("pg-al-center", 2, 50).align(PaginationAlign::Center).build(theme))
        .child(Pagination::new("pg-al-end", 3, 50).align(PaginationAlign::End).build(theme));

    // 3. Page Size Changer + All features (demo/changer.tsx + all.tsx)
    let start_idx = (chg_page.saturating_sub(1)) * chg_size + 1;
    let end_idx = (chg_page * chg_size).min(200);
    let d_changer = col()
        .w_full()
        .gap(12.0)
        .child(
            Pagination::new("pg-doc-changer", chg_page, 200)
                .page_size(chg_size)
                .show_total(format!("{start_idx}-{end_idx} / 共 200 条"))
                .show_size_changer(true)
                .page_size_options(vec![10, 20, 50, 100])
                .quick_jumper_label("跳至", "页")
                .on_change(|_st: &mut GalleryState, p, _| PG_CHANGER_PAGE.with(|c| *c.borrow_mut() = p))
                .on_page_size_change(|_st: &mut GalleryState, p, ps, _| {
                    PG_CHANGER_PAGE.with(|c| *c.borrow_mut() = p);
                    PG_CHANGER_SIZE.with(|c| *c.borrow_mut() = ps);
                })
                .build(theme),
        )
        .child(
            Pagination::new("pg-doc-less", 5, 200)
                .show_less_items(true)
                .prev_next_text("Previous", "Next")
                .build(theme),
        );

    // 4. Simple + Mini (24px) + Disabled
    let d_simple = col()
        .w_full()
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(24.0)
                .center_y()
                .child(
                    Pagination::new("pg-doc-simple", s.page_simple, 50)
                        .simple(true)
                        .on_change(|st: &mut GalleryState, p, _| st.page_simple = p)
                        .build(theme),
                )
                .child(
                    Pagination::new("pg-doc-sm", s.page, 80)
                        .size(ComponentSize::Small)
                        .show_total("Total 80 items")
                        .on_change(|st: &mut GalleryState, p, _| st.page = p)
                        .build(theme),
                ),
        )
        .child(Pagination::new("pg-doc-disabled", 2, 50).disabled(true).build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new("pg-more", "标准分页、±5 跨跳与快速跳转", "32px 正方形页码按钮，总页数超过 7 页自动折叠省略号，支持点击 ••• ±5 页快进及聚焦快速跳转框键入页码。", "Pagination::new(\"pg\", s.page, 500).show_total(\"共 500 条\").quick_jumper_label(\"跳至\", \"页\").build(&theme)", d_more),
            CodeBoxSpec::new("pg-align", "对齐方向 (Start / Center / End)", "通过 align(PaginationAlign::{Start, Center, End}) 控制分页条水平对齐方式（内置非受控翻页）。", "Pagination::new(\"pg\", 1, 50).align(PaginationAlign::Center).build(&theme)", d_align).ribbon("5.19.0"),
            CodeBoxSpec::new("pg-changer", "每页条数切换、精简窗口与自定义上下页文案", "点击 `20 条/页` 实时切换每页条数并自动计算推荐页码；下方演示 show_less_items 与 Previous / Next 文本按钮。", "Pagination::new(\"pg\", page, 200).show_size_changer(true).prev_next_text(\"Previous\", \"Next\").build(&theme)", d_changer),
            CodeBoxSpec::new("pg-simple", "简洁模式、24px 迷你尺寸与禁用态", "工具栏或紧凑表格可使用 simple(true) 键盘翻页框、ComponentSize::Small（24px）及 disabled(true)。", "Pagination::new(\"pg-s\", s.page, 50).simple(true).build(&theme)", d_simple),
        ],
        vec![
            ApiRow::new("align", "分页水平对齐方式 (5.19.0)", "PaginationAlign (Start | Center | End)", "Start"),
            ApiRow::new("page_size / show_size_changer", "每页条数与条数切换器", "usize / bool", "10 / false"),
            ApiRow::new("page_size_options", "可选每页条数列表", "Vec<usize>", "[10, 20, 50, 100]"),
            ApiRow::new("size", "分页按钮尺寸 (32px / 24px / 40px)", "ComponentSize", "Middle"),
            ApiRow::new("simple / disabled", "简洁翻页模式 / 禁用分页", "bool", "false"),
            ApiRow::new("show_total / show_quick_jumper", "总量说明文本 / 快速跳转输入框", "Option<String> / bool", "None / false"),
            ApiRow::new("hide_on_single_page / show_less_items", "单页自动隐藏 / 精简页码窗口", "bool", "false"),
            ApiRow::new("prev_next_text", "自定义上一步 / 下一步文案 (itemRender)", "(&str, &str)", "None"),
        ],
        vec![
            TokenRow::new("control_height", "标准页码按钮尺寸 (itemSize)", "f32", "32.0"),
            TokenRow::new("control_height_sm", "小号页码按钮尺寸 (itemSizeSM)", "f32", "24.0"),
            TokenRow::new("color_primary", "激活页码描边与文字颜色", "Color", "#1677FF"),
            TokenRow::new("color_bg_container", "激活页码按钮背景色 (itemActiveBg)", "Color", "#FFFFFF / #141414"),
        ],
    )
}

pub fn doc_steps(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let items = vec![
        StepItem::new("已完成").description("Token 校验通过"),
        StepItem::new("进行中").sub_title("Left 00:08").description("GPU 管线构建"),
        StepItem::new("等待部署").description("生产灰度校验"),
    ];

    // 1. Interactive Wizard Steps + Step Content Panel
    let stage_desc = match s.step {
        0 => "First-content · 正在执行设计令牌一致性检查。",
        1 => "Second-content · 正在编译原生 GPU 渲染管线并验证交互。",
        _ => "Last-content · 全部验收门禁通过，准备发布！",
    };
    let d_basic = col()
        .w_full()
        .gap(16.0)
        .child(
            Steps::new("steps-doc-main", s.step, items.clone())
                .on_change(|st: &mut GalleryState, idx, _| st.step = idx)
                .build(theme),
        )
        .child(
            el().w_full()
                .py(22.0)
                .px(16.0)
                .radius(theme.border_radius_lg)
                .fill(theme.color_fill_quaternary)
                .border(1.0, theme.color_border_secondary)
                .center()
                .child(Text::new(stage_desc).secondary().build(theme)),
        )
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new("上一步")
                        .key("steps-prev-btn")
                        .disabled(s.step == 0)
                        .on_press(|st: &mut GalleryState| st.step = st.step.saturating_sub(1))
                        .build(theme),
                )
                .child(
                    Button::new(if s.step >= 2 { "完成" } else { "下一步" })
                        .key("steps-next-btn")
                        .primary()
                        .on_press(|st: &mut GalleryState| {
                            if st.step >= 2 {
                                st.messages.success("Processing complete!");
                            } else {
                                st.step += 1;
                            }
                        })
                        .build(theme),
                ),
        );

    // 2. Custom Icon Steps (demo/icon.tsx)
    let d_icon = Steps::new(
        "steps-doc-icon",
        2,
        vec![
            StepItem::new("Login").icon(&icons::USER).status(StepStatus::Finish),
            StepItem::new("Verification").icon(&icons::SAFETY).status(StepStatus::Finish),
            StepItem::new("Pay").icon(&icons::LOADING).icon_spin(true).status(StepStatus::Process),
            StepItem::new("Done").icon(&icons::SMILE).status(StepStatus::Wait),
        ],
    )
    .build(theme);

    // 3. Title Placement Vertical + Progress Percent (demo/title-placement.tsx)
    let d_placement = Steps::new("steps-doc-vp", s.step, items.clone())
        .title_placement(StepsTitlePlacement::Vertical)
        .percent(65.0)
        .on_change(|st: &mut GalleryState, idx, _| st.step = idx)
        .build(theme);

    // 4. Panel Steps (demo/panel.tsx) + Error + Navigation Steps
    let d_panel_nav = col()
        .w_full()
        .gap(20.0)
        .child(
            Steps::new(
                "steps-doc-panel",
                s.step,
                vec![
                    StepItem::new("Step 1").sub_title("00:00").content("This is a content."),
                    StepItem::new("Step 2").content("This is a content."),
                    StepItem::new("Step 3").content("This is a content."),
                ],
            )
            .steps_style(StepsStyle::Panel)
            .on_change(|st: &mut GalleryState, idx, _| st.step = idx)
            .build(theme),
        )
        .child(
            Steps::new("steps-doc-err", 1, items.clone())
                .small(true)
                .status(StepStatus::Error)
                .build(theme),
        )
        .child(
            Steps::new("steps-doc-nav", s.step, items.clone())
                .steps_style(StepsStyle::Navigation)
                .on_change(|st: &mut GalleryState, idx, _| st.step = idx)
                .build(theme),
        );

    // 5. Dot Vertical + Inline compact steps (demo/progress-dot.tsx + inline.tsx)
    let d_dot_inline = col()
        .w_full()
        .gap(18.0)
        .child(
            Steps::new("steps-doc-dot", s.step, items.clone())
                .steps_style(StepsStyle::Dot)
                .direction(StepsDirection::Vertical)
                .clickable(true)
                .build(theme),
        )
        .child(Divider::new().size(ComponentSize::Small).text("内联步骤 (StepsStyle::Inline)").plain(true).build(theme))
        .child(
            Steps::new("steps-doc-inline", 1, vec![StepItem::new("Step 1"), StepItem::new("Step 2"), StepItem::new("Step 3")])
                .steps_style(StepsStyle::Inline)
                .clickable(true)
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new("steps-basic", "标准步骤条与交互向导", "32px 序号圆圈、完成对勾、主色进行中与零基准连接线，点击步骤或上下步按钮推进流程。", "Steps::new(\"steps\", s.step, items).on_change(|st, i, _| st.step = i).build(&theme)", d_basic),
            CodeBoxSpec::new("steps-icon", "带图标的步骤条", "通过 StepItem::icon(&icons::...) 与 icon_spin(true) 替换默认数字序号圆圈。", "StepItem::new(\"Pay\").icon(&icons::LOADING).icon_spin(true)", d_icon),
            CodeBoxSpec::new("steps-placement", "标签下方放置与进度百分比", "设置 title_placement(StepsTitlePlacement::Vertical) 将标题与描述置于图标下方，配合 percent(65.0) 展示进行中进度。", "Steps::new(\"vp\", s.step, items).title_placement(StepsTitlePlacement::Vertical).percent(65.0).build(&theme)", d_placement),
            CodeBoxSpec::new("steps-panel-nav", "面板式步骤 (Panel)、迷你错误态与导航步骤条", "展示卡片面板式步骤、Steps::status(StepStatus::Error) 迷你错误态以及 Navigation 底部指示条。", "Steps::new(\"panel\", s.step, items).steps_style(StepsStyle::Panel).build(&theme)", d_panel_nav),
            CodeBoxSpec::new("steps-dot-inline", "垂直点状与内联步骤条 (Dot / Inline)", "点状步骤条适合纵向时间流指引；Inline 内联步骤条适合嵌入列表项展示微型进度。", "Steps::new(\"inline\", 1, items).steps_style(StepsStyle::Inline).clickable(true).build(&theme)", d_dot_inline),
        ],
        vec![
            ApiRow::new("direction", "水平或垂直方向（< 576px 自动垂直）", "StepsDirection (Horizontal | Vertical)", "Horizontal"),
            ApiRow::new("steps_style", "步骤视觉形态", "StepsStyle (Default | Dot | Navigation | Panel | Inline)", "Default"),
            ApiRow::new("title_placement", "标题与描述相对图标位置", "StepsTitlePlacement (Horizontal | Vertical)", "Horizontal"),
            ApiRow::new("status / percent", "覆盖当前步骤状态 / 进行中进度百分比", "Option<StepStatus> / Option<f32>", "None"),
            ApiRow::new("small / initial / responsive", "24px 迷你尺寸 / 起始序号偏移 / 响应式折行", "bool / usize / bool", "false / 0 / true"),
            ApiRow::new("StepItem::icon / icon_spin / status", "自定义步骤图标、旋转开关、覆盖单步状态", "Option<&'static Icon> / bool / Option<StepStatus>", "None / false"),
            ApiRow::new("on_change / clickable", "受控切换回调或非受控可点击切换", "Fn / bool", "None / false"),
        ],
        vec![
            TokenRow::new("icon_size / icon_size_sm", "标准 / 迷你步骤圆形序号尺寸", "f32", "32.0 / 24.0"),
            TokenRow::new("color_primary", "进行中填充与完成连线主色", "Color", "#1677FF"),
            TokenRow::new("color_error", "错误状态图标与文字颜色", "Color", "#FF4D4F"),
        ],
    )
}

pub fn doc_tabs(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let demo_sz = TABS_SIZE_DEMO.with(|c| *c.borrow());
    let demo_pos = TABS_POS_DEMO.with(|c| *c.borrow());
    let ind_align = TABS_IND_ALIGN.with(|c| *c.borrow());
    let show_left = TABS_EXTRA_LEFT.with(|c| *c.borrow());
    let show_right = TABS_EXTRA_RIGHT.with(|c| *c.borrow());

    let pane_body = |msg: &str| {
        text(msg.to_owned()).font(theme.font_base()).color(theme.color_text_secondary)
    };

    // 1. Line Tabs + Icons + Disabled + Extra Left & Right
    let mut d_line = Tabs::new(
        "tabs-doc-line",
        s.active_tab.clone(),
        vec![
            TabPane::new("tab-1", "Tab 1", pane_body("Content of Tab Pane 1 · 线条式页签支持图标、禁用态与左右两侧附加插槽。")).icon(&icons::HOME),
            TabPane::new("tab-2", "Tab 2", pane_body("Content of Tab Pane 2 · GPU 原生切换零闪烁。")).icon(&icons::APPSTORE),
            TabPane::new("tab-3", "Disabled", pane_body("Disabled")).disabled(true),
        ],
    )
    .on_change(|st: &mut GalleryState, k, _| st.active_tab = k.to_owned());
    if show_left {
        d_line = d_line.extra_left(Button::new("Left Extra").key("tabs-extra-l").size(ComponentSize::Small).on_press(|st: &mut GalleryState| st.messages.info("点击左侧 Extra")).build(theme));
    }
    if show_right {
        d_line = d_line.extra(Button::new("Right Extra").key("tabs-doc-extra").size(ComponentSize::Small).on_press(|st: &mut GalleryState| st.messages.info("点击右侧 Extra")).build(theme));
    }
    let d_line_box = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(Checkbox::new("tabs-ex-l-cb", show_left).label("Left Extra").on_change(|_st: &mut GalleryState| TABS_EXTRA_LEFT.with(|c| { let mut b = c.borrow_mut(); *b = !*b; })).build(theme))
                .child(Checkbox::new("tabs-ex-r-cb", show_right).label("Right Extra").on_change(|_st: &mut GalleryState| TABS_EXTRA_RIGHT.with(|c| { let mut b = c.borrow_mut(); *b = !*b; })).build(theme)),
        )
        .child(d_line.build(theme));

    // 2. Centered + Custom Indicator (v5.13.0, uncontrolled!)
    let align_key = match ind_align {
        TabIndicatorAlign::Start => "start",
        TabIndicatorAlign::Center => "center",
        TabIndicatorAlign::End => "end",
    };
    let d_centered_ind = col()
        .w_full()
        .gap(12.0)
        .child(
            Segmented::new(
                "tabs-ind-seg",
                vec![
                    SegmentedOption::new("start", "start"),
                    SegmentedOption::new("center", "center"),
                    SegmentedOption::new("end", "end"),
                ],
                align_key,
            )
            .size(ComponentSize::Small)
            .on_change(|_st: &mut GalleryState, v, _| {
                let next = match v {
                    "start" => TabIndicatorAlign::Start,
                    "end" => TabIndicatorAlign::End,
                    _ => TabIndicatorAlign::Center,
                };
                TABS_IND_ALIGN.with(|c| *c.borrow_mut() = next);
            })
            .build(theme),
        )
        .child(
            Tabs::new(
                "tabs-doc-centered",
                "c1",
                vec![
                    TabPane::new("c1", "Tab One", pane_body("居中页签 + 自定义 20px 指示条 (Content 1)")),
                    TabPane::new("c2", "Tab Two Long", pane_body("自定义指示条支持 start / center / end 对齐 (Content 2)")),
                    TabPane::new("c3", "Tab Three", pane_body("内置非受控切换状态 (Content 3)")),
                ],
            )
            .centered(true)
            .indicator_size(20.0)
            .indicator_align(ind_align)
            .build(theme),
        );

    // 3. Size & Placement interactive switcher (demo/size.tsx + placement.tsx)
    let sz_key = match demo_sz {
        ComponentSize::Small => "Small",
        ComponentSize::Middle => "Middle",
        ComponentSize::Large => "Large",
    };
    let pos_key = match demo_pos {
        TabPosition::Top => "top",
        TabPosition::Bottom => "bottom",
        TabPosition::Left => "left",
        TabPosition::Right => "right",
    };
    let d_size_pos = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    RadioGroup::new("tabs-sz-rg", vec![ChoiceOption::new("Small", "Small"), ChoiceOption::new("Middle", "Middle"), ChoiceOption::new("Large", "Large")], sz_key)
                        .option_type(RadioOptionType::Button)
                        .size(ComponentSize::Small)
                        .on_change(|_st: &mut GalleryState, v, _| {
                            let next = match v {
                                "Small" => ComponentSize::Small,
                                "Large" => ComponentSize::Large,
                                _ => ComponentSize::Middle,
                            };
                            TABS_SIZE_DEMO.with(|c| *c.borrow_mut() = next);
                        })
                        .build(theme),
                )
                .child(
                    RadioGroup::new("tabs-pos-rg", vec![ChoiceOption::new("top", "top"), ChoiceOption::new("bottom", "bottom"), ChoiceOption::new("left", "left"), ChoiceOption::new("right", "right")], pos_key)
                        .option_type(RadioOptionType::Button)
                        .size(ComponentSize::Small)
                        .on_change(|_st: &mut GalleryState, v, _| {
                            let next = match v {
                                "bottom" => TabPosition::Bottom,
                                "left" => TabPosition::Left,
                                "right" => TabPosition::Right,
                                _ => TabPosition::Top,
                            };
                            TABS_POS_DEMO.with(|c| *c.borrow_mut() = next);
                        })
                        .build(theme),
                ),
        )
        .child(
            Tabs::new(
                "tabs-doc-pos",
                "p1",
                vec![
                    TabPane::new("p1", "Tab 1", pane_body("尺寸与停靠方位实时切换 · Content of Tab 1")),
                    TabPane::new("p2", "Tab 2", pane_body("支持 Top / Bottom / Left / Right 四向布局 · Content of Tab 2")),
                    TabPane::new("p3", "Tab 3", pane_body("支持 Small / Middle / Large 三档字号与高度 · Content of Tab 3")),
                ],
            )
            .size(demo_sz)
            .position(demo_pos)
            .build(theme),
        );

    // 4. Card Tabs
    let d_card = Tabs::new(
        "tabs-doc-card",
        s.active_tab.clone(),
        vec![
            TabPane::new("tab-1", "Card Tab 1", pane_body("Content of Card Tab Pane 1 · 激活卡片底边与容器背景无缝融合。")),
            TabPane::new("tab-2", "Card Tab 2", pane_body("Content of Card Tab Pane 2 · 官方 40px 高度与 8px 顶部圆角。")),
            TabPane::new("tab-3", "Disabled", pane_body("Disabled")).disabled(true),
        ],
    )
    .tabs_type(TabsType::Card)
    .on_change(|st: &mut GalleryState, k, _| st.active_tab = k.to_owned())
    .build(theme);

    // 5. EditableCard Tabs
    let active_edit_key = s
        .editable_tabs
        .iter()
        .find(|(k, _)| k == &s.card_tab)
        .map(|(k, _)| k.clone())
        .or_else(|| s.editable_tabs.first().map(|(k, _)| k.clone()))
        .unwrap_or_else(|| "et-1".into());
    let panes: Vec<TabPane> = s
        .editable_tabs
        .iter()
        .map(|(k, lbl)| TabPane::new(k.clone(), lbl.clone(), pane_body(&format!("当前活动卡片页签: {lbl} ({k}) — 支持点击右侧 + 新增与 × 关闭页签。")))).collect();
    let d_edit = Tabs::new("tabs-doc-edit", active_edit_key, panes)
        .tabs_type(TabsType::EditableCard)
        .on_change(|st: &mut GalleryState, k, _| st.card_tab = k.to_owned())
        .on_add(|st: &mut GalleryState, _| {
            let idx = st.next_tab_idx;
            st.next_tab_idx += 1;
            let k = format!("et-{idx}");
            st.editable_tabs.push((k.clone(), format!("New Tab {idx}")));
            st.card_tab = k;
        })
        .on_close(|st: &mut GalleryState, k, _| {
            if st.editable_tabs.len() > 1 {
                st.editable_tabs.retain(|(tk, _)| tk != k);
                if st.card_tab == k {
                    if let Some((first_k, _)) = st.editable_tabs.first() {
                        st.card_tab = first_k.clone();
                    }
                }
            }
        })
        .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new("tabs-line", "线条式标签页、图标与左右附加内容", "官方 32px 标签间距与底部 2px #1677FF 墨水指示条，支持前置图标、禁用项与 extra_left / extra 左右附加插槽。", "Tabs::new(\"tabs\", active, panes).extra_left(left).extra(right).build(&theme)", d_line_box),
            CodeBoxSpec::new("tabs-centered", "居中标签与自定义指示条 (centered & indicator)", "开启 centered(true) 居中排布，并通过 indicator_size(20.0) 与 indicator_align 自定义指示条长度与对齐方式。", "Tabs::new(\"c\", \"c1\", panes).centered(true).indicator_size(20.0).indicator_align(TabIndicatorAlign::Center).build(&theme)", d_centered_ind).ribbon("5.13.0"),
            CodeBoxSpec::new("tabs-size-pos", "尺寸与停靠方位 (Small/Middle/Large × Top/Bottom/Left/Right)", "实时切换页签尺寸及四向停靠位置，垂直模式自动切换 2px 侧边墨水条。", "Tabs::new(\"p\", \"p1\", panes).size(size).position(pos).build(&theme)", d_size_pos),
            CodeBoxSpec::new("tabs-card", "卡片式标签页 (Card)", "40px 高度卡片页签、8px 顶部圆角、2px 卡片间距，激活页签自动取消底边实现与面板无缝融合。", "Tabs::new(\"card-tabs\", active, panes).tabs_type(TabsType::Card).build(&theme)", d_card),
            CodeBoxSpec::new("tabs-editable", "新增和关闭卡片页签 (EditableCard)", "支持点击右侧 40×40 `+` 按钮动态创建标签页，以及点击页签内 `×` 图标关闭。", "Tabs::new(\"edit-tabs\", active, panes).tabs_type(TabsType::EditableCard).on_add(...).on_close(...).build(&theme)", d_edit),
        ],
        vec![
            ApiRow::new("tabs_type", "页签基本样式", "TabsType (Line | Card | EditableCard)", "Line"),
            ApiRow::new("position", "页签停靠方位", "TabPosition (Top | Bottom | Left | Right)", "Top"),
            ApiRow::new("size", "页签尺寸 (Small / Middle / Large)", "ComponentSize", "Middle"),
            ApiRow::new("centered / tab_bar_gutter", "是否居中展示 / 自定义页签间距", "bool / Option<f32>", "false / 32.0"),
            ApiRow::new("indicator_size / indicator_align", "自定义指示条宽度与对齐方式 (5.13.0)", "Option<f32> / TabIndicatorAlign", "None / Center"),
            ApiRow::new("extra_left / extra", "页签条左、右侧附加内容", "Option<El>", "None"),
            ApiRow::new("hide_add / add_icon / remove_icon", "隐藏新增按钮 / 自定义增删图标", "bool / &'static Icon", "false / PLUS / CLOSE"),
            ApiRow::new("on_change / on_add / on_close", "切换、新增、关闭回调（省略 on_change 自动非受控）", "Fn(&mut S, ...)", "-"),
        ],
        vec![
            TokenRow::new("tabs_ink_bar_color", "线条页签激活底部 2px 墨水条颜色", "Color", "#1677FF"),
            TokenRow::new("control_height_lg", "卡片式页签标准高度 (cardHeight)", "f32", "40.0"),
            TokenRow::new("color_fill_alter", "未激活卡片页签背景色 (cardBg)", "Color", "#FAFAFA / #1D1D1D"),
            TokenRow::new("border_radius_lg", "卡片式页签顶部圆角半径", "f32", "8.0"),
        ],
    )
}
