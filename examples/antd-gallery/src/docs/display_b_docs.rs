//! Dedicated doc pages for Data Display Part B (`popover`, `qrcode`, `segmented`, `statistic`, `table`, `tag`, `timeline`, `tooltip`, `tour`, `tree`).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

pub fn render(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    match meta.slug {
        "popover" => doc_popover(meta, s, theme, layer),
        "qrcode" => doc_qrcode(meta, s, theme),
        "segmented" => doc_segmented(meta, s, theme),
        "statistic" => doc_statistic(meta, s, theme),
        "table" => doc_table(meta, s, theme),
        "tag" => doc_tag(meta, s, theme),
        "timeline" => doc_timeline(meta, s, theme),
        "tooltip" => doc_tooltip(meta, s, theme, layer),
        "tour" => doc_tour(meta, s, theme, layer),
        _ => doc_tree(meta, s, theme),
    }
}

fn doc_popover(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let sel_tint = theme.primary.base.alpha(0.22);
    let content = col()
        .w_full()
        .gap(8.0)
        .child(
            text("支持多行自动折行与文本选择复制，定宽卡片确保内容永远不会溢出底部内边距。")
                .w_full()
                .font(theme.font_base())
                .color(theme.color_text)
                .selectable(true)
                .selection_color(sel_tint)
                .wrap(),
        )
        .child(
            row().w_full().justify_end().child(
                Button::new("Close")
                    .key("pop-doc-inner-close")
                    .size(ComponentSize::Small)
                    .link_btn()
                    .on_press(|st: &mut GalleryState| st.popover_open = false)
                    .build(theme),
            ),
        );
    let demo = row()
        .gap(12.0)
        .center_y()
        .child(
            Popover::new(
                "pop-doc-main",
                Button::new("Click me 弹出气泡卡片")
                    .key("pop-doc-btn")
                    .primary()
                    .on_press(|st: &mut GalleryState| st.popover_open = !st.popover_open)
                    .build(theme),
                content,
            )
            .title("Title · 气泡卡片标题")
            .width(256.0)
            .open(s.popover_open)
            .on_close(|st: &mut GalleryState, _| st.popover_open = false)
            .build(theme, layer),
        )
        .child(Text::new("点击按钮打开气泡卡片，支持点击遮罩外部或按 Escape 键收起").secondary().build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("pop-basic", "基本气泡卡片与折行防溢出", "触发器通过 .w_fit().h_fit() 紧贴按钮零偏移，卡片带 8×8 45° 旋转箭头、过渡动效、可选中文本与 Escape 关闭。", "Popover::new(\"pop\", trigger, content).title(\"Title\").width(256.0).open(s.open).on_close(...).build(&theme, &mut layer)", demo)],
        vec![
            ApiRow::new("title", "卡片头部粗体标题（支持文本选择）", "impl Into<String>", "None"),
            ApiRow::new("width", "气泡卡片定宽（最小 177px 防折行溢出）", "f32", "240.0"),
            ApiRow::new("placement", "12 种气泡锚定位置与箭头对齐", "Placement", "Top"),
            ApiRow::new("open / on_close", "显式控制浮层可见性与外部/Escape 关闭回调", "bool / Fn", "false"),
        ],
        vec![
            TokenRow::new("color_bg_elevated", "气泡卡片浮层底色", "Color", "#FFFFFF / #1F1F1F"),
            TokenRow::new("border_radius_lg", "气泡卡片圆角", "f32", "8.0"),
            TokenRow::new("box_shadow_secondary", "三层浮层投影", "[Shadow; 3]", "0 6px 16px rgba(0,0,0,0.08)"),
        ],
    )
}

