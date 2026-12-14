//! Data Display Part B docs submodule: `statistic`, `table`, `tag`.

use std::cell::RefCell;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

#[derive(Clone, Debug)]
struct TableTagDemoState {
    stat_loading: bool,
    countdown_secs: u64,
    tbl_demo_size: ComponentSize,
    tbl_demo_loading: bool,
    tag_variant: TagVariant,
}

impl Default for TableTagDemoState {
    fn default() -> Self {
        Self {
            stat_loading: false,
            countdown_secs: 93_845,
            tbl_demo_size: ComponentSize::Small,
            tbl_demo_loading: false,
            tag_variant: TagVariant::Outlined,
        }
    }
}

thread_local! {
    static TABLE_TAG_DEMO: RefCell<TableTagDemoState> = RefCell::new(TableTagDemoState::default());
}

fn read_tt() -> TableTagDemoState {
    TABLE_TAG_DEMO.with(|s| s.borrow().clone())
}

fn mutate_tt(f: impl FnOnce(&mut TableTagDemoState)) {
    TABLE_TAG_DEMO.with(|s| f(&mut s.borrow_mut()));
}

fn labeled_switch(sw: El, label: &str, theme: &AntTheme) -> El {
    row()
        .gap(6.0)
        .center_y()
        .child(sw)
        .child(text(label).font(theme.font_sm()).color(theme.color_text_secondary))
}

