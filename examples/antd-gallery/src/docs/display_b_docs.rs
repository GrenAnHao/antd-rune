//! Dedicated doc pages for Data Display Part B (`popover`, `qrcode`, `segmented`, `statistic`,
//! `table`, `tag`, `timeline`, `tooltip`, `tour`, `tree`).

#[path = "display_b_table.rs"]
mod display_b_table;
#[path = "display_b_nav.rs"]
mod display_b_nav;

use std::cell::RefCell;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

#[derive(Clone, Debug)]
struct DisplayBDemoState {
    pop_arrow: bool,
    pop_active_place: Option<Placement>,
    qr_size: f32,
    qr_level: QrErrorLevel,
    seg_shape_size: ComponentSize,
    seg_vertical_val: String,
}

impl Default for DisplayBDemoState {
    fn default() -> Self {
        Self {
            pop_arrow: true,
            pop_active_place: None,
            qr_size: 160.0,
            qr_level: QrErrorLevel::H,
            seg_shape_size: ComponentSize::Middle,
            seg_vertical_val: "List".into(),
        }
    }
}

thread_local! {
    static DISPLAY_B_STATE: RefCell<DisplayBDemoState> = RefCell::new(DisplayBDemoState::default());
}

fn read_b() -> DisplayBDemoState {
    DISPLAY_B_STATE.with(|s| s.borrow().clone())
}

fn mutate_b(f: impl FnOnce(&mut DisplayBDemoState)) {
    DISPLAY_B_STATE.with(|s| f(&mut s.borrow_mut()));
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    match meta.slug {
        "popover" => doc_popover(meta, s, theme, layer),
        "qrcode" => doc_qrcode(meta, s, theme),
        "segmented" => doc_segmented(meta, s, theme),
        "statistic" => display_b_table::doc_statistic(meta, s, theme),
        "table" => display_b_table::doc_table(meta, s, theme),
        "tag" => display_b_table::doc_tag(meta, s, theme),
        "timeline" => display_b_nav::doc_timeline(meta, s, theme),
        "tooltip" => display_b_nav::doc_tooltip(meta, s, theme, layer),
        "tour" => display_b_nav::doc_tour(meta, s, theme, layer),
        _ => display_b_nav::doc_tree(meta, s, theme),
    }
}

fn labeled_switch(sw: El, label: &str, theme: &AntTheme) -> El {
    row()
        .gap(6.0)
        .center_y()
        .child(sw)
        .child(text(label).font(theme.font_sm()).color(theme.color_text_secondary))
}

