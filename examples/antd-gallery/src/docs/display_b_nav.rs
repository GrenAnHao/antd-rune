//! Data Display Part B docs submodule: `timeline`, `tooltip`, `tour`, `tree`.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Color, El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Debug)]
struct NavDemoState {
    tl_mode: TimelineMode,
    tl_reverse: bool,
    tt_arrow: bool,
    tt_active_place: Option<Placement>,
    tt_active_color: Option<String>,
    tour2_open: bool,
    tour2_step: usize,
    tour2_variant: u8, // 0 = placement, 1 = non-modal, 2 = custom mask + primary
    tree_show_line: bool,
    tree_show_icon: bool,
}

impl Default for NavDemoState {
    fn default() -> Self {
        Self {
            tl_mode: TimelineMode::Alternate,
            tl_reverse: false,
            tt_arrow: true,
            tt_active_place: None,
            tt_active_color: None,
            tour2_open: false,
            tour2_step: 0,
            tour2_variant: 0,
            tree_show_line: true,
            tree_show_icon: true,
        }
    }
}

fn read_n(cx: &UiCtx) -> NavDemoState {
    read_doc(cx, "state")
}

fn mutate_n(g: &mut GalleryState, slug: &str, f: impl FnOnce(&mut NavDemoState)) {
    mutate_doc::<NavDemoState>(g, slug, "state", f);
}

fn labeled_switch(sw: El, label: &str, theme: &AntTheme) -> El {
    row()
        .gap(6.0)
        .center_y()
        .child(sw)
        .child(text(label).font(theme.font_sm()).color(theme.color_text_secondary))
}

