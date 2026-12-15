//! Dedicated 1:1 Official Ant Design v6 docs for Navigation Part B (`tabs`).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cursor, El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct TabsLocal {
    demo_sz: ComponentSize,
    demo_pos: TabPosition,
    ind_align: TabIndicatorAlign,
    show_left: bool,
    show_right: bool,
    cust_tabs: Vec<(String, String)>,
    cust_active: String,
    cust_next: usize,
    node_order: Vec<&'static str>,
}

impl Default for TabsLocal {
    fn default() -> Self {
        Self {
            demo_sz: ComponentSize::Middle,
            demo_pos: TabPosition::Top,
            ind_align: TabIndicatorAlign::Center,
            show_left: true,
            show_right: true,
            cust_tabs: vec![
                ("ca-1".into(), "Tab 1".into()),
                ("ca-2".into(), "Tab 2".into()),
            ],
            cust_active: "ca-1".into(),
            cust_next: 3,
            node_order: vec!["n1", "n2", "n3"],
        }
    }
}

pub fn doc_tabs(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let local: TabsLocal = read_doc(cx, "state");
    let demo_sz = local.demo_sz;
    let demo_pos = local.demo_pos;
    let ind_align = local.ind_align;
    let show_left = local.show_left;
    let show_right = local.show_right;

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
        d_line = d_line.extra_left(Button::new("Left Extra").key("tabs-extra-l").size(ComponentSize::Small).on_press(|st: &mut GalleryState| st.feedback.message.info("点击左侧 Extra")).build(cx));
    }
    if show_right {
        d_line = d_line.extra(Button::new("Right Extra").key("tabs-doc-extra").size(ComponentSize::Small).on_press(|st: &mut GalleryState| st.feedback.message.info("点击右侧 Extra")).build(cx));
    }
    let d_line_box = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(Checkbox::new("tabs-ex-l-cb", show_left).label("Left Extra").on_change(|st: &mut GalleryState| mutate_doc::<TabsLocal>(st, "tabs", "state", |l| l.show_left = !l.show_left)).build(cx))
                .child(Checkbox::new("tabs-ex-r-cb", show_right).label("Right Extra").on_change(|st: &mut GalleryState| mutate_doc::<TabsLocal>(st, "tabs", "state", |l| l.show_right = !l.show_right)).build(cx)),
        )
        .child(d_line.build(cx));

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
            .on_change(|st: &mut GalleryState, v, _| {
                let next = match v {
                    "start" => TabIndicatorAlign::Start,
                    "end" => TabIndicatorAlign::End,
                    _ => TabIndicatorAlign::Center,
                };
                mutate_doc::<TabsLocal>(st, "tabs", "state", |l| l.ind_align = next);
            })
            .build(cx),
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
            .build(cx),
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
                        .on_change(|st: &mut GalleryState, v, _| {
                            let next = match v {
                                "Small" => ComponentSize::Small,
                                "Large" => ComponentSize::Large,
                                _ => ComponentSize::Middle,
                            };
                            mutate_doc::<TabsLocal>(st, "tabs", "state", |l| l.demo_sz = next);
                        })
                        .build(cx),
                )
                .child(
                    RadioGroup::new("tabs-pos-rg", vec![ChoiceOption::new("top", "top"), ChoiceOption::new("bottom", "bottom"), ChoiceOption::new("left", "left"), ChoiceOption::new("right", "right")], pos_key)
                        .option_type(RadioOptionType::Button)
                        .size(ComponentSize::Small)
                        .on_change(|st: &mut GalleryState, v, _| {
                            let next = match v {
                                "bottom" => TabPosition::Bottom,
                                "left" => TabPosition::Left,
                                "right" => TabPosition::Right,
                                _ => TabPosition::Top,
                            };
                            mutate_doc::<TabsLocal>(st, "tabs", "state", |l| l.demo_pos = next);
                        })
                        .build(cx),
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
            .build(cx),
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
    .build(cx);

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
        .build(cx);

    // 6. Custom Add Trigger (demo/custom-add-trigger.tsx)
    let cust_panes: Vec<TabPane> = local
        .cust_tabs
        .iter()
        .map(|(k, lbl)| {
            TabPane::new(
                k.clone(),
                lbl.clone(),
                pane_body(&format!("Content of {lbl} · hide_add(true) 配合外部自定义 ADD 按钮触发新增。")),
            )
        })
        .collect();
    let d_cust_add = col()
        .w_full()
        .gap(12.0)
        .child(
            row().child(
                Button::new("ADD")
                    .key("tabs-doc-cust-add-btn")
                    .on_press(|st: &mut GalleryState| {
                        mutate_doc::<TabsLocal>(st, "tabs", "state", |l| {
                            let idx = l.cust_next;
                            l.cust_next += 1;
                            let k = format!("ca-{idx}");
                            l.cust_tabs.push((k.clone(), format!("New Tab {idx}")));
                            l.cust_active = k;
                        });
                    })
                    .build(cx),
            ),
        )
        .child(
            Tabs::new("tabs-doc-cust-add", local.cust_active.clone(), cust_panes)
                .tabs_type(TabsType::EditableCard)
                .hide_add(true)
                .on_change(|st: &mut GalleryState, k, _| {
                    mutate_doc::<TabsLocal>(st, "tabs", "state", |l| l.cust_active = k.to_owned());
                })
                .on_close(|st: &mut GalleryState, k, _| {
                    mutate_doc::<TabsLocal>(st, "tabs", "state", |l| {
                        if l.cust_tabs.len() > 1 {
                            l.cust_tabs.retain(|(tk, _)| tk != k);
                            if l.cust_active == k {
                                if let Some((first, _)) = l.cust_tabs.first() {
                                    l.cust_active = first.clone();
                                }
                            }
                        }
                    });
                })
                .build(cx),
        );

    // 7. Custom Tab Bar (`demo/custom-tab-bar.tsx`)
    let d_cust_bar = Tabs::new(
        "tabs-doc-cust-bar",
        "tb1",
        vec![
            TabPane::new("tb1", "Tab 1", el().h(96.0).child(pane_body("Content of Tab Pane 1 · custom_tab_bar 支持替换或包裹默认页签栏。"))),
            TabPane::new("tb2", "Tab 2", el().h(96.0).child(pane_body("Content of Tab Pane 2 · 通过 TabsBarContext 获取 active_key 与总页签数。"))),
            TabPane::new("tb3", "Tab 3", el().h(96.0).child(pane_body("Content of Tab Pane 3 · 自定义栏内支持附加统计标签与背景表面。"))),
        ],
    )
    .custom_tab_bar(|ctx, default_bar, cx| {
        let th = cx.theme();
        row()
            .w_full()
            .items_center()
            .justify_between()
            .px(8.0)
            .radius(th.border_radius)
            .fill(th.color_fill_quaternary)
            .child(el().grow(1.0).min_w(0.0).child(default_bar))
            .child(
                Tag::new(format!("{} / {} tabs", ctx.active_key, ctx.panes.len()))
                    .preset(PresetColor::Blue)
                    .build(cx),
            )
    })
    .build(cx);

    // 8. Custom Tab Node (`demo/custom-tab-bar-node.tsx`)
    let node_panes: Vec<TabPane> = local
        .node_order
        .iter()
        .map(|&k| {
            let label = match k {
                "n1" => "Tab 1",
                "n2" => "Tab 2",
                _ => "Tab 3",
            };
            TabPane::new(
                k,
                label,
                pane_body(&format!("Content of {label} · 每个节点经 render_tab_node 包装为可重排插槽。")),
            )
        })
        .collect();
    let d_cust_node = col()
        .w_full()
        .gap(10.0)
        .child(
            row().gap(8.0).center_y().child(
                Button::new("轮换页签顺序")
                    .key("tabs-doc-node-rotate")
                    .size(ComponentSize::Small)
                    .icon(&icons::SWAP)
                    .on_press(|st: &mut GalleryState| {
                        mutate_doc::<TabsLocal>(st, "tabs", "state", |l| {
                            if !l.node_order.is_empty() {
                                l.node_order.rotate_left(1);
                            }
                        });
                    })
                    .build(cx),
            ),
        )
        .child(
            Tabs::new("tabs-doc-cust-node", "n1", node_panes)
                .render_tab_node(|_key, node, cx| {
                    let th = cx.theme();
                    row()
                        .gap(4.0)
                        .center_y()
                        .cursor(Cursor::Grab)
                        .child(AntIcon::new(&icons::MENU).size(12.0).color(th.color_text_quaternary).build(cx))
                        .child(node)
                })
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        false,
        vec![
            CodeBoxSpec::new("tabs-line", "线条式标签页、图标与左右附加内容", "官方 32px 标签间距与底部 2px #1677FF 墨水指示条，支持前置图标、禁用项与 extra_left / extra 左右附加插槽。", "Tabs::new(\"tabs\", active, panes).extra_left(left).extra(right).build(cx)", d_line_box),
            CodeBoxSpec::new("tabs-centered", "居中标签与自定义指示条 (centered & indicator)", "开启 centered(true) 居中排布，并通过 indicator_size(20.0) 与 indicator_align 自定义指示条长度与对齐方式。", "Tabs::new(\"c\", \"c1\", panes).centered(true).indicator_size(20.0).indicator_align(TabIndicatorAlign::Center).build(cx)", d_centered_ind).ribbon("5.13.0"),
            CodeBoxSpec::new("tabs-size-pos", "尺寸与停靠方位 (Small/Middle/Large × Top/Bottom/Left/Right)", "实时切换页签尺寸及四向停靠位置，垂直模式自动切换 2px 侧边墨水条。", "Tabs::new(\"p\", \"p1\", panes).size(size).position(pos).build(cx)", d_size_pos),
            CodeBoxSpec::new("tabs-card", "卡片式标签页 (Card)", "40px 高度卡片页签、8px 顶部圆角、2px 卡片间距，激活页签自动取消底边实现与面板无缝融合。", "Tabs::new(\"card-tabs\", active, panes).tabs_type(TabsType::Card).build(cx)", d_card),
            CodeBoxSpec::new("tabs-editable", "新增和关闭卡片页签 (EditableCard)", "支持点击右侧 40×40 `+` 按钮动态创建标签页，以及点击页签内 `×` 图标关闭。", "Tabs::new(\"edit-tabs\", active, panes).tabs_type(TabsType::EditableCard).on_add(...).on_close(...).build(cx)", d_edit),
            CodeBoxSpec::new("tabs-custom-add-trigger", "自定义新增页签触发器 (custom-add-trigger)", "对照官方 custom-add-trigger.tsx：通过 hide_add(true) 隐藏默认新增按钮并由外部 ADD 按钮驱动新增。", "Tabs::new(\"ca\", active, panes).tabs_type(TabsType::EditableCard).hide_add(true).build(cx)", d_cust_add),
            CodeBoxSpec::new("tabs-custom-tab-bar", "自定义页签头 (renderTabBar / custom_tab_bar)", "对照官方 custom-tab-bar.tsx：包裹或自定义渲染标签页头并读取 TabsBarContext 状态。", "Tabs::new(\"cb\", \"tb1\", panes).custom_tab_bar(|ctx, bar, cx| ...).build(cx)", d_cust_bar),
            CodeBoxSpec::new("tabs-custom-tab-bar-node", "定制页签节点插槽 (render_tab_node)", "对照官方 custom-tab-bar-node.tsx：通过 render_tab_node 定制单个页签渲染包装并结合动态顺序重排。", "Tabs::new(\"cn\", \"n1\", panes).render_tab_node(|k, node, cx| ...).build(cx)", d_cust_node),
        ],
        vec![
            ApiRow::new("tabs_type", "页签基本样式", "TabsType (Line | Card | EditableCard)", "Line"),
            ApiRow::new("position", "页签停靠方位", "TabPosition (Top | Bottom | Left | Right)", "Top"),
            ApiRow::new("size", "页签尺寸 (Small / Middle / Large)", "ComponentSize", "Middle"),
            ApiRow::new("centered / tab_bar_gutter", "是否居中展示 / 自定义页签间距", "bool / Option<f32>", "false / 32.0"),
            ApiRow::new("indicator_size / indicator_align", "自定义指示条宽度与对齐方式 (5.13.0)", "Option<f32> / TabIndicatorAlign", "None / Center"),
            ApiRow::new("extra_left / extra", "页签条左、右侧附加内容", "Option<El>", "None"),
            ApiRow::new("hide_add / add_icon_slot / remove_icon_slot", "隐藏新增按钮 / 自定义增删 Slot", "bool / Slot", "false / PLUS / CLOSE"),
            ApiRow::new("custom_tab_bar / render_tab_node", "自定义标签栏容器与单标签节点渲染钩子", "Fn(&TabsBarContext, El, &UiCtx)", "None"),
            ApiRow::new("parts", "语义化结构样式覆盖", "PartModifiers<TabsPart>", "Default"),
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