fn doc_popover(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let st = read_b();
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
                    .on_press(|g: &mut GalleryState| g.popover_open = false)
                    .build(theme),
            ),
        );

    let d_basic = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Popover::new(
                "pop-doc-main",
                Button::new("Click me 弹出气泡卡片")
                    .key("pop-doc-btn")
                    .primary()
                    .on_press(|g: &mut GalleryState| g.popover_open = !g.popover_open)
                    .build(theme),
                content,
            )
            .title("Title · 气泡卡片标题")
            .width(256.0)
            .open(s.popover_open)
            .on_close(|g: &mut GalleryState, _| g.popover_open = false)
            .build(theme, layer),
        )
        .child(
            text("点击按钮打开气泡卡片，支持点击遮罩外部或按 Escape 键收起并自动归还焦点。")
                .grow(1.0)
                .min_w(0.0)
                .font(theme.font_base())
                .color(theme.color_text_secondary)
                .wrap(),
        );

    let trigger_body = |msg: &'static str| {
        col().gap(4.0).child(text(msg).font(theme.font_base()).color(theme.color_text).wrap())
    };
    let d_triggers = col()
        .gap(12.0)
        .child(labeled_switch(
            Switch::new("pop-arr-sw", st.pop_arrow)
                .label("显示指示箭头 (arrow)")
                .on_change(|_: &mut GalleryState| mutate_b(|d| d.pop_arrow = !d.pop_arrow))
                .build(theme),
            "显示箭头 (arrow)",
            theme,
        ))
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    Popover::new(
                        "pop-trig-hover",
                        Button::new("Hover me").key("pop-t-hov-btn").build(theme),
                        trigger_body("悬停 / 点击触发的气泡内容。"),
                    )
                    .title("Hover Trigger")
                    .arrow(st.pop_arrow)
                    .trigger_mode(PopoverTrigger::Hover)
                    .build(theme, layer),
                )
                .child(
                    Popover::new(
                        "pop-trig-focus",
                        Button::new("Focus me").key("pop-t-foc-btn").build(theme),
                        trigger_body("聚焦 / 点击触发的气泡内容。"),
                    )
                    .title("Focus Trigger")
                    .arrow(st.pop_arrow)
                    .trigger_mode(PopoverTrigger::Focus)
                    .build(theme, layer),
                )
                .child(
                    Popover::new(
                        "pop-trig-click",
                        Button::new("Click me").key("pop-t-clk-btn").build(theme),
                        trigger_body("非受控点击切换，Escape 或点击遮罩关闭。"),
                    )
                    .title("Click Trigger")
                    .arrow(st.pop_arrow)
                    .trigger_mode(PopoverTrigger::Click)
                    .build(theme, layer),
                ),
        );

    let mut place_btn = |key: &str, lbl: &str, pl: Placement| {
        let is_open = st.pop_active_place == Some(pl);
        let btn = Button::new(lbl)
            .key(format!("pop-pl-btn-{key}"))
            .size(ComponentSize::Small)
            .on_press(move |_: &mut GalleryState| {
                mutate_b(|d| {
                    d.pop_active_place = if d.pop_active_place == Some(pl) { None } else { Some(pl) };
                });
            })
            .build(theme)
            .w(76.0);
        Popover::new(
            format!("pop-pl-{key}"),
            btn,
            col()
                .gap(4.0)
                .child(text(format!("Placement: {pl:?}")).font(theme.font_base()).color(theme.color_text))
                .child(text("使用 .anchored_fit(...) 防止视口裁切。").font(theme.font_sm()).color(theme.color_text_secondary).wrap()),
        )
        .title("Title")
        .width(210.0)
        .placement(pl)
        .arrow(st.pop_arrow)
        .open(is_open)
        .on_close(|_: &mut GalleryState, _| mutate_b(|d| d.pop_active_place = None))
        .build(theme, layer)
    };

    let d_placement = col()
        .w_full()
        .items_center()
        .gap(8.0)
        .child(
            row()
                .gap(8.0)
                .child(place_btn("tl", "TL", Placement::TopLeft))
                .child(place_btn("top", "Top", Placement::Top))
                .child(place_btn("tr", "TR", Placement::TopRight)),
        )
        .child(
            row()
                .w(360.0)
                .justify_between()
                .child(
                    col()
                        .gap(8.0)
                        .child(place_btn("lt", "LT", Placement::LeftTop))
                        .child(place_btn("left", "Left", Placement::Left))
                        .child(place_btn("lb", "LB", Placement::LeftBottom)),
                )
                .child(
                    col()
                        .gap(8.0)
                        .child(place_btn("rt", "RT", Placement::RightTop))
                        .child(place_btn("right", "Right", Placement::Right))
                        .child(place_btn("rb", "RB", Placement::RightBottom)),
                ),
        )
        .child(
            row()
                .gap(8.0)
                .child(place_btn("bl", "BL", Placement::BottomLeft))
                .child(place_btn("bot", "Bottom", Placement::Bottom))
                .child(place_btn("br", "BR", Placement::BottomRight)),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("pop-basic", "基本气泡卡片与浮层内关闭", "触发器紧贴按钮零漂移，支持多行折行、文本选择、浮层内 Close 按钮与 Escape 退出。", "Popover::new(\"pop\", trigger, content).title(\"Title\").width(256.0).open(s.open).on_close(...).build(&theme, &mut layer)", d_basic),
            CodeBoxSpec::new("pop-triggers", "触发方式与箭头显隐 (Click / Hover / Focus)", "支持三种触发语义、arrow 开关及省略 .open(...) 时的非受控点击回退。", "Popover::new(\"pop\", trigger, content).trigger_mode(PopoverTrigger::Click).arrow(true).build(&theme, &mut layer)", d_triggers),
            CodeBoxSpec::new("pop-placement", "12 种锚定方位 (Placement)", "点击任意方位按钮预览对应箭头方向与 .anchored_fit(...) 贴边自适应。", "Popover::new(\"pop\", trigger, content).placement(Placement::TopRight).build(&theme, &mut layer)", d_placement),
        ],
        vec![
            ApiRow::new("title / width", "卡片粗体标题与定宽（最小 177px）", "String / f32", "None / 240.0"),
            ApiRow::new("placement", "12 种气泡锚定位置与箭头对齐", "Placement", "Top"),
            ApiRow::new("trigger_mode", "触发方式语义（Click | Hover | Focus）", "PopoverTrigger", "Click"),
            ApiRow::new("arrow", "是否显示 8×8 旋转指示箭头", "bool", "true"),
            ApiRow::new("open / on_close", "受控可见性与关闭回调（省略 open 时自动非受控切换）", "Option<bool> / Fn", "None"),
        ],
        vec![
            TokenRow::new("titleMinWidth", "气泡卡片标题区最小宽度", "f32", "177.0"),
            TokenRow::new("color_bg_elevated", "气泡卡片浮层底色", "Color", "#FFFFFF / #1F1F1F"),
            TokenRow::new("border_radius_lg", "气泡卡片圆角", "f32", "8.0"),
        ],
    )
}