fn doc_qrcode(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let status_key = match s.qr_status {
        QrStatus::Active => "Active",
        QrStatus::Expired => "Expired",
        QrStatus::Loading => "Loading",
        QrStatus::Scanned => "Scanned",
    };

    let demo = col()
        .gap(16.0)
        .child(
            Segmented::new(
                "qr-status-seg",
                vec![
                    SegmentedOption::new("Active", "Active"),
                    SegmentedOption::new("Expired", "Expired"),
                    SegmentedOption::new("Loading", "Loading"),
                    SegmentedOption::new("Scanned", "Scanned"),
                ],
                status_key,
            )
            .on_change(|st: &mut GalleryState, v, _| {
                st.qr_status = match v {
                    "Expired" => QrStatus::Expired,
                    "Loading" => QrStatus::Loading,
                    "Scanned" => QrStatus::Scanned,
                    _ => QrStatus::Active,
                };
            })
            .build(theme),
        )
        .child(
            row()
                .flex_wrap()
                .gap(20.0)
                .center_y()
                .child(
                    QrCode::new("qr-doc-1", "https://ant-design.antgroup.com/")
                        .size(160.0)
                        .status(s.qr_status)
                        .on_refresh(|st: &mut GalleryState| {
                            st.qr_status = QrStatus::Active;
                            st.messages.success("二维码已刷新");
                        })
                        .build(theme),
                )
                .child(QrCode::new("qr-doc-brand", "https://github.com/anomalyco/rune").size(160.0).color(theme.primary.base).build(theme))
                .child(QrCode::new("qr-doc-borderless", "https://ant.design").size(136.0).bordered(false).build(theme)),
        );

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("qr-status", "静区容器、状态遮罩与自定义配色", "标准 12px 静区白底圆角容器，支持切换 Active / Expired（含刷新按钮）/ Loading（Spin 动效）/ Scanned（绿勾）以及无边框模式。", "QrCode::new(\"qr\", \"https://ant.design\").size(160.0).status(s.qr_status).on_refresh(...).build(&theme)", demo)],
        vec![
            ApiRow::new("status", "二维码遮罩状态", "QrStatus (Active | Expired | Loading | Scanned)", "Active"),
            ApiRow::new("bordered", "是否显示 12px 静区内边距与 1px 描边", "bool", "true"),
            ApiRow::new("color / bg_color", "码点颜色与画布底色", "Option<Color>", "rgba(0,0,0,0.88) / #FFFFFF"),
            ApiRow::new("on_refresh", "Expired 状态点击 Refresh 的回调", "Fn(&mut S)", "None"),
        ],
        vec![
            TokenRow::new("padding_sm", "二维码静区内边距", "f32", "12.0"),
            TokenRow::new("border_radius_lg", "二维码外框圆角", "f32", "8.0"),
            TokenRow::new("color_border_secondary", "外框 1px 描边色", "Color", "#F0F0F0 / #303030"),
        ],
    )
}

