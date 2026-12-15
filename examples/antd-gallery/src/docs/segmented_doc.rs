//! Dedicated 1:1 Official Ant Design v6.7.3 `Segmented 分段控制器` documentation page.

use antd_rune::data_display::segmented_timeline::SegmentedPart;
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Color, El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct SegmentedDocLocal {
    shape_size: ComponentSize,
    vertical_val: String,
    controlled_val: String,
    more_loaded: bool,
    with_name_val: String,
}

impl Default for SegmentedDocLocal {
    fn default() -> Self {
        Self {
            shape_size: ComponentSize::Middle,
            vertical_val: "List".into(),
            controlled_val: "Map".into(),
            more_loaded: false,
            with_name_val: "Monthly".into(),
        }
    }
}

fn user_badge_slot(letter: Option<&str>, bg: Color, title: &str) -> Slot {
    let badge_letter = letter.map(str::to_owned);
    let title_owned = title.to_owned();
    let search = title.to_owned();
    Slot::render(move |ctx| {
        let avatar = if let Some(ref ch) = badge_letter {
            el().w(24.0)
                .h(24.0)
                .radius(12.0)
                .fill(bg)
                .center()
                .child(text(ch.clone()).font(ctx.theme().font_sm()).color(Color::WHITE))
        } else {
            el().w(24.0)
                .h(24.0)
                .radius(12.0)
                .fill(bg)
                .center()
                .child(AntIcon::new(&icons::USER).size(13.0).color(Color::WHITE).build(ctx))
        };
        col()
            .py(4.0)
            .gap(4.0)
            .items_center()
            .child(avatar)
            .child(text(title_owned.clone()).font(ctx.theme().font_base()).color(ctx.theme().color_text))
    })
    .with_search_text(search)
}

fn season_slot(season: &str, range: &str) -> Slot {
    let s = season.to_owned();
    let r = range.to_owned();
    Slot::render(move |ctx| {
        let th = ctx.theme();
        col()
            .py(4.0)
            .gap(2.0)
            .items_center()
            .child(text(s.clone()).font(th.font_strong()).color(th.color_text))
            .child(text(r.clone()).font(th.font_sm()).color(th.color_text_secondary))
    })
    .with_search_text(format!("{season} {range}"))
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_segmented(meta, s, cx)
}