fn doc_qrcode(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let st = read_b();
    let status_key = match s.qr_status {
        QrStatus::Active => "Active",
        QrStatus::Expired => "Expired",
        QrStatus::Loading => "Loading",
        QrStatus::Scanned => "Scanned",
    };

    let d_status = col()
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
            .on_change(|g: &mut GalleryState, v, _| {
                g.qr_status = match v {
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
                        .on_refresh(|g: &mut GalleryState| {
                            g.qr_status = QrStatus::Active;
                            g.messages.success("二维码已刷新");
                        })
                        .build(theme),
                )
                .child(
                    QrCode::new("qr-doc-exp-auto", "https://ant.design")
                        .size(160.0)
                        .status(QrStatus::Expired)
                        .build(theme),
                ),
        );

    let d_icon_color = row()
        .flex_wrap()
        .gap(14.0)
        .center_y()
        .child(
            QrCode::new("qr-doc-icon", "https://ant.design/")
                .size(138.0)
                .error_level(QrErrorLevel::H)
                .icon(&icons::ANT_DESIGN)
                .icon_size(36.0)
                .build(theme),
        )
        .child(
            QrCode::new("qr-doc-brand", "https://github.com/anomalyco/rune")
                .size(138.0)
                .color(theme.success.text)
                .build(theme),
        )
        .child(
            QrCode::new("qr-doc-bg", "https://ant.design")
                .size(138.0)
                .color(theme.info.text)
                .bg_color(theme.color_bg_layout)
                .build(theme),
        )
        .child(
            QrCode::new("qr-doc-borderless", "https://ant.design")
                .size(124.0)
                .bordered(false)
                .build(theme),
        );

    let lvl_key = match st.qr_level {
        QrErrorLevel::L => "L",
        QrErrorLevel::M => "M",
        QrErrorLevel::Q => "Q",
        QrErrorLevel::H => "H",
    };
    let d_size = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    ButtonGroup::new()
                        .child(
                            Button::new("Smaller")
                                .key("qr-sz-dec")
                                .icon(&icons::MINUS)
                                .size(ComponentSize::Small)
                                .disabled(st.qr_size <= 96.0)
                                .on_press(|_: &mut GalleryState| mutate_b(|d| d.qr_size = (d.qr_size - 16.0).max(96.0)))
                                .build(theme),
                        )
                        .child(
                            Button::new("Larger")
                                .key("qr-sz-inc")
                                .icon(&icons::PLUS)
                                .size(ComponentSize::Small)
                                .disabled(st.qr_size >= 224.0)
                                .on_press(|_: &mut GalleryState| mutate_b(|d| d.qr_size = (d.qr_size + 16.0).min(224.0)))
                                .build(theme),
                        )
                        .build(theme),
                )
                .child(
                    Segmented::new(
                        "qr-lvl-seg",
                        vec![
                            SegmentedOption::new("L", "L"),
                            SegmentedOption::new("M", "M"),
                            SegmentedOption::new("Q", "Q"),
                            SegmentedOption::new("H", "H"),
                        ],
                        lvl_key,
                    )
                    .size(ComponentSize::Small)
                    .on_change(|_: &mut GalleryState, v, _| {
                        mutate_b(|d| {
                            d.qr_level = match v {
                                "L" => QrErrorLevel::L,
                                "M" => QrErrorLevel::M,
                                "Q" => QrErrorLevel::Q,
                                _ => QrErrorLevel::H,
                            };
                        });
                    })
                    .build(theme),
                ),
        )
        .child(
            QrCode::new("qr-doc-custom-sz", "https://ant.design/")
                .size(st.qr_size)
                .error_level(st.qr_level)
                .icon(&icons::ANT_DESIGN)
                .icon_size(st.qr_size * 0.25)
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("qr-status", "不同状态 (Active / Expired / Loading / Scanned)", "12px 静区白底圆角容器，支持切换状态遮罩以及受控/非受控 Refresh 刷新。", "QrCode::new(\"qr\", \"https://ant.design\").status(s.qr_status).on_refresh(...).build(&theme)", d_status),
            CodeBoxSpec::new("qr-icon-color", "带 Icon、自定义配色与无边框", "内置居中官方 Logo 图标底框，支持自定义码色 color、背景色 bg_color 与 bordered(false)。", "QrCode::new(\"qr\", \"https://ant.design/\").icon(&icons::ANT_DESIGN).color(theme.success.text).build(&theme)", d_icon_color),
            CodeBoxSpec::new("qr-size", "自定义尺寸与纠错等级", "点击 Smaller / Larger 动态调整矢量二维码像素尺寸，支持 L/M/Q/H 纠错级别配置。", "QrCode::new(\"qr\", \"https://ant.design/\").size(192.0).error_level(QrErrorLevel::H).build(&theme)", d_size),
        ],
        vec![
            ApiRow::new("size", "二维码像素宽高（最小 64px）", "f32", "160.0"),
            ApiRow::new("status", "二维码遮罩状态", "QrStatus (Active | Expired | Loading | Scanned)", "Active"),
            ApiRow::new("icon / icon_size / icon_color", "中心图标、图标尺寸与着色", "&'static Icon / f32 / Color", "None / 40.0 / primary"),
            ApiRow::new("bordered", "是否显示 12px 静区内边距与 1px 描边", "bool", "true"),
            ApiRow::new("color / bg_color", "码点颜色与画布底色", "Option<Color>", "rgba(0,0,0,0.88) / #FFFFFF"),
            ApiRow::new("error_level / on_refresh", "纠错等级与 Expired 刷新回调", "QrErrorLevel / Fn", "M / None"),
        ],
        vec![
            TokenRow::new("QRCodeCoverBackgroundColor", "过期/加载遮罩底色", "Color", "colorBgContainer @ 96%"),
            TokenRow::new("padding_sm / border_radius_lg", "静区内边距与外框圆角", "f32", "12.0 / 8.0"),
        ],
    )
}