fn doc_segmented(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "seg-doc-1",
                vec![
                    SegmentedOption::new("Daily", "Daily"),
                    SegmentedOption::new("Weekly", "Weekly"),
                    SegmentedOption::new("Monthly", "Monthly"),
                    SegmentedOption::new("Yearly", "Yearly").disabled(true),
                ],
                s.segmented_val.clone(),
            )
            .on_change(|st: &mut GalleryState, v, _| st.segmented_val = v.to_owned())
            .build(theme),
        )
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    Segmented::new("seg-doc-sm", vec![SegmentedOption::new("Daily", "Small"), SegmentedOption::new("Weekly", "Option")], s.segmented_val.clone())
                        .size(ComponentSize::Small)
                        .on_change(|st: &mut GalleryState, v, _| st.segmented_val = v.to_owned())
                        .build(theme),
                )
                .child(
                    Segmented::new("seg-doc-lg", vec![SegmentedOption::new("Daily", "Large"), SegmentedOption::new("Weekly", "Option")], s.segmented_val.clone())
                        .size(ComponentSize::Large)
                        .on_change(|st: &mut GalleryState, v, _| st.segmented_val = v.to_owned())
                        .build(theme),
                ),
        );

    let d2 = Segmented::new(
        "seg-doc-ic",
        vec![
            SegmentedOption::new("Daily", "List").icon(&icons::TABLE_ICON),
            SegmentedOption::new("Weekly", "Kanban").icon(&icons::APPSTORE),
            SegmentedOption::new("Monthly", "Timeline").icon(&icons::CLOCK_CIRCLE),
        ],
        s.segmented_val.clone(),
    )
    .block(true)
    .on_change(|st: &mut GalleryState, v, _| st.segmented_val = v.to_owned())
    .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("seg-basic", "基本、禁用项与三种尺寸 (Small / Middle / Large)", "轨道采用 colorFillTertiary 底色与 2px 内边距，激活滑块呈 colorBgElevated 抬升态，Small 尺寸自动切换 4px 轨道圆角。", "Segmented::new(\"seg\", options, s.val.clone()).size(ComponentSize::Small).on_change(...).build(&theme)", d1),
            CodeBoxSpec::new("seg-block-icon", "图标与 Block 撑满父容器", "开启 .block(true) 等分父容器宽度并自动截断溢出文本，鼠标点击不残留焦点外框（.keyboard_focus_only()）。", "Segmented::new(\"seg-b\", options, s.val.clone()).block(true).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("block", "将宽度撑满父容器并均分选项", "bool", "false"),
            ApiRow::new("size", "尺寸规格（Small 4px / Middle 6px / Large 8px 圆角）", "ComponentSize", "Middle"),
            ApiRow::new("SegmentedOption::disabled", "禁用单个分段项", "bool", "false"),
        ],
        vec![
            TokenRow::new("color_fill_tertiary", "分段轨道背景色", "Color", "rgba(0,0,0,0.04) / rgba(255,255,255,0.08)"),
            TokenRow::new("color_bg_elevated", "激活滑块背景色", "Color", "#FFFFFF / #1F1F1F"),
            TokenRow::new("box_shadow_tertiary", "激活滑块轻微投影", "[Shadow; 3]", "0 1px 2px rgba(0,0,0,0.05)"),
        ],
    )
}

fn doc_statistic(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let demo = Row::new()
        .gutter(16.0, 16.0)
        .col(Col::new(8, Statistic::new("Active Users", "112,893").prefix(&icons::TEAM).build(theme)))
        .col(Col::new(8, Statistic::new("Feedback Growth", "11.28").prefix(&icons::ARROW_UP).suffix("%").value_color(theme.success.base).build(theme)))
        .col(Col::new(8, Countdown::new("Release Countdown", 93_845).build(theme)))
        .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("stat-basic", "统计数值、涨跌语义色与倒计时", "结合栅格展示核心指标、前置图标、后缀单位及 Countdown 倒计时格式化。", "Statistic::new(\"Active Users\", \"112,893\").prefix(&icons::TEAM).build(&theme)\nCountdown::new(\"Countdown\", 93_845).build(&theme)", demo)],
        vec![
            ApiRow::new("prefix / suffix", "前置矢量图标与后缀文本", "&'static Icon / String", "None"),
            ApiRow::new("value_color", "自定义数值着色", "Option<Color>", "colorText"),
        ],
        vec![TokenRow::new("content_font_size", "统计数值大字号", "f32", "24.0")],
    )
}

#[derive(Clone)]
struct UserRow {
    id: &'static str,
    name: &'static str,
    age: u32,
    address: &'static str,
    tag: &'static str,
}