pub fn doc_timeline(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = read_n(cx);
    let mode_key = match st.tl_mode {
        TimelineMode::Left => "left",
        TimelineMode::Alternate => "alternate",
        TimelineMode::Right => "right",
    };

    let d_color = Timeline::new(vec![
        TimelineItem::new("Create a services site 2026-12-01").color(TimelineColor::Green),
        TimelineItem::new("Solve initial network problems 2026-12-05").color(TimelineColor::Green),
        TimelineItem::new("Network anomaly recorded & auto-recovered").color(TimelineColor::Red),
        TimelineItem::new("Technical testing & linear-sRGB verification").color(TimelineColor::Blue),
        TimelineItem::new("Archived legacy snapshot").color(TimelineColor::Gray),
        TimelineItem::new("Custom brand milestone").color(TimelineColor::Custom(PresetColor::Purple.seed())),
    ])
    .key("tl-doc-main")
    .build(cx);

    let d_alternate = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "tl-mode-seg",
                vec![
                    SegmentedOption::new("left", "Left"),
                    SegmentedOption::new("alternate", "Alternate"),
                    SegmentedOption::new("right", "Right"),
                ],
                mode_key,
            )
            .size(ComponentSize::Small)
            .on_change(|g: &mut GalleryState, v, _| {
                mutate_n(g, "timeline", |d| {
                    d.tl_mode = match v {
                        "left" => TimelineMode::Left,
                        "right" => TimelineMode::Right,
                        _ => TimelineMode::Alternate,
                    };
                });
            })
            .build(cx),
        )
        .child(
            Timeline::new(vec![
                TimelineItem::new("Create a services site 2026-12-01").label("09:00").color(TimelineColor::Green),
                TimelineItem::new("Solve initial network problems").label("11:30").color(TimelineColor::Blue),
                TimelineItem::new("Sed ut perspiciatis unde omnis iste natus error sit voluptatem.")
                    .label("14:15")
                    .dot(AntIcon::new(&icons::CLOCK_CIRCLE).size(14.0).color(theme.error.base).build(cx)),
                TimelineItem::new("Network problems being solved").label("16:40").color(TimelineColor::Green),
            ])
            .key("tl-doc-alt")
            .mode(st.tl_mode)
            .build(cx),
        );

    let d_pending = col()
        .gap(12.0)
        .child(
            Timeline::new(vec![
                TimelineItem::new("Create a services site 2026-12-01").color(TimelineColor::Green),
                TimelineItem::new("Solve initial network problems 2026-12-05").color(TimelineColor::Blue),
                TimelineItem::new("Scheduled canary rollout check")
                    .dot(AntIcon::new(&icons::CLOCK_CIRCLE).size(14.0).color(theme.error.base).build(cx)),
            ])
            .key("tl-doc-pending")
            .pending("Recording deployment telemetry...")
            .reverse(st.tl_reverse)
            .build(cx),
        )
        .child(
            Button::new(if st.tl_reverse { "恢复正序" } else { "Toggle Reverse" })
                .key("tl-rev-btn")
                .primary()
                .size(ComponentSize::Small)
                .on_press(|g: &mut GalleryState| mutate_n(g, "timeline", |d| d.tl_reverse = !d.tl_reverse))
                .build(cx),
        );

    let d_label = Timeline::new(vec![
        TimelineItem::new("Create a services").label("2026-12-01 09:00").color(TimelineColor::Green),
        TimelineItem::new("Solve initial network problems").label("2026-12-05 11:30").color(TimelineColor::Blue),
        TimelineItem::new("Technical testing").label("2026-12-08 14:15").color(TimelineColor::Blue),
        TimelineItem::new("Network problems being solved").label("2026-12-12 16:40").color(TimelineColor::Red),
    ])
    .key("tl-doc-label")
    .label_column(true)
    .build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("tl-color", "圆圈语义颜色与自定义节点色", "10px 描边空心圆点（2px 语义环）居中于 2px 连续连接竖轨，支持 Green / Blue / Red / Gray 与 Custom。", "Timeline::new(items).build(&theme)", d_color),
            CodeBoxSpec::new("tl-alternate", "交替展现与轴线方向 (Left / Alternate / Right)", "切换顶部模式实时体验左侧、左右交替与右置时间轴排版。", "Timeline::new(items).mode(TimelineMode::Alternate).build(&theme)", d_alternate),
            CodeBoxSpec::new("tl-pending", "末尾幽灵加载节点 (pending) 与倒序 (reverse)", "支持自定义图标节点、GPU 旋转加载尾节点及点击按钮倒序排列。", "Timeline::new(items).pending(\"Recording...\").reverse(rev).build(&theme)", d_pending),
            CodeBoxSpec::new("tl-label", "左侧独立时间刻度列 (label_column)", "开启 .label_column(true) 将时间戳标签独立对齐于时间轴左侧列。", "Timeline::new(items).label_column(true).build(&theme)", d_label),
        ],
        vec![
            ApiRow::new("mode", "内容相对轴线位置（Left | Alternate | Right）", "TimelineMode", "Left"),
            ApiRow::new("pending / reverse", "末尾幽灵进行中节点文案 / 节点倒序排序", "Option<String> / bool", "None / false"),
            ApiRow::new("label_column", "Left 模式下启用独立左列显示时间戳标签", "bool", "false"),
            ApiRow::new("TimelineItem::color / label / dot", "节点颜色、时间标签与自定义图标节点", "TimelineColor / String / El", "Blue / None"),
        ],
        vec![
            TokenRow::new("tailColor / tailWidth", "时间轴连续竖轨颜色与宽度", "Color / f32", "colorSplit / 2.0"),
            TokenRow::new("dotSize / dotBorderWidth", "节点圆圈直径与描边环宽", "f32", "10.0 / 2.0"),
            TokenRow::new("itemPaddingBottom", "时间项默认底部间距", "f32", "20.0"),
        ],
    )
}