fn doc_segmented(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let st = read_b();
    let sz_key = match st.seg_shape_size {
        ComponentSize::Small => "small",
        ComponentSize::Middle => "middle",
        ComponentSize::Large => "large",
    };

    let d_basic = col()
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
            .on_change(|g: &mut GalleryState, v, _| g.segmented_val = v.to_owned())
            .build(theme),
        )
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
            .build(theme),
        )
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    Segmented::new(
                        "seg-doc-sm",
                        vec![SegmentedOption::new("Daily", "Small"), SegmentedOption::new("Weekly", "Option")],
                        s.segmented_val.clone(),
                    )
                    .size(ComponentSize::Small)
                    .on_change(|g: &mut GalleryState, v, _| g.segmented_val = v.to_owned())
                    .build(theme),
                )
                .child(
                    Segmented::new(
                        "seg-doc-lg",
                        vec![SegmentedOption::new("Daily", "Large"), SegmentedOption::new("Weekly", "Option")],
                        s.segmented_val.clone(),
                    )
                    .size(ComponentSize::Large)
                    .on_change(|g: &mut GalleryState, v, _| g.segmented_val = v.to_owned())
                    .build(theme),
                ),
        );

    let d_block_icon = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "seg-doc-ic",
                vec![
                    SegmentedOption::new("Daily", "List").icon(&icons::TABLE_ICON),
                    SegmentedOption::new("Weekly", "Kanban").icon(&icons::APPSTORE),
                    SegmentedOption::new("Monthly", "Timeline").icon(&icons::CLOCK_CIRCLE),
                ],
                s.segmented_val.clone(),
            )
            .block(true)
            .on_change(|g: &mut GalleryState, v, _| g.segmented_val = v.to_owned())
            .build(theme),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    Segmented::new(
                        "seg-doc-icon-only",
                        vec![
                            SegmentedOption::icon_only("list", &icons::UNORDERED_LIST),
                            SegmentedOption::icon_only("kanban", &icons::APPSTORE),
                        ],
                        "list",
                    )
                    .build(theme),
                )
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
                    .size(st.seg_shape_size)
                    .build(theme),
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
                    .on_change(|_: &mut GalleryState, v, _| {
                        mutate_b(|d| {
                            d.seg_shape_size = match v {
                                "small" => ComponentSize::Small,
                                "large" => ComponentSize::Large,
                                _ => ComponentSize::Middle,
                            };
                        });
                    })
                    .build(theme),
                ),
        );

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
                st.seg_vertical_val.clone(),
            )
            .vertical(true)
            .on_change(|_: &mut GalleryState, v, _| mutate_b(|d| d.seg_vertical_val = v.to_owned()))
            .build(theme),
        )
        .child(
            Segmented::new(
                "seg-doc-vert-txt",
                vec![
                    SegmentedOption::new("List", "List View").icon(&icons::UNORDERED_LIST),
                    SegmentedOption::new("Kanban", "Kanban Board").icon(&icons::APPSTORE),
                    SegmentedOption::new("Calendar", "Calendar").icon(&icons::CALENDAR),
                ],
                st.seg_vertical_val.clone(),
            )
            .vertical(true)
            .on_change(|_: &mut GalleryState, v, _| mutate_b(|d| d.seg_vertical_val = v.to_owned()))
            .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("seg-basic", "基本、整体/单项禁用与三种尺寸", "支持整体 disabled(true) 与单项禁用，Small / Middle / Large 三档圆角与高度自动匹配。", "Segmented::new(\"seg\", options, s.val.clone()).size(ComponentSize::Small).build(&theme)", d_basic),
            CodeBoxSpec::new("seg-block-icon", "Block 撑满、图标、纯图标与胶囊形状 (Round)", "支持 block(true) 等宽均分、SegmentedOption::icon_only 纯图标项及 SegmentedShape::Round 胶囊外形。", "Segmented::new(\"seg-r\", opts, \"light\").shape(SegmentedShape::Round).build(&theme)", d_block_icon),
            CodeBoxSpec::new("seg-vertical", "垂直方向 (vertical)", "开启 .vertical(true) 纵向排布分段选项（支持纯图标与图标+文本）。", "Segmented::new(\"seg-v\", opts, val).vertical(true).build(&theme)", d_vertical).ribbon("5.21.0"),
        ],
        vec![
            ApiRow::new("block / vertical", "宽度撑满父容器 / 垂直方向堆叠", "bool", "false"),
            ApiRow::new("shape", "形状（Default 圆角矩形 | Round 胶囊形）", "SegmentedShape", "Default"),
            ApiRow::new("size", "尺寸规格（Small | Middle | Large）", "ComponentSize", "Middle"),
            ApiRow::new("disabled / SegmentedOption::disabled", "整体禁用或禁用单个分段项", "bool", "false"),
            ApiRow::new("on_change", "选中项变化回调（省略时自动启用非受控回退）", "Fn(&mut S, &str, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("trackBg / trackPadding", "分段轨道背景色与内边距", "Color / f32", "colorFillTertiary / 2.0"),
            TokenRow::new("itemSelectedBg / itemSelectedColor", "激活滑块背景色与文字色", "Color", "colorBgElevated / colorText"),
            TokenRow::new("box_shadow_tertiary", "激活滑块轻微投影", "[Shadow; 3]", "0 1px 2px rgba(0,0,0,0.05)"),
        ],
    )
}