fn doc_table(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let mut rows = vec![
        UserRow { id: "row-1", name: "John Brown", age: 32, address: "New York No. 1 Lake Park", tag: "DEVELOPER" },
        UserRow { id: "row-2", name: "Jim Green", age: 42, address: "London No. 1 Lake Park", tag: "ARCHITECT" },
        UserRow { id: "row-3", name: "Joe Black", age: 28, address: "Sydney No. 1 Lake Park", tag: "DESIGNER" },
        UserRow { id: "row-4", name: "Alice Zhang", age: 30, address: "Hangzhou West Lake Campus", tag: "MAINTAINER" },
    ];
    if let Some((col_k, order)) = s.table_sort {
        rows.sort_by(|a, b| {
            let cmp = match col_k {
                "name" => a.name.cmp(b.name),
                "age" => a.age.cmp(&b.age),
                _ => a.address.cmp(b.address),
            };
            match order {
                SortOrder::Ascend => cmp,
                SortOrder::Descend => cmp.reverse(),
            }
        });
    }
    let all_ids: Vec<&'static str> = vec!["row-1", "row-2", "row-3", "row-4"];

    let tbl = col()
        .gap(12.0)
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(
                    Switch::new("tbl-bdr-sw", s.table_bordered)
                        .checked_children("Bordered")
                        .unchecked_children("Default")
                        .label("切换表格外网格线")
                        .on_change(|st: &mut GalleryState| st.table_bordered = !st.table_bordered)
                        .build(theme),
                )
                .child(Text::new(format!("已勾选 {} / 4 行", s.table_selected.len())).secondary().build(theme)),
        )
        .child(
            Table::new(
                "tbl-doc-main",
                vec![
                    TableColumn::custom("name", "Name", ColumnWidth::Fixed(140.0), |r: &UserRow, _, th| Link::new(r.name).build(th)).sortable(true),
                    TableColumn::text("age", "Age", ColumnWidth::Fixed(90.0), |r: &UserRow| r.age.to_string()).sortable(true),
                    TableColumn::text("address", "Address", ColumnWidth::Flex(1.5), |r: &UserRow| r.address.into()).sortable(true),
                    TableColumn::custom("tag", "Tags", ColumnWidth::Fixed(130.0), |r: &UserRow, _, th| Tag::new(r.tag).preset(PresetColor::Geekblue).build(th)),
                ],
                &rows,
                |r| r.id.into(),
            )
            .bordered(s.table_bordered)
            .sort_opt(s.table_sort)
            .row_selection(&s.table_selected)
            .pagination(s.table_page, 4, 24)
            .on_sort(|st: &mut GalleryState, col_k, _| {
                st.table_sort = match st.table_sort {
                    Some((k, SortOrder::Ascend)) if k == col_k => Some((k, SortOrder::Descend)),
                    Some((k, SortOrder::Descend)) if k == col_k => None,
                    _ => Some((match col_k { "name" => "name", "age" => "age", _ => "address" }, SortOrder::Ascend)),
                };
            })
            .on_toggle_row(|st: &mut GalleryState, id, _| {
                if let Some(p) = st.table_selected.iter().position(|x| x == id) {
                    st.table_selected.remove(p);
                } else {
                    st.table_selected.push(id.to_owned());
                }
            })
            .on_toggle_all(move |st: &mut GalleryState, _| {
                if st.table_selected.len() == all_ids.len() {
                    st.table_selected.clear();
                } else {
                    st.table_selected = all_ids.iter().map(|s| (*s).to_owned()).collect();
                }
            })
            .on_page_change(|st: &mut GalleryState, p, _| st.table_page = p)
            .build(theme),
        );

    let compact_and_empty = Row::new()
        .gutter(16.0, 16.0)
        .col(Col::new(
            12,
            Table::new(
                "tbl-doc-sm",
                vec![
                    TableColumn::text("name", "Name (Small)", ColumnWidth::Flex(1.0), |r: &UserRow| r.name.into()),
                    TableColumn::text("age", "Age", ColumnWidth::Fixed(72.0), |r: &UserRow| r.age.to_string()),
                ],
                &rows[..2],
                |r| r.id.into(),
            )
            .size(ComponentSize::Small)
            .bordered(true)
            .build(theme),
        ))
        .col(Col::new(
            12,
            Table::new(
                "tbl-doc-empty",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &UserRow| r.name.into()),
                    TableColumn::text("tag", "Role", ColumnWidth::Fixed(100.0), |r: &UserRow| r.tag.into()),
                ],
                &[] as &[UserRow],
                |r| r.id.into(),
            )
            .size(ComponentSize::Small)
            .build(theme),
        ))
        .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new("tbl-full", "列排序、全选复选框与分页表格", "点击表头列进行三态排序（Ascend -> Descend -> None），支持跨单元格鼠标拖选复制、16px 列头分隔短竖线、排序列微灰底色与 16px 分页顶距。", "Table::new(\"tbl\", columns, &rows, |r| r.id.into()).row_selection(&s.selected).on_sort(...).pagination(s.page, 4, 24).build(&theme)", tbl),
            CodeBoxSpec::new("tbl-size-empty", "紧凑尺寸 (Small 8px) 与空数据态", "支持 Small (8px) / Middle (12px) / Large (16px) 三档单元格纵间距，空数据时自动渲染居中简约 Empty 占位图。", "Table::new(\"tbl-sm\", cols, &rows, |r| r.id.into()).size(ComponentSize::Small).bordered(true).build(&theme)", compact_and_empty),
        ],
        vec![
            ApiRow::new("size", "单元格密度（Small 8px / Middle 12px / Large 16px）", "ComponentSize", "Middle"),
            ApiRow::new("bordered", "是否展示列纵边框线", "bool", "false"),
            ApiRow::new("row_selection / on_toggle_all", "行多选键集合与表头全选回调", "&[String] / Fn", "None"),
            ApiRow::new("sort_opt / on_sort", "当前排序列与点击表头排序回调", "Option<(&str, SortOrder)>", "None"),
            ApiRow::new("pagination", "内联底部分页器 (current, page_size, total)", "(usize, usize, usize)", "None"),
        ],
        vec![
            TokenRow::new("table_header_bg", "表头与排序列背景色", "Color", "#FAFAFA / #1D1D1D"),
            TokenRow::new("table_row_hover_bg", "表格行悬停背景色", "Color", "#FAFAFA / #1D1D1D"),
            TokenRow::new("primary.bg / primary.bg_hover", "勾选行高亮与悬停色", "Color", "#E6F4FF / #BAE0FF"),
        ],
    )
}