pub fn doc_statistic(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let st = read_tt();

    let d_basic = col()
        .gap(14.0)
        .child(labeled_switch(
            Switch::new("stat-ld-sw", st.stat_loading)
                .label("切换加载骨架态 (loading)")
                .on_change(|_: &mut GalleryState| mutate_tt(|d| d.stat_loading = !d.stat_loading))
                .build(theme),
            "加载骨架态 (loading)",
            theme,
        ))
        .child(
            Row::new()
                .gutter(16.0, 16.0)
                .col(Col::new(8, Statistic::number("Active Users", 112_893.0, 0).loading(st.stat_loading).build(theme)))
                .col(Col::new(8, Statistic::number("Account Balance (CNY)", 112_893.56, 2).prefix_text("¥").loading(st.stat_loading).build(theme)))
                .col(Col::new(8, Statistic::new("Feedback", "1,128").prefix(&icons::LIKE).suffix("/ 2,000").loading(st.stat_loading).build(theme)))
                .build(theme),
        );

    let d_card = el()
        .w_full()
        .padding(16.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_layout)
        .child(
            Row::new()
                .gutter(16.0, 16.0)
                .col(Col::new(
                    12,
                    Card::new()
                        .key("stat-card-up")
                        .variant(Variant::Borderless)
                        .child(
                            Statistic::number("Active", 11.28, 2)
                                .prefix(&icons::ARROW_UP)
                                .suffix("%")
                                .value_color(hex(0x3F8600))
                                .build(theme),
                        )
                        .build(theme),
                ))
                .col(Col::new(
                    12,
                    Card::new()
                        .key("stat-card-dn")
                        .variant(Variant::Borderless)
                        .child(
                            Statistic::number("Idle", 9.30, 2)
                                .prefix(&icons::ARROW_DOWN)
                                .suffix("%")
                                .value_color(hex(0xCF1322))
                                .build(theme),
                        )
                        .build(theme),
                ))
                .build(theme),
        );

    let d_countdown = col()
        .gap(14.0)
        .child(
            Row::new()
                .gutter(16.0, 16.0)
                .col(Col::new(12, Countdown::new("Countdown (HH:MM:SS)", st.countdown_secs % 86_400).prefix(&icons::CLOCK_CIRCLE).build(theme)))
                .col(Col::new(12, Countdown::new("Day Level (D 天 HH 时 mm 分 ss 秒)", st.countdown_secs).day_format(true).build(theme)))
                .build(theme),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(
                    Button::new("+1 小时")
                        .key("stat-cd-add")
                        .size(ComponentSize::Small)
                        .on_press(|_: &mut GalleryState| mutate_tt(|d| d.countdown_secs += 3600))
                        .build(theme),
                )
                .child(
                    Button::new("-10 分钟")
                        .key("stat-cd-sub")
                        .size(ComponentSize::Small)
                        .on_press(|_: &mut GalleryState| mutate_tt(|d| d.countdown_secs = d.countdown_secs.saturating_sub(600)))
                        .build(theme),
                )
                .child(
                    Button::new("重置")
                        .key("stat-cd-rst")
                        .size(ComponentSize::Small)
                        .on_press(|_: &mut GalleryState| mutate_tt(|d| d.countdown_secs = 93_845))
                        .build(theme),
                ),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("stat-basic", "基本数值、千分位精度、前后缀与骨架态", "内置 Statistic::number 千分位与小数精度格式化，支持前置图标/文本、后缀单位及 loading 骨架。", "Statistic::number(\"Balance\", 112893.56, 2).prefix_text(\"¥\").build(&theme)", d_basic),
            CodeBoxSpec::new("stat-card", "在卡片中使用（涨跌趋势色）", "在灰底布局上组合无边框卡片展示正负增长趋势图标与语义色。", "Statistic::number(\"Active\", 11.28, 2).prefix(&icons::ARROW_UP).suffix(\"%\").value_color(hex(0x3F8600)).build(&theme)", d_card),
            CodeBoxSpec::new("stat-countdown", "倒计时 (Countdown) 与日级格式化", "支持标准 HH:MM:SS 与 day_format 中文日时分秒格式，点击按钮实时步进预览。", "Countdown::new(\"Day Level\", secs).day_format(true).build(&theme)", d_countdown),
        ],
        vec![
            ApiRow::new("Statistic::number(title, val, precision)", "自动千分位与小数位格式化构造函数", "(String, f64, usize)", "-"),
            ApiRow::new("prefix / prefix_text / suffix", "前置图标、前置货币文本与后缀单位", "&'static Icon / String", "None"),
            ApiRow::new("value_color / loading", "自定义数值着色 / 骨架加载态", "Option<Color> / bool", "colorText / false"),
            ApiRow::new("Countdown::day_format", "启用中文 D 天 HH 时 mm 分 ss 秒 格式", "bool", "false"),
        ],
        vec![
            TokenRow::new("titleFontSize", "统计标题字号", "f32", "14.0"),
            TokenRow::new("contentFontSize", "统计数值大字号", "f32", "24.0"),
        ],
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

pub fn doc_table(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let st = read_tt();
    let mut rows = vec![
        UserRow { id: "row-1", name: "John Brown", age: 32, address: "New York No. 1 Lake Park, New York No. 1 Lake Park", tag: "DEVELOPER" },
        UserRow { id: "row-2", name: "Jim Green", age: 42, address: "London No. 1 Lake Park, London No. 2 Lake Park", tag: "ARCHITECT" },
        UserRow { id: "row-3", name: "Joe Black", age: 28, address: "Sydney No. 1 Lake Park, Sydney Harbour", tag: "DESIGNER" },
        UserRow { id: "row-4", name: "Alice Zhang", age: 30, address: "Hangzhou West Lake Campus, Building 9", tag: "MAINTAINER" },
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

    let scr = theme.screens();
    let name_w = if scr.xs { ColumnWidth::Flex(1.2) } else { ColumnWidth::Fixed(140.0) };
    let age_w = ColumnWidth::Fixed(if scr.xs { 82.0 } else { 90.0 });
    let tag_w = ColumnWidth::Fixed(if scr.xs { 126.0 } else { 130.0 });

    let tbl_main = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(labeled_switch(
                    Switch::new("tbl-bdr-sw", s.table_bordered)
                        .checked_children("Bordered")
                        .unchecked_children("Default")
                        .label("外网格线")
                        .on_change(|g: &mut GalleryState| g.table_bordered = !g.table_bordered)
                        .build(theme),
                    "外网格线",
                    theme,
                ))
                .child(labeled_switch(
                    Switch::new("tbl-ld-sw", st.tbl_demo_loading)
                        .label("Loading")
                        .on_change(|_: &mut GalleryState| mutate_tt(|d| d.tbl_demo_loading = !d.tbl_demo_loading))
                        .build(theme),
                    "Loading",
                    theme,
                ))
                .child(Text::new(format!("已勾选 {} / 4 行", s.table_selected.len())).secondary().build(theme)),
        )
        .child(
            Table::new(
                "tbl-doc-main",
                vec![
                    TableColumn::custom("name", "Name", name_w, |r: &UserRow, _, th| Link::new(r.name).build(th)).sortable(true),
                    TableColumn::text("age", "Age", age_w, |r: &UserRow| r.age.to_string()).sortable(true),
                    TableColumn::ellipsis_text("address", "Address (Ellipsis)", ColumnWidth::Flex(1.5), |r: &UserRow| r.address.into())
                        .sortable(true)
                        .responsive([Breakpoint::Sm]),
                    TableColumn::custom("tag", "Tags", tag_w, |r: &UserRow, _, th| Tag::new(r.tag).preset(PresetColor::Geekblue).build(th)),
                ],
                &rows,
                |r| r.id.into(),
            )
            .bordered(s.table_bordered)
            .loading(st.tbl_demo_loading)
            .scroll_x(if scr.sm { 560.0 } else { 360.0 })
            .sort_opt(s.table_sort)
            .row_selection(&s.table_selected)
            .pagination(s.table_page, 4, 24)
            .on_sort(|g: &mut GalleryState, col_k, _| {
                g.table_sort = match g.table_sort {
                    Some((k, SortOrder::Ascend)) if k == col_k => Some((k, SortOrder::Descend)),
                    Some((k, SortOrder::Descend)) if k == col_k => None,
                    _ => Some((match col_k { "name" => "name", "age" => "age", _ => "address" }, SortOrder::Ascend)),
                };
            })
            .on_toggle_row(|g: &mut GalleryState, id, _| {
                if let Some(p) = g.table_selected.iter().position(|x| x == id) {
                    g.table_selected.remove(p);
                } else {
                    g.table_selected.push(id.to_owned());
                }
            })
            .on_toggle_all(move |g: &mut GalleryState, _| {
                if g.table_selected.len() == all_ids.len() {
                    g.table_selected.clear();
                } else {
                    g.table_selected = all_ids.iter().map(|x| (*x).to_owned()).collect();
                }
            })
            .on_page_change(|g: &mut GalleryState, p, _| g.table_page = p)
            .build(theme),
        );

    let sz_key = match st.tbl_demo_size {
        ComponentSize::Small => "small",
        ComponentSize::Middle => "middle",
        ComponentSize::Large => "large",
    };
    let d_size_empty = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "tbl-sz-seg",
                vec![
                    SegmentedOption::new("large", "Large (16px)"),
                    SegmentedOption::new("middle", "Middle (12px)"),
                    SegmentedOption::new("small", "Small (8px)"),
                ],
                sz_key,
            )
            .on_change(|_: &mut GalleryState, v, _| {
                mutate_tt(|d| {
                    d.tbl_demo_size = match v {
                        "large" => ComponentSize::Large,
                        "middle" => ComponentSize::Middle,
                        _ => ComponentSize::Small,
                    };
                });
            })
            .build(theme),
        )
        .child(
            Row::new()
                .gutter(16.0, 16.0)
                .col(Col::new(
                    24,
                    Table::new(
                        "tbl-doc-sm",
                        vec![
                            TableColumn::text("name", "Name", ColumnWidth::Fixed(110.0), |r: &UserRow| r.name.into()),
                            TableColumn::ellipsis_text("addr", "Long Address (Ellipsis)", ColumnWidth::Flex(1.0), |r: &UserRow| r.address.into()),
                            TableColumn::text("age", "Age", ColumnWidth::Fixed(64.0), |r: &UserRow| r.age.to_string()),
                        ],
                        &rows[..3],
                        |r| r.id.into(),
                    )
                    .size(st.tbl_demo_size)
                    .bordered(true)
                    .scroll_x(340.0)
                    .title(text("Header · 带边框标题栏").font(theme.font_strong()).color(theme.color_text))
                    .summary(text("Summary · 平均年龄 34.0 岁").font(theme.font_sm()).color(theme.color_text_secondary))
                    .footer(text("Footer · 共 3 条展示数据").font(theme.font_sm()).color(theme.color_text_tertiary))
                    .build(theme),
                ).lg(13))
                .col(Col::new(
                    24,
                    Table::new(
                        "tbl-doc-empty",
                        vec![
                            TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &UserRow| r.name.into()),
                            TableColumn::text("tag", "Role", ColumnWidth::Fixed(100.0), |r: &UserRow| r.tag.into()),
                        ],
                        &[] as &[UserRow],
                        |r| r.id.into(),
                    )
                    .size(st.tbl_demo_size)
                    .title(text("Empty Data Table").font(theme.font_strong()).color(theme.color_text))
                    .build(theme),
                ).lg(11))
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new("tbl-full", "列排序、行多选、响应式列与分页表格", "点击表头进行三态排序（Ascend -> Descend -> None），支持全选/半选复选框、长文本 ellipsis 省略提示、narrow 视口 responsive 列隐藏与 scroll_x 横向滚动、边框/加载切换与分页。", "Table::new(\"tbl\", columns, &rows, |r| r.id.into()).scroll_x(560.0).row_selection(&s.selected).on_sort(...).pagination(s.page, 4, 24).build(&theme)", tbl_main),
            CodeBoxSpec::new("tbl-size-empty", "三种密度 (Large / Middle / Small)、标题页脚总结栏与空数据态", "切换顶部尺寸实时预览单元格间距，左侧演示 bordered + title + summary + footer，右侧展示空数据 Empty 占位。", "Table::new(\"tbl-sm\", cols, &rows, rk).size(size).bordered(true).title(hdr).summary(sum).footer(ftr).build(&theme)", d_size_empty),
        ],
        vec![
            ApiRow::new("size", "单元格密度（Small 8px / Middle 12px / Large 16px）", "ComponentSize", "Middle"),
            ApiRow::new("bordered / loading", "展示纵网格边框线 / 加载中 Spin 遮罩", "bool", "false"),
            ApiRow::new("scroll_x", "内容横向最小宽度，容器更窄时开启横向滚动", "Option<f32>", "None"),
            ApiRow::new("TableColumn::responsive", "响应式断点可见列表，未设置时全端可见", "Option<Vec<Breakpoint>>", "None"),
            ApiRow::new("title / summary / footer", "表格顶部标题栏、底部总结栏与页脚栏", "Option<El>", "None"),
            ApiRow::new("TableColumn::ellipsis_text", "单行自动省略并附加悬停完整提示", "TableColumn<T>", "-"),
            ApiRow::new("row_selection / sort_opt / pagination", "行多选、排序列与底部分页器", "Option<...>", "None"),
        ],
        vec![
            TokenRow::new("table_header_bg", "表头与排序列背景色", "Color", "#FAFAFA / #1D1D1D"),
            TokenRow::new("table_row_hover_bg", "表格行悬停背景色", "Color", "#FAFAFA / #1D1D1D"),
            TokenRow::new("primary.bg / primary.bg_hover", "勾选行高亮与悬停色", "Color", "#E6F4FF / #BAE0FF"),
        ],
    )
}