pub fn doc_tooltip(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = read_n(cx);

    let top_bar = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Tooltip::new(
                "tt-doc-main",
                "prompt text · 深色高对比气泡提示，超出 250px 自动换行并精确对齐 8×8 箭头",
                Button::new(if s.tooltip_open { "隐藏 Tooltip" } else { "点击显示 Tooltip" })
                    .key("tt-doc-btn")
                    .primary()
                    .on_press(|g: &mut GalleryState| g.tooltip_open = !g.tooltip_open)
                    .build(cx),
            )
            .arrow(st.tt_arrow)
            .open(s.tooltip_open)
            .on_close(|g: &mut GalleryState, _| g.tooltip_open = false)
            .build(cx),
        )
        .child(labeled_switch(
            Switch::new("tt-arr-sw", st.tt_arrow)
                .label("显示箭头 (arrow)")
                .on_change(|g: &mut GalleryState| mutate_n(g, "tooltip", |d| d.tt_arrow = !d.tt_arrow))
                .build(cx),
            "显示箭头 (arrow)",
            theme,
        ));

    let pl_btn = |key: &str, lbl: &str, pl: Placement| {
        let is_open = st.tt_active_place == Some(pl);
        let btn = Button::new(lbl)
            .key(format!("tt-pl-btn-{key}"))
            .size(ComponentSize::Small)
            .on_press(move |g: &mut GalleryState| {
                mutate_n(g, "tooltip", |d| {
                    d.tt_active_place = if d.tt_active_place == Some(pl) { None } else { Some(pl) };
                });
            })
            .build(cx)
            .w(76.0);
        Tooltip::new(format!("tt-pl-{key}"), format!("prompt text ({pl:?})"), btn)
            .placement(pl)
            .arrow(st.tt_arrow)
            .open(is_open)
            .on_close(|g: &mut GalleryState, _| mutate_n(g, "tooltip", |d| d.tt_active_place = None))
            .build(cx)
    };

    let d_basic = col()
        .gap(14.0)
        .child(top_bar)
        .child(
            col()
                .w_full()
                .items_center()
                .gap(8.0)
                .child(
                    row()
                        .gap(8.0)
                        .child(pl_btn("tl", "TL", Placement::TopLeft))
                        .child(pl_btn("top", "Top", Placement::Top))
                        .child(pl_btn("tr", "TR", Placement::TopRight)),
                )
                .child(
                    row()
                        .w(360.0)
                        .justify_between()
                        .child(
                            col()
                                .gap(8.0)
                                .child(pl_btn("lt", "LT", Placement::LeftTop))
                                .child(pl_btn("left", "Left", Placement::Left))
                                .child(pl_btn("lb", "LB", Placement::LeftBottom)),
                        )
                        .child(
                            col()
                                .gap(8.0)
                                .child(pl_btn("rt", "RT", Placement::RightTop))
                                .child(pl_btn("right", "Right", Placement::Right))
                                .child(pl_btn("rb", "RB", Placement::RightBottom)),
                        ),
                )
                .child(
                    row()
                        .gap(8.0)
                        .child(pl_btn("bl", "BL", Placement::BottomLeft))
                        .child(pl_btn("bot", "Bottom", Placement::Bottom))
                        .child(pl_btn("br", "BR", Placement::BottomRight)),
                ),
        );

    let colors: &[(&str, Color)] = &[
        ("pink", PresetColor::Pink.seed()),
        ("red", PresetColor::Red.seed()),
        ("orange", PresetColor::Orange.seed()),
        ("cyan", PresetColor::Cyan.seed()),
        ("green", PresetColor::Green.seed()),
        ("blue", PresetColor::Blue.seed()),
        ("purple", PresetColor::Purple.seed()),
        ("geekblue", PresetColor::Geekblue.seed()),
        ("#2db7f5", hex(0x2DB7F5)),
        ("#87d068", hex(0x87D068)),
    ];
    let mut color_row = row().flex_wrap().gap(8.0).center_y();
    for &(name, col_val) in colors {
        let is_open = st.tt_active_color.as_deref() == Some(name);
        let key_name = name.trim_start_matches('#');
        let nm = name.to_owned();
        let btn = Button::new(name)
            .key(format!("tt-clr-btn-{key_name}"))
            .size(ComponentSize::Small)
            .on_press(move |g: &mut GalleryState| {
                mutate_n(g, "tooltip", |d| {
                    d.tt_active_color = if d.tt_active_color.as_deref() == Some(nm.as_str()) {
                        None
                    } else {
                        Some(nm.clone())
                    };
                });
            })
            .build(cx);
        color_row = color_row.child(
            Tooltip::new(format!("tt-clr-{key_name}"), format!("prompt text · {name}"), btn)
                .color(col_val)
                .arrow(st.tt_arrow)
                .open(is_open)
                .on_close(|g: &mut GalleryState, _| mutate_n(g, "tooltip", |d| d.tt_active_color = None))
                .build(cx),
        );
    }

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("tt-basic", "基本提示、箭头开关与 12 方位锚定", "支持原生悬停提示与点击展示高对比 GPU 气泡（.anchored_fit 自动防裁切、Escape 关闭）。", "Tooltip::new(\"tt\", \"prompt text\", trigger).placement(Placement::Top).open(open).build(&theme, &mut layer)", d_basic),
            CodeBoxSpec::new("tt-colorful", "多彩文字提示 (color)", "点击预设或自定义色按钮预览多彩 Tooltip，前景色按相对亮度自动适配高对比文字。", "Tooltip::new(\"tt-c\", \"prompt text\", trigger).color(PresetColor::Cyan.seed()).open(true).build(&theme, &mut layer)", color_row),
        ],
        vec![
            ApiRow::new("title", "提示文字（超过 250px 自动折行）", "impl Into<String>", "-"),
            ApiRow::new("placement", "12 个弹出方位与对应箭头定位", "Placement", "Top"),
            ApiRow::new("color / arrow", "自定义背景色 / 是否显示旋转箭头", "Option<Color> / bool", "colorBgSpotlight / true"),
            ApiRow::new("open / click_toggle", "受控可见性或非受控点击切换模式", "Option<bool> / bool", "None / false"),
        ],
        vec![
            TokenRow::new("color_bg_spotlight", "Tooltip 深色气泡底色", "Color", "rgba(0,0,0,0.85) / #424242"),
            TokenRow::new("maxWidth", "文字提示最大宽度", "f32", "250.0"),
            TokenRow::new("border_radius", "气泡圆角与 6px 8px 内边距", "f32", "6.0"),
        ],
    )
}