fn doc_tag(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let presets = row().flex_wrap().gap(8.0).children(
        [
            PresetColor::Magenta, PresetColor::Red, PresetColor::Volcano, PresetColor::Orange,
            PresetColor::Gold, PresetColor::Lime, PresetColor::Green, PresetColor::Cyan,
            PresetColor::Blue, PresetColor::Geekblue, PresetColor::Purple,
        ]
        .into_iter()
        .map(|p| Tag::new(format!("{p:?}").to_ascii_lowercase()).preset(p).build(theme)),
    );

    let d2 = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .children(s.dynamic_tags.iter().cloned().enumerate().map(|(i, lbl)| {
                    let rm_lbl = lbl.clone();
                    Tag::new(lbl)
                        .key(format!("dyn-tag-{i}"))
                        .preset(PresetColor::Blue)
                        .on_close(move |st: &mut GalleryState, _| st.dynamic_tags.retain(|x| x != &rm_lbl))
                        .build(theme)
                }))
                .child(
                    Button::new("+ New Tag")
                        .key("tag-add-btn")
                        .size(ComponentSize::Small)
                        .dashed()
                        .on_press(|st: &mut GalleryState| {
                            let n = st.dynamic_tags.len() + 1;
                            st.dynamic_tags.push(format!("Tag {n}"));
                        })
                        .build(theme),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(text("Categories:").font(theme.font_sm()).color(theme.color_text_secondary))
                .children(["Movies", "Books", "Music", "Sports"].into_iter().map(|cat| {
                    let chk = s.tag_selected.iter().any(|x| x == cat);
                    let c_str = cat.to_owned();
                    CheckableTag::new(format!("doc-ctag-{cat}"), cat, chk)
                        .on_change(move |st: &mut GalleryState| {
                            if let Some(p) = st.tag_selected.iter().position(|x| x == &c_str) {
                                st.tag_selected.remove(p);
                            } else {
                                st.tag_selected.push(c_str.clone());
                            }
                        })
                        .build(theme)
                })),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("tag-presets", "多彩预设标签 (11+ Preset Colors)", "内置浅底描边与实心填充两种预设色彩方案，在亮/暗主题下自动适配对比度。", "Tag::new(\"blue\").preset(PresetColor::Blue).build(&theme)", presets),
            CodeBoxSpec::new("tag-checkable", "动态增删与可选择标签 (CheckableTag)", "支持点击 `×` 移除标签以及类似复选框的多维筛选切换。", "CheckableTag::new(\"movies\", \"Movies\", checked).on_change(...).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("color / preset", "语义状态或 13 种预设色", "TagColor / PresetColor", "Default"),
            ApiRow::new("bordered / solid", "是否带描边 / 是否实心深色填充", "bool", "true / false"),
        ],
        vec![TokenRow::new("default_bg", "默认中性标签背景色", "Color", "rgba(0,0,0,0.02)")],
    )
}