pub fn doc_segmented(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let local: SegmentedDocLocal = read_doc(cx, "state");
    let sz_key = match local.shape_size {
        ComponentSize::Small => "small",
        ComponentSize::Middle => "middle",
        ComponentSize::Large => "large",
    };

    // 1. Basic (preserved rune-id `seg-basic`)
    let d_basic = col()
        .w_full()
        .gap(12.0)
        .child(
            Segmented::new(
                "seg-doc-1",
                vec![
                    SegmentedOption::new("Daily", "Daily"),
                    SegmentedOption::new("Weekly", "Weekly"),
                    SegmentedOption::new("Monthly", "Monthly"),
                    SegmentedOption::new("Quarterly", "Quarterly"),
                    SegmentedOption::new("Yearly", "Yearly"),
                ],
                s.segmented_val.clone(),
            )
            .on_change(|g: &mut GalleryState, v, _| g.segmented_val = v.to_owned())
            .build(cx),
        );

    // 2. Disabled (`demo/disabled.tsx`)
    let d_disabled = col()
        .w_full()
        .gap(12.0)
        .child(
            Segmented::new(
                "seg-doc-disabled-all",
                vec![
                    SegmentedOption::new("Map", "Map"),
                    SegmentedOption::new("Transit", "Transit"),
                    SegmentedOption::new("Satellite", "Satellite"),
                ],
                "Map",
            )
            .disabled(true)
            .build(cx),
        )
        .child(
            Segmented::new(
                "seg-doc-disabled-item",
                vec![
                    SegmentedOption::new("Daily", "Daily"),
                    SegmentedOption::new("Weekly", "Weekly").disabled(true),
                    SegmentedOption::new("Monthly", "Monthly"),
                    SegmentedOption::new("Quarterly", "Quarterly").disabled(true),
                    SegmentedOption::new("Yearly", "Yearly"),
                ],
                "Daily",
            )
            .build(cx),
        );

    // 3. Controlled (`demo/controlled.tsx`)
    let d_controlled = col()
        .w_full()
        .gap(10.0)
        .child(
            Segmented::new(
                "seg-doc-ctrl",
                vec![
                    SegmentedOption::new("Map", "Map"),
                    SegmentedOption::new("Transit", "Transit"),
                    SegmentedOption::new("Satellite", "Satellite"),
                ],
                local.controlled_val.clone(),
            )
            .on_change(|g: &mut GalleryState, v, _| {
                mutate_doc::<SegmentedDocLocal>(g, "segmented", "state", |d| {
                    d.controlled_val = v.to_owned();
                });
            })
            .build(cx),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(Tag::new(format!("受控值: {}", local.controlled_val)).preset(PresetColor::Blue).build(cx)),
        );

    // 4. Custom multi-line Slot & Tooltip (`demo/custom.tsx`)
    let d_custom = col()
        .w_full()
        .gap(12.0)
        .child(
            Segmented::new(
                "seg-doc-custom-user",
                vec![
                    SegmentedOption::new("user1", user_badge_slot(Some("A"), theme.primary.base, "User 1"))
                        .tooltip("hello user1"),
                    SegmentedOption::new("user2", user_badge_slot(Some("K"), hex(0xF56A00), "User 2"))
                        .tooltip("hello user2"),
                    SegmentedOption::new("user3", user_badge_slot(None, hex(0x87D068), "User 3"))
                        .tooltip("hello user3"),
                ],
                "user1",
            )
            .build(cx),
        )
        .child(
            Segmented::new(
                "seg-doc-custom-season",
                vec![
                    SegmentedOption::new("spring", season_slot("Spring", "Jan-Mar")),
                    SegmentedOption::new("summer", season_slot("Summer", "Apr-Jun")),
                    SegmentedOption::new("autumn", season_slot("Autumn", "Jul-Sept")),
                    SegmentedOption::new("winter", season_slot("Winter", "Oct-Dec")),
                ],
                "spring",
            )
            .parts(PartModifiers::<SegmentedPart>::default())
            .build(cx),
        );

    // 5. Dynamic (`demo/dynamic.tsx`)
    let mut dyn_opts = vec![
        SegmentedOption::new("Daily", "Daily"),
        SegmentedOption::new("Weekly", "Weekly"),
        SegmentedOption::new("Monthly", "Monthly"),
    ];
    if local.more_loaded {
        dyn_opts.push(SegmentedOption::new("Quarterly", "Quarterly"));
        dyn_opts.push(SegmentedOption::new("Yearly", "Yearly"));
    }
    let d_dynamic = col()
        .w_full()
        .gap(10.0)
        .child(Segmented::new("seg-doc-dyn", dyn_opts, "Daily").build(cx))
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(
                    Button::new("Load more options")
                        .key("seg-doc-dyn-load")
                        .primary()
                        .disabled(local.more_loaded)
                        .on_press(|g: &mut GalleryState| {
                            mutate_doc::<SegmentedDocLocal>(g, "segmented", "state", |d| {
                                d.more_loaded = true;
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Reset")
                        .key("seg-doc-dyn-reset")
                        .disabled(!local.more_loaded)
                        .on_press(|g: &mut GalleryState| {
                            mutate_doc::<SegmentedDocLocal>(g, "segmented", "state", |d| {
                                d.more_loaded = false;
                            });
                        })
                        .build(cx),
                ),
        );

    // 6. Sizes (`demo/size.tsx`)
    let d_size = col()
        .w_full()
        .gap(12.0)
        .child(
            Segmented::new(
                "seg-doc-lg",
                vec![
                    SegmentedOption::new("Daily", "Daily"),
                    SegmentedOption::new("Weekly", "Weekly"),
                    SegmentedOption::new("Monthly", "Monthly"),
                ],
                "Daily",
            )
            .size(ComponentSize::Large)
            .build(cx),
        )
        .child(
            Segmented::new(
                "seg-doc-md",
                vec![
                    SegmentedOption::new("Daily", "Daily"),
                    SegmentedOption::new("Weekly", "Weekly"),
                    SegmentedOption::new("Monthly", "Monthly"),
                ],
                "Daily",
            )
            .build(cx),
        )
        .child(
            Segmented::new(
                "seg-doc-sm",
                vec![
                    SegmentedOption::new("Daily", "Daily"),
                    SegmentedOption::new("Weekly", "Weekly"),
                    SegmentedOption::new("Monthly", "Monthly"),
                ],
                "Daily",
            )
            .size(ComponentSize::Small)
            .build(cx),
        );

    // 7. Block & Icons (`seg-block-icon` preserved + `seg-with-icon`, `seg-icon-only`, `seg-shape`)
    let d_block_icon = col()
        .w_full()
        .gap(12.0)
        .child(
            Segmented::new(
                "seg-doc-ic",
                vec![
                    SegmentedOption::new("Daily", "123"),
                    SegmentedOption::new("Weekly", "456"),
                    SegmentedOption::new("Monthly", "longtext-longtext-longtext"),
                ],
                "Daily",
            )
            .block(true)
            .build(cx),
        );

    let d_with_icon = Segmented::new(
        "seg-doc-with-icon",
        vec![
            SegmentedOption::new("List", "List").icon(&icons::UNORDERED_LIST),
            SegmentedOption::new("Kanban", "Kanban").icon(&icons::APPSTORE),
            SegmentedOption::new("Calendar", "Calendar").icon(&icons::CALENDAR),
        ],
        "List",
    )
    .build(cx);

    let d_icon_only = Segmented::new(
        "seg-doc-icon-only",
        vec![
            SegmentedOption::icon_only("list", &icons::UNORDERED_LIST),
            SegmentedOption::icon_only("kanban", &icons::APPSTORE),
        ],
        "list",
    )
    .build(cx);

    let d_shape = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Segmented::new(
                "seg-doc-round",
                vec![
                    SegmentedOption::icon_only("light", &icons::SUN),
                    SegmentedOption::icon_only("dark", &icons::MOON),
                ],
                "light",
            )
            .shape(SegmentedShape::Round)
            .size(local.shape_size)
            .build(cx),
        )
        .child(
            Segmented::new(
                "seg-round-sz",
                vec![
                    SegmentedOption::new("small", "Small"),
                    SegmentedOption::new("middle", "Middle"),
                    SegmentedOption::new("large", "Large"),
                ],
                sz_key,
            )
            .size(ComponentSize::Small)
            .on_change(|g: &mut GalleryState, v, _| {
                mutate_doc::<SegmentedDocLocal>(g, "segmented", "state", |d| {
                    d.shape_size = match v {
                        "small" => ComponentSize::Small,
                        "large" => ComponentSize::Large,
                        _ => ComponentSize::Middle,
                    };
                });
            })
            .build(cx),
        );

    // 8. Vertical (`seg-vertical`)
    let d_vertical = row()
        .flex_wrap()
        .gap(20.0)
        .items_start()
        .child(
            Segmented::new(
                "seg-doc-vert-ic",
                vec![
                    SegmentedOption::icon_only("List", &icons::UNORDERED_LIST),
                    SegmentedOption::icon_only("Kanban", &icons::APPSTORE),
                ],
                local.vertical_val.clone(),
            )
            .vertical(true)
            .on_change(|g: &mut GalleryState, v, _| {
                mutate_doc::<SegmentedDocLocal>(g, "segmented", "state", |d| d.vertical_val = v.to_owned());
            })
            .build(cx),
        )
        .child(
            Segmented::new(
                "seg-doc-vert-txt",
                vec![
                    SegmentedOption::new("List", "List View").icon(&icons::UNORDERED_LIST),
                    SegmentedOption::new("Kanban", "Kanban Board").icon(&icons::APPSTORE),
                    SegmentedOption::new("Calendar", "Calendar").icon(&icons::CALENDAR),
                ],
                local.vertical_val.clone(),
            )
            .vertical(true)
            .on_change(|g: &mut GalleryState, v, _| {
                mutate_doc::<SegmentedDocLocal>(g, "segmented", "state", |d| d.vertical_val = v.to_owned());
            })
            .build(cx),
        );

    // 9. With Name & Roving Keyboard Focus (`demo/with-name.tsx`)
    let d_with_name = col()
        .w_full()
        .gap(8.0)
        .child(
            Segmented::new(
                "seg-doc-name-group",
                vec![
                    SegmentedOption::new("Daily", "Daily"),
                    SegmentedOption::new("Weekly", "Weekly"),
                    SegmentedOption::new("Monthly", "Monthly"),
                    SegmentedOption::new("Quarterly", "Quarterly"),
                    SegmentedOption::new("Yearly", "Yearly"),
                ],
                local.with_name_val.clone(),
            )
            .on_change(|g: &mut GalleryState, v, _| {
                mutate_doc::<SegmentedDocLocal>(g, "segmented", "state", |d| d.with_name_val = v.to_owned());
            })
            .build(cx),
        )
        .child(
            text(format!("当前分组选项 (支持方向键 Left/Right/Home/End 漫游焦点): {}", local.with_name_val))
                .font(theme.font_sm())
                .color(theme.color_text_secondary),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("seg-basic", "基本用法", "最简单的分段切换用法，支持键盘左右方向键焦点漫游。", "Segmented::new(\"seg\", options, val).on_change(...).build(cx)", d_basic),
            CodeBoxSpec::new("seg-block-icon", "Block 撑满容器", "设置 .block(true) 使所有选项等宽均分父容器宽度。", "Segmented::new(\"seg-b\", opts, \"Daily\").block(true).build(cx)", d_block_icon),
            CodeBoxSpec::new("seg-disabled", "不可用 (整体与单项禁用)", "支持整组 disabled(true) 与单选项 disabled(true) 禁用。", "Segmented::new(\"seg-dis\", opts, \"Map\").disabled(true).build(cx)", d_disabled),
            CodeBoxSpec::new("seg-controlled", "受控模式", "受控模式下由外部状态同步驱动高亮滑块位置。", "Segmented::new(\"seg-c\", opts, val).on_change(...).build(cx)", d_controlled),
            CodeBoxSpec::new("seg-custom", "自定义多行插槽与提示 (Custom Slot)", "支持 Slot::render 自定义多行头像+副标题项并自动撑开高度，附带 option.tooltip。", "SegmentedOption::new(\"u1\", Slot::render(|cx| ...)).tooltip(\"hello\")", d_custom),
            CodeBoxSpec::new("seg-dynamic", "动态加载选项 (Dynamic)", "动态增加或删除选项时，激活滑块自适应尺寸并平滑滑动。", "Segmented::new(\"seg-dyn\", dyn_opts, \"Daily\").build(cx)", d_dynamic),
            CodeBoxSpec::new("seg-size", "三种尺寸 (Large / Middle / Small)", "Large (40px)、Middle (32px)、Small (24px) 三档高度与圆角自动匹配。", "Segmented::new(\"seg-lg\", opts, \"Daily\").size(ComponentSize::Large).build(cx)", d_size),
            CodeBoxSpec::new("seg-with-icon", "设置图标与标签", "通过 SegmentedOption::icon(&icons::APPSTORE) 在选项前显示图标。", "SegmentedOption::new(\"Kanban\", \"Kanban\").icon(&icons::APPSTORE)", d_with_icon),
            CodeBoxSpec::new("seg-icon-only", "仅图标模式", "使用 SegmentedOption::icon_only 构建紧凑纯图标分段开关。", "SegmentedOption::icon_only(\"list\", &icons::UNORDERED_LIST)", d_icon_only),
            CodeBoxSpec::new("seg-shape", "胶囊形状 (SegmentedShape::Round)", "开启 .shape(SegmentedShape::Round) 渲染全圆角胶囊轨道与滑块。", "Segmented::new(\"seg-r\", opts, \"light\").shape(SegmentedShape::Round).build(cx)", d_shape).ribbon("5.24.0"),
            CodeBoxSpec::new("seg-vertical", "垂直方向 (vertical)", "开启 .vertical(true) 纵向排布分段选项（支持纯图标与图标+文本）。", "Segmented::new(\"seg-v\", opts, val).vertical(true).build(cx)", d_vertical).ribbon("5.21.0"),
            CodeBoxSpec::new("seg-with-name", "独立命名分组与键盘焦点漫游", "每个 Segmented 按 key 隔离状态，支持 Arrow/Home/End 键盘快速导航。", "Segmented::new(\"group-id\", opts, val).on_change(...).build(cx)", d_with_name),
        ],
        vec![
            ApiRow::new("block / vertical", "宽度撑满父容器 / 垂直方向堆叠", "bool", "false"),
            ApiRow::new("shape", "形状（Default 圆角矩形 | Round 胶囊形）", "SegmentedShape", "Default"),
            ApiRow::new("size", "尺寸规格（Small | Middle | Large）", "ComponentSize", "Middle"),
            ApiRow::new("disabled / SegmentedOption::disabled", "整体禁用或禁用单个分段项", "bool", "false"),
            ApiRow::new("SegmentedOption::label / tooltip", "支持自定义多行 Slot 与悬停提示", "impl Into<Slot> / Option<String>", "-"),
            ApiRow::new("parts", "语义化结构样式覆盖", "PartModifiers<SegmentedPart>", "Default"),
            ApiRow::new("on_change", "选中项变化回调（省略时自动启用非受控回退）", "Fn(&mut S, &str, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("trackBg / trackPadding", "分段轨道背景色与内边距", "Color / f32", "colorFillTertiary / 2.0"),
            TokenRow::new("itemSelectedBg / itemSelectedColor", "激活滑块背景色与文字色", "Color", "colorBgElevated / colorText"),
            TokenRow::new("box_shadow_tertiary", "激活滑块轻微投影", "[Shadow; 3]", "0 1px 2px rgba(0,0,0,0.05)"),
        ],
    )
}