pub fn doc_tour(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = read_n(cx);

    let d_basic = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Button::new("Begin Tour 开始漫游引导")
                .key("tour-doc-start")
                .primary()
                .on_press(|g: &mut GalleryState| {
                    g.tour_open = true;
                    g.tour_step = 0;
                    mutate_n(g, "tour", |d| d.tour2_open = false);
                })
                .build(cx),
        )
        .child(Button::new("Upload").key("tour-doc-up").icon(&icons::UPLOAD).build(cx))
        .child(Button::new("Save").key("tour-doc-save").build(cx))
        .child(Button::icon_only(&icons::ELLIPSIS).key("tour-doc-more").build(cx));

    let tour_cover = col()
        .w_full()
        .h(92.0)
        .linear_gradient(0.7, &[(0.0, theme.primary.base), (1.0, PresetColor::Cyan.seed())])
        .center()
        .gap(4.0)
        .child(AntIcon::new(&icons::ROCKET).size(24.0).color(Color::WHITE).build(cx))
        .child(text("Ant Design v6 Onboarding").font(theme.font_strong()).color(Color::WHITE));

    Tour::new(
        "tour-doc-overlay",
        s.tour_open,
        s.tour_step,
        vec![
            TourStep::new("1. 上传资源文件", "将你的构建产物或设计规范配置拖拽至此处，卡片宽度严格限定 320px 自动换行。")
                .target("tour-doc-up")
                .placement(Placement::BottomLeft)
                .cover(tour_cover),
            TourStep::new("2. 保存更改", "保存所有修改并即时同步到 GPU 渲染树，支持 Previous / Next 与 Escape 快捷退出。")
                .target("tour-doc-save")
                .placement(Placement::Top),
            TourStep::new("3. 更多操作", "随时展开更多操作或按 Escape 结束引导并归还焦点。")
                .target("tour-doc-more")
                .placement(Placement::Right),
        ],
    )
    .focus_return("tour-doc-start")
    .on_step(|g: &mut GalleryState, step, _| g.tour_step = step)
    .on_close(|g: &mut GalleryState, _| g.tour_open = false)
    .build(cx);

    let d_variants = row()
        .flex_wrap()
        .gap(10.0)
        .center_y()
        .child(
            Button::new("非模态引导 (mask=false)")
                .key("tour-doc-nonmodal")
                .on_press(|g: &mut GalleryState| {
                    g.tour_open = false;
                    mutate_n(g, "tour", |d| {
                        d.tour2_variant = 1;
                        d.tour2_step = 0;
                        d.tour2_open = true;
                    });
                })
                .build(cx),
        )
        .child(
            Button::new("自定义紫色遮罩 + Primary")
                .key("tour-doc-primary")
                .primary()
                .on_press(|g: &mut GalleryState| {
                    g.tour_open = false;
                    mutate_n(g, "tour", |d| {
                        d.tour2_variant = 2;
                        d.tour2_step = 0;
                        d.tour2_open = true;
                    });
                })
                .build(cx),
        )
        .child(
            Button::new("方位演示 (Top / Right / Center)")
                .key("tour-doc-place")
                .on_press(|g: &mut GalleryState| {
                    g.tour_open = false;
                    mutate_n(g, "tour", |d| {
                        d.tour2_variant = 0;
                        d.tour2_step = 0;
                        d.tour2_open = true;
                    });
                })
                .build(cx),
        );

    let (t2_mask, t2_color, t2_type, t2_steps) = match st.tour2_variant {
        1 => (
            false,
            None,
            TourType::Default,
            vec![
                TourStep::new("非模态引导 Step 1", "mask(false) 不显示全局暗色遮罩，用户可同时浏览页面其他内容。").target("tour-doc-nonmodal").placement(Placement::Top),
                TourStep::new("非模态引导 Step 2", "点击 Finish 或按 Escape 随时关闭。").target("tour-doc-primary").placement(Placement::Bottom),
            ],
        ),
        2 => (
            true,
            Some(rgba(40, 0, 255, 0.35)),
            TourType::Primary,
            vec![
                TourStep::new("Primary 品牌卡片 + 紫蓝遮罩", "TourType::Primary 展示品牌主色卡片，mask_color 自定义半透明遮罩色彩。").target("tour-doc-primary").placement(Placement::Top),
                TourStep::new("单步关闭遮罩 (step.mask(false))", "单一步骤可独立覆盖遮罩开关。").target("tour-doc-place").placement(Placement::Bottom).mask(false),
            ],
        ),
        _ => (
            true,
            None,
            TourType::Default,
            vec![
                TourStep::new("Top 锚定", "placement(Placement::Top) 将引导卡与箭头定位于目标正上方。").target("tour-doc-place").placement(Placement::Top),
                TourStep::new("Right 锚定", "placement(Placement::Right) 定位于目标右侧。").target("tour-doc-nonmodal").placement(Placement::Right),
                TourStep::new("居中无目标步骤", "不设置 target 时引导卡片自动在屏幕居中展示。"),
            ],
        ),
    };
    let mut t2 = Tour::new("tour-doc-var", st.tour2_open, st.tour2_step, t2_steps)
        .mask(t2_mask)
        .tour_type(t2_type)
        .on_step(|g: &mut GalleryState, step, _| mutate_n(g, "tour", |d| d.tour2_step = step))
        .on_close(|g: &mut GalleryState, _| mutate_n(g, "tour", |d| d.tour2_open = false));
    if let Some(mc) = t2_color {
        t2 = t2.mask_color(mc);
    }
    t2.build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("tour-basic", "基本漫游引导（封面图 / 多方位 / Escape）", "点击 Begin Tour 依次锚定 Upload / Save / More，支持封面 banner、指示点进度与焦点归还。", "Tour::new(\"tour\", s.open, s.step, steps).focus_return(\"start\").on_step(...).on_close(...).build(&theme, &mut layer)", d_basic),
            CodeBoxSpec::new("tour-variants", "非模态、自定义遮罩色、Primary 与方位控制", "点击三个按钮分别启动无遮罩非模态引导、紫色遮罩+Primary 卡片以及 Top/Right/居中方位演示。", "Tour::new(\"tour\", open, step, steps).mask(false).tour_type(TourType::Primary).build(&theme, &mut layer)", d_variants),
        ],
        vec![
            ApiRow::new("TourStep::target / placement / cover", "目标元素 key、锚定方位与步骤封面", "Option<String> / Placement / El", "None / BottomLeft"),
            ApiRow::new("mask / mask_color", "是否开启遮罩（false 为非模态）及遮罩颜色", "bool / Option<Color>", "true / colorBgMask"),
            ApiRow::new("tour_type", "卡片风格（Default 中性 | Primary 主色）", "TourType", "Default"),
            ApiRow::new("focus_return / on_step / on_close", "关闭归还焦点、切换步骤与完成/Escape 回调", "String / Fn", "-"),
        ],
        vec![
            TokenRow::new("border_radius_lg", "引导卡片圆角（定宽 320px）", "f32", "8.0"),
            TokenRow::new("closeBtnSize", "关闭按钮槽位尺寸", "f32", "22.0"),
            TokenRow::new("box_shadow_secondary", "引导卡片抬升阴影", "[Shadow; 3]", "0 6px 16px rgba(0,0,0,0.08)"),
        ],
    )
}