fn doc_timeline(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = Timeline::new(vec![
        TimelineItem::new("Create a services site 2026-12-01").label("09:00").color(TimelineColor::Green),
        TimelineItem::new("Solve initial network problems 2026-12-05").label("11:30").color(TimelineColor::Green),
        TimelineItem::new("Technical testing & linear-sRGB verification").label("14:15").color(TimelineColor::Blue),
        TimelineItem::new("Network anomaly recorded & auto-recovered").label("16:40").color(TimelineColor::Red),
    ])
    .key("tl-doc-main")
    .build(theme);

    let d2 = Timeline::new(vec![
        TimelineItem::new("Build workspace artifacts & verify zero warnings").color(TimelineColor::Green),
        TimelineItem::new("Scheduled canary rollout check")
            .dot(AntIcon::new(&icons::CLOCK_CIRCLE).size(14.0).color(theme.error.base).build(theme)),
    ])
    .key("tl-doc-pending")
    .pending("Recording deployment telemetry...")
    .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("tl-color", "圆圈颜色、连续轨道与时间戳标签", "10px 描边空心圆点（2px 语义环）严格居中于 2px 连续连接竖轨，所有标签与描述文本均支持鼠标拖选复制。", "Timeline::new(items).build(&theme)", d1),
            CodeBoxSpec::new("tl-pending", "自定义图标节点与末尾加载态 (pending)", "支持为单个节点指定自定义图标圆点，并通过 .pending(...) 在末尾展示 GPU 旋转加载指示器。", "Timeline::new(items).pending(\"Recording...\").build(&theme)", d2),
        ],
        vec![
            ApiRow::new("TimelineItem::color", "节点圆圈语义色", "TimelineColor (Blue | Green | Red | Gray)", "Blue"),
            ApiRow::new("TimelineItem::label / dot", "时间刻度标签与自定义图标节点", "Option<String> / Option<El>", "None"),
            ApiRow::new("Timeline::pending", "末尾幽灵进行中节点文案", "impl Into<String>", "None"),
        ],
        vec![
            TokenRow::new("tailColor / tailWidth", "时间轴连续竖轨颜色与宽度", "Color / f32", "colorSplit / 2.0"),
            TokenRow::new("dotSize / dotBorderWidth", "节点圆圈直径与描边环宽", "f32", "10.0 / 2.0"),
            TokenRow::new("itemPaddingBottom", "时间项默认底部间距", "f32", "20.0"),
        ],
    )
}