pub fn doc_tag(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let st = read_tt();
    let var_key = match st.tag_variant {
        TagVariant::Outlined => "outlined",
        TagVariant::Filled => "filled",
        TagVariant::Solid => "solid",
    };

    let d_presets = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "tag-var-seg",
                vec![
                    SegmentedOption::new("outlined", "Outlined"),
                    SegmentedOption::new("filled", "Filled (No Border)"),
                    SegmentedOption::new("solid", "Solid"),
                ],
                var_key,
            )
            .size(ComponentSize::Small)
            .on_change(|_: &mut GalleryState, v, _| {
                mutate_tt(|d| {
                    d.tag_variant = match v {
                        "filled" => TagVariant::Filled,
                        "solid" => TagVariant::Solid,
                        _ => TagVariant::Outlined,
                    };
                });
            })
            .build(theme),
        )
        .child(
            row().flex_wrap().gap(8.0).children(
                [
                    PresetColor::Magenta, PresetColor::Red, PresetColor::Volcano, PresetColor::Orange,
                    PresetColor::Gold, PresetColor::Lime, PresetColor::Green, PresetColor::Cyan,
                    PresetColor::Blue, PresetColor::Geekblue, PresetColor::Purple,
                ]
                .into_iter()
                .map(|p| Tag::new(format!("{p:?}").to_ascii_lowercase()).preset(p).variant(st.tag_variant).build(theme)),
            ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Tag::new("#f50").color(TagColor::Custom(hex(0xFF5500))).build(theme))
                .child(Tag::new("#2db7f5").color(TagColor::Custom(hex(0x2DB7F5))).build(theme))
                .child(Tag::new("#87d068").color(TagColor::Custom(hex(0x87D068))).build(theme))
                .child(Tag::new("#108ee9").color(TagColor::Custom(hex(0x108EE9))).build(theme)),
        );

    let d_status = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Tag::new("success").color(TagColor::Success).build(theme))
                .child(Tag::new("processing").color(TagColor::Processing).build(theme))
                .child(Tag::new("error").color(TagColor::Error).build(theme))
                .child(Tag::new("warning").color(TagColor::Warning).build(theme))
                .child(Tag::new("default").build(theme)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Tag::new("success").color(TagColor::Success).icon(&icons::CHECK_CIRCLE).build(theme))
                .child(Tag::new("processing").color(TagColor::Processing).icon(&icons::SYNC).icon_spin(true).build(theme))
                .child(Tag::new("error").color(TagColor::Error).icon(&icons::CLOSE_CIRCLE).build(theme))
                .child(Tag::new("warning").color(TagColor::Warning).icon(&icons::EXCLAMATION_CIRCLE).build(theme))
                .child(Tag::new("waiting").icon(&icons::CLOCK_CIRCLE).build(theme))
                .child(Tag::new("disabled").disabled(true).closable(true).build(theme)),
        );

    let d_dynamic = col()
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
                        .on_close(move |g: &mut GalleryState, _| g.dynamic_tags.retain(|x| x != &rm_lbl))
                        .build(theme)
                }))
                .child(
                    Button::new("+ New Tag")
                        .key("tag-add-btn")
                        .size(ComponentSize::Small)
                        .dashed()
                        .on_press(|g: &mut GalleryState| {
                            let n = g.dynamic_tags.len() + 1;
                            g.dynamic_tags.push(format!("Tag {n}"));
                        })
                        .build(theme),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Tag::new("GitHub").icon(&icons::GITHUB).color(TagColor::Custom(hex(0x24292F))).build(theme))
                .child(Tag::new("Ant Design").icon(&icons::ANT_DESIGN).preset(PresetColor::Blue).solid(true).build(theme))
                .child(Tag::new("Closable (Auto)").key("tag-uncontrolled-close").closable(true).build(theme)),
        );

    let d_checkable = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(text("Categories:").font(theme.font_sm()).color(theme.color_text_secondary))
        .children(["Movies", "Books", "Music", "Sports"].into_iter().map(|cat| {
            let chk = s.tag_selected.iter().any(|x| x == cat);
            let c_str = cat.to_owned();
            CheckableTag::new(format!("doc-ctag-{cat}"), cat, chk)
                .on_change(move |g: &mut GalleryState| {
                    if let Some(p) = g.tag_selected.iter().position(|x| x == &c_str) {
                        g.tag_selected.remove(p);
                    } else {
                        g.tag_selected.push(c_str.clone());
                    }
                })
                .build(theme)
        }))
        .child(CheckableTag::new("doc-ctag-auto", "Auto-Toggle", false).build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("tag-presets", "多彩预设标签与 v6 变体 (Outlined / Filled / Solid)", "内置 11+ 预设色、自定义 RGB 颜色（自动计算前景色对比度）及三种表面变体实时切换。", "Tag::new(\"blue\").preset(PresetColor::Blue).variant(TagVariant::Solid).build(&theme)", d_presets),
            CodeBoxSpec::new("tag-status", "预设状态标签与旋转图标 (Status & Disabled)", "支持 5 种语义状态、前置状态图标、Processing 旋转 SYNC 图标及 disabled 禁用态。", "Tag::new(\"processing\").color(TagColor::Processing).icon(&icons::SYNC).icon_spin(true).build(&theme)", d_status),
            CodeBoxSpec::new("tag-dynamic", "动态增删与图标标签 (Closable / Icon)", "支持点击 × 移除标签、+ New Tag 动态追加以及非受控 closable(true) 自动关闭。", "Tag::new(\"Tag 1\").on_close(|st, _| ...).build(&theme)", d_dynamic),
            CodeBoxSpec::new("tag-checkable", "可选择标签 (CheckableTag)", "支持受控多维筛选切换，省略 on_change 时自动启用非受控勾选回退。", "CheckableTag::new(\"movies\", \"Movies\", checked).on_change(...).build(&theme)", d_checkable),
        ],
        vec![
            ApiRow::new("color / preset", "语义状态、13 种预设色或自定义 RGB 颜色", "TagColor / PresetColor", "Default"),
            ApiRow::new("variant / bordered / solid", "v6 外观变体（Outlined | Filled | Solid）", "TagVariant / bool", "Outlined"),
            ApiRow::new("icon / icon_spin", "前置矢量图标及图标旋转动画", "&'static Icon / bool", "None / false"),
            ApiRow::new("closable / on_close / disabled", "显示关闭按钮、关闭回调与禁用态", "bool / Fn", "false"),
        ],
        vec![
            TokenRow::new("defaultBg / defaultColor", "默认中性标签底色与文字色", "Color", "colorFillQuaternary / colorText"),
            TokenRow::new("solidTextColor", "实心变体高对比前景文字色", "Color", "#FFFFFF"),
        ],
    )
}
