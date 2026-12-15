//! Data Display Part B docs submodule: `timeline`, `tree`.
//! `tooltip` and `tour` live in standalone `tooltip_doc.rs` and `tour_doc.rs`.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Debug)]
struct NavDemoState {
    tl_mode: TimelineMode,
    tl_reverse: bool,
    tree_show_line: bool,
    tree_show_icon: bool,
}

impl Default for NavDemoState {
    fn default() -> Self {
        Self {
            tl_mode: TimelineMode::Alternate,
            tl_reverse: false,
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