fn doc_tooltip(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let demo = row()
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
                    .on_press(|st: &mut GalleryState| st.tooltip_open = !st.tooltip_open)
                    .build(theme),
            )
            .open(s.tooltip_open)
            .build(theme, layer),
        )
        .child(Tooltip::new("tt-doc-top", "Top placement prompt", Button::new("Top (Hover)").key("tt-p-top").build(theme)).placement(Placement::Top).build(theme, layer))
        .child(Tooltip::new("tt-doc-right", "Right placement prompt", Button::new("Right (Hover)").key("tt-p-right").build(theme)).placement(Placement::Right).build(theme, layer))
        .child(Tooltip::new("tt-doc-bot", "Bottom placement prompt", Button::new("Bottom (Hover)").key("tt-p-bot").build(theme)).placement(Placement::Bottom).build(theme, layer));

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("tt-basic", "基本文字提示、自动折行与多方位锚定", "使用 colorBgSpotlight (#000000D9) 承载简短提示，最大宽度 250px，亮色半透明气泡箭头严格裁切在外部避免内部叠色发黑。", "Tooltip::new(\"tt\", \"prompt text\", trigger).placement(Placement::Top).open(s.tooltip_open).build(&theme, &mut layer)", demo)],
        vec![
            ApiRow::new("title", "提示文字（超过 250px 自动折行）", "impl Into<String>", "-"),
            ApiRow::new("placement", "12 个弹出方位与对应箭头定位", "Placement", "Top"),
            ApiRow::new("open", "显式控制浮层气泡可见性", "bool", "false"),
        ],
        vec![
            TokenRow::new("color_bg_spotlight", "Tooltip 深色气泡底色", "Color", "rgba(0,0,0,0.85) / #424242"),
            TokenRow::new("maxWidth", "文字提示最大宽度", "f32", "250.0"),
            TokenRow::new("border_radius", "气泡圆角与 6px 8px 内边距", "f32", "6.0"),
        ],
    )
}

fn doc_tour(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let demo = row()
        .gap(12.0)
        .center_y()
        .child(
            Button::new("Begin Tour 开始漫游引导")
                .key("tour-doc-start")
                .primary()
                .on_press(|st: &mut GalleryState| {
                    st.tour_open = true;
                    st.tour_step = 0;
                })
                .build(theme),
        )
        .child(Button::new("Upload").key("tour-doc-up").icon(&icons::UPLOAD).build(theme))
        .child(Button::new("Save").key("tour-doc-save").build(theme));

    Tour::new(
        "tour-doc-overlay",
        s.tour_open,
        s.tour_step,
        vec![
            TourStep::new("1. 上传资源文件", "将你的构建产物或设计规范配置拖拽至此处，卡片宽度严格限定 320px 自动换行。").target("tour-doc-up"),
            TourStep::new("2. 保存更改", "保存所有修改并即时同步到 GPU 渲染树，支持 Previous / Next 与 Escape 快捷退出。").target("tour-doc-save"),
            TourStep::new("3. 顶部主题控制栏", "随时在导航栏切换亮/暗算法、紧凑模式和品牌种子色。").target("gal-theme-bar"),
        ],
    )
    .on_step(|st: &mut GalleryState, step, _| st.tour_step = step)
    .on_close(|st: &mut GalleryState, _| st.tour_open = false)
    .build(theme, layer);

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("tour-basic", "三步漫游式功能引导", "点击 Begin Tour 依次锚定高亮页面目标按钮，底部左侧展示指示点与 `1 / N` 进度，右侧对齐 Previous / Next / Finish。", "Tour::new(\"tour\", s.tour_open, s.tour_step, steps).on_step(...).on_close(...).build(&theme, &mut layer)", demo)],
        vec![
            ApiRow::new("TourStep::target", "需要锚定指向的目标元素 key", "impl Into<String>", "-"),
            ApiRow::new("on_step / on_close", "切换步骤与关闭/完成引导回调（支持 Escape）", "Fn(&mut S, ...)", "-"),
        ],
        vec![
            TokenRow::new("border_radius_lg", "引导卡片圆角（定宽 320px）", "f32", "8.0"),
            TokenRow::new("box_shadow_secondary", "引导卡片抬升阴影", "[Shadow; 3]", "0 6px 16px rgba(0,0,0,0.08)"),
        ],
    )
}