pub fn doc_tree(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = read_n(cx);
    let nodes = || {
        vec![TreeNode::new("0-0", "parent 1").icon(&icons::FOLDER_OPEN).children(vec![
            TreeNode::new("0-0-0", "parent 1-0").children(vec![
                TreeNode::new("0-0-0-0", "leaf · SeedToken").icon(&icons::FILE_TEXT),
                TreeNode::new("0-0-0-1", "leaf · MapToken (disableCheckbox)").icon(&icons::FILE_TEXT).disable_checkbox(true),
            ]),
            TreeNode::new("0-0-1", "parent 1-1").children(vec![
                TreeNode::new("0-0-1-0", "leaf · AliasToken").icon(&icons::FILE_TEXT),
            ]),
        ])]
    };

    let d_checkable = Tree::new("tree-doc-main", nodes())
        .expanded(s.tree_expanded.clone())
        .selected(s.tree_selected.clone().unwrap_or_default())
        .checked(s.tree_checked.clone())
        .checkable(true)
        .on_expand(|g: &mut GalleryState, k, _| {
            if let Some(p) = g.tree_expanded.iter().position(|x| x == k) {
                g.tree_expanded.remove(p);
            } else {
                g.tree_expanded.push(k.to_owned());
            }
        })
        .on_select(|g: &mut GalleryState, k, _| g.tree_selected = Some(k.to_owned()))
        .on_check(|g: &mut GalleryState, k, _| {
            let n = vec![TreeNode::new("0-0", "parent 1").children(vec![
                TreeNode::new("0-0-0", "parent 1-0").children(vec![TreeNode::new("0-0-0-0", "leaf"), TreeNode::new("0-0-0-1", "leaf")]),
                TreeNode::new("0-0-1", "parent 1-1").children(vec![TreeNode::new("0-0-1-0", "leaf")]),
            ])];
            antd_rune::toggle_tree_node_checked(&n, k, &mut g.tree_checked);
        })
        .build(cx);

    let dir_nodes = vec![TreeNode::new("dir-root", "crates").children(vec![
        TreeNode::new("dir-antd", "antd-rune").children(vec![
            TreeNode::new("dir-tree", "tree.rs"),
            TreeNode::new("dir-table", "table.rs"),
            TreeNode::new("dir-lock", "readonly.rs").disabled(true),
        ]),
        TreeNode::new("dir-gal", "antd-gallery").children(vec![
            TreeNode::new("dir-main", "main.rs"),
        ]),
    ])];
    let d_dir = Tree::new("tree-doc-dir", dir_nodes)
        .directory(true)
        .expanded(vec!["dir-root".into(), "dir-antd".into()])
        .selected("dir-tree")
        .build(cx);

    let line_nodes = vec![TreeNode::new("ln-0", "parent 1").icon(&icons::SMILE).children(vec![
        TreeNode::new("ln-0-0", "parent 1-0").icon(&icons::CROWN).children(vec![
            TreeNode::new("ln-0-0-0", "leaf 1-0-0").icon(&icons::FILE_TEXT),
            TreeNode::new("ln-0-0-1", "leaf 1-0-1").icon(&icons::FILE_TEXT),
        ]),
        TreeNode::new("ln-0-1", "parent 1-1").icon(&icons::FOLDER).children(vec![
            TreeNode::new("ln-0-1-0", "leaf 1-1-0").icon(&icons::FILE_TEXT),
        ]),
    ])];
    let d_line = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(14.0)
                .center_y()
                .child(labeled_switch(Switch::new("tree-line-sw", st.tree_show_line).label("showLine").on_change(|g: &mut GalleryState| mutate_n(g, "tree", |d| d.tree_show_line = !d.tree_show_line)).build(cx), "showLine", theme))
                .child(labeled_switch(Switch::new("tree-icon-sw", st.tree_show_icon).label("showIcon").on_change(|g: &mut GalleryState| mutate_n(g, "tree", |d| d.tree_show_icon = !d.tree_show_icon)).build(cx), "showIcon", theme)),
        )
        .child(
            Tree::new("tree-doc-line", line_nodes)
                .show_line(st.tree_show_line)
                .show_icon(st.tree_show_icon)
                .block_node(false)
                .expanded(vec!["ln-0".into(), "ln-0-0".into(), "ln-0-1".into()])
                .selected("ln-0-0-0")
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("tree-checkable", "受控展开与父子三态级联勾选", "24px 层级缩进与 CARET 展开箭头，勾选父节点级联全选/半选，支持单节点 disable_checkbox。", "Tree::new(\"tree\", nodes).checkable(true).expanded(s.exp.clone()).checked(s.chk.clone()).on_check(...).build(&theme)", d_checkable),
            CodeBoxSpec::new("tree-directory", "目录树模式 (DirectoryTree)", "开启 .directory(true) 自动渲染文件夹/文件图标并整行主色高亮，省略回调时内置完整非受控展开与点选。", "Tree::new(\"dir\", nodes).directory(true).expanded(exp).selected(\"dir-tree\").build(&theme)", d_dir),
            CodeBoxSpec::new("tree-line", "连接线模式 (show_line) 与自定义图标", "切换 showLine / showIcon 实时展示树形连接引导线、± 切换框与自定义节点图标。", "Tree::new(\"line\", nodes).show_line(true).show_icon(true).build(&theme)", d_line),
        ],
        vec![
            ApiRow::new("checkable / directory", "启用三态级联复选框 / 目录树整行高亮模式", "bool", "false"),
            ApiRow::new("show_line / show_icon / block_node", "显示层级连接线 / 显示节点图标 / 节点占据整行", "bool", "false / true / true"),
            ApiRow::new("switcher_icon", "自定义展开/折叠切换图标", "Option<&'static Icon>", "CARET_DOWN/RIGHT"),
            ApiRow::new("TreeNode::disabled / disable_checkbox", "禁用节点或仅禁用该节点复选框", "bool", "false"),
            ApiRow::new("toggle_tree_node_checked", "官方父子联动勾选状态辅助函数", "fn(&[TreeNode], &str, &mut Vec<String>)", "-"),
        ],
        vec![
            TokenRow::new("indentSize / switcherSize", "每级缩进与展开箭头槽宽", "f32", "24.0"),
            TokenRow::new("nodeHoverBg / nodeSelectedBg", "节点悬停与选中高亮底色", "Color", "colorFillTertiary / primary.bg"),
            TokenRow::new("directoryNodeSelectedBg", "目录树选中整行背景色", "Color", "colorPrimary"),
        ],
    )
}