fn doc_tree(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let nodes = || {
        vec![TreeNode::new("0-0", "parent 1").icon(&icons::FOLDER_OPEN).children(vec![
            TreeNode::new("0-0-0", "parent 1-0").children(vec![
                TreeNode::new("0-0-0-0", "leaf · SeedToken").icon(&icons::FILE_TEXT),
                TreeNode::new("0-0-0-1", "leaf · MapToken").icon(&icons::FILE_TEXT),
            ]),
            TreeNode::new("0-0-1", "parent 1-1").children(vec![TreeNode::new("0-0-1-0", "leaf · AliasToken").icon(&icons::FILE_TEXT)]),
        ])]
    };

    let d1 = Tree::new("tree-doc-main", nodes())
        .expanded(s.tree_expanded.clone())
        .selected(s.tree_selected.clone().unwrap_or_default())
        .checked(s.tree_checked.clone())
        .checkable(true)
        .on_expand(|st: &mut GalleryState, k, _| {
            if let Some(p) = st.tree_expanded.iter().position(|x| x == k) {
                st.tree_expanded.remove(p);
            } else {
                st.tree_expanded.push(k.to_owned());
            }
        })
        .on_select(|st: &mut GalleryState, k, _| st.tree_selected = Some(k.to_owned()))
        .on_check(|st: &mut GalleryState, k, _| {
            let n = vec![TreeNode::new("0-0", "parent 1").children(vec![
                TreeNode::new("0-0-0", "parent 1-0").children(vec![TreeNode::new("0-0-0-0", "leaf"), TreeNode::new("0-0-0-1", "leaf")]),
                TreeNode::new("0-0-1", "parent 1-1").children(vec![TreeNode::new("0-0-1-0", "leaf")]),
            ])];
            antd_rune::toggle_tree_node_checked(&n, k, &mut st.tree_checked);
        })
        .build(theme);

    let dir_nodes = vec![TreeNode::new("dir-root", "crates").children(vec![
        TreeNode::new("dir-antd", "antd-rune").children(vec![
            TreeNode::new("dir-tree", "tree.rs"),
            TreeNode::new("dir-lock", "readonly.rs").disabled(true),
        ]),
    ])];
    let d2 = Tree::new("tree-doc-dir", dir_nodes)
        .directory(true)
        .expanded(vec!["dir-root".into(), "dir-antd".into()])
        .selected("dir-tree")
        .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("tree-checkable", "受控展开与父子三态级联勾选", "24px 层级缩进与 12px CARET 展开箭头，勾选父节点级联全选，部分选中时自动显示半选方块，支持 .keyboard_focus_only()。", "Tree::new(\"tree\", nodes).checkable(true).expanded(s.exp.clone()).checked(s.chk.clone()).on_check(...).build(&theme)", d1),
            CodeBoxSpec::new("tree-directory", "目录树模式 (DirectoryTree)", "开启 .directory(true) 自动渲染文件夹/文件图标并以主色整行高亮当前选中节点，支持节点禁用态。", "Tree::new(\"dir\", nodes).directory(true).expanded(exp).selected(\"dir-tree\").build(&theme)", d2),
        ],
        vec![
            ApiRow::new("checkable / directory", "启用三态级联复选框 / 目录树整行高亮模式", "bool", "false"),
            ApiRow::new("TreeNode::disabled", "禁用单个树节点选择与勾选", "bool", "false"),
            ApiRow::new("toggle_tree_node_checked", "官方父子联动勾选状态辅助函数", "fn(&[TreeNode], &str, &mut Vec<String>)", "-"),
        ],
        vec![
            TokenRow::new("indentSize / switcherSize", "每级缩进与展开箭头槽宽", "f32", "24.0"),
            TokenRow::new("nodeHoverBg", "节点行悬停底色", "Color", "colorFillTertiary"),
            TokenRow::new("nodeSelectedBg", "选中树节点高亮底色与文字色", "Color", "primary.bg / primary.base"),
        ],
    )
}
