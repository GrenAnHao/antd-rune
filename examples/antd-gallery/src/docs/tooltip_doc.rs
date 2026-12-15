//! Dedicated doc page for Ant Design `Tooltip`: basic, arrow, 12-way placement, `TooltipGroup`
//! shared smooth transition, viewport/boundary collision `shift`, async `force-align`, `colorful`,
//! `disabled`, and `wrap-custom-component`.

use antd_rune::data_display::tooltip::TooltipGroup;
use antd_rune::prelude::*;
use rune::{Color, El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Default)]
struct TooltipDocState {
    arrow: bool,
    open_main: bool,
    active_place: Option<Placement>,
    active_color: Option<String>,
    shift_open: bool,
    force_loaded: bool,
    force_open: bool,
    disabled_tip: bool,
}

impl TooltipDocState {
    fn read(cx: &UiCtx) -> Self {
        read_doc(cx, "tt-state")
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = TooltipDocState::read(cx);
    let arrow = !st.arrow;

    let top_bar = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Tooltip::new(
                "tt-doc-main",
                "prompt text · 深色高对比气泡提示，超出 250px 自动换行并精确对齐 8×8 箭头",
                Button::new(if st.open_main { "隐藏 Tooltip" } else { "点击显示 Tooltip" })
                    .key("tt-doc-btn")
                    .primary()
                    .on_press(|g: &mut GalleryState| {
                        mutate_doc::<TooltipDocState>(g, "tooltip", "tt-state", |d| d.open_main = !d.open_main);
                    })
                    .build(cx),
            )
            .arrow(arrow)
            .open(st.open_main)
            .on_close(|g: &mut GalleryState, _| {
                mutate_doc::<TooltipDocState>(g, "tooltip", "tt-state", |d| d.open_main = false);
            })
            .build(cx),
        )
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(
                    Switch::new("tt-arr-sw", arrow)
                        .label("显示箭头 (arrow)")
                        .on_change(|g: &mut GalleryState| {
                            mutate_doc::<TooltipDocState>(g, "tooltip", "tt-state", |d| d.arrow = !d.arrow);
                        })
                        .build(cx),
                )
                .child(text("显示箭头 (arrow)").font(theme.font_sm()).color(theme.color_text_secondary)),
        );

    let pl_btn = |key: &str, lbl: &str, pl: Placement| {
        let is_open = st.active_place == Some(pl);
        let btn = Button::new(lbl)
            .key(format!("tt-pl-btn-{key}"))
            .size(ComponentSize::Small)
            .on_press(move |g: &mut GalleryState| {
                mutate_doc::<TooltipDocState>(g, "tooltip", "tt-state", |d| {
                    d.active_place = if d.active_place == Some(pl) { None } else { Some(pl) };
                });
            })
            .build(cx)
            .w(76.0);
        Tooltip::new(format!("tt-pl-{key}"), format!("prompt text ({pl:?})"), btn)
            .placement(pl)
            .arrow(arrow)
            .open(is_open)
            .on_close(|g: &mut GalleryState, _| {
                mutate_doc::<TooltipDocState>(g, "tooltip", "tt-state", |d| d.active_place = None);
            })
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

    // smooth-transition: TooltipGroup shared smooth glide across peer buttons
    let grp = TooltipGroup::new("tt-doc-shared-grp")
        .mouse_enter_delay(0.08)
        .mouse_leave_delay(0.16);
    let d_smooth = col()
        .gap(10.0)
        .items_center()
        .child(
            text("在同行或跨行按钮间连续悬停，共用同一个 Tooltip 气泡平滑滑行切换。")
                .font(theme.font_sm())
                .color(theme.color_text_secondary)
                .wrap(),
        )
        .child(
            row()
                .gap(8.0)
                .child(grp.tooltip("tt-grp-t1", "Hello, Ant Design! (Top 1)", Button::new("Top Left").key("tt-g-1").primary().build(cx)).placement(Placement::Top).build(cx))
                .child(grp.tooltip("tt-grp-t2", "Hello, Ant Design! (Top 2)", Button::new("Top Right").key("tt-g-2").primary().build(cx)).placement(Placement::Top).build(cx)),
        )
        .child(
            row()
                .gap(8.0)
                .child(grp.tooltip("tt-grp-b1", "Bottom Shared Tooltip A", Button::new("Bottom Left").key("tt-g-3").primary().build(cx)).placement(Placement::Bottom).build(cx))
                .child(grp.tooltip("tt-grp-b2", "Bottom Shared Tooltip B", Button::new("Bottom Right").key("tt-g-4").primary().build(cx)).placement(Placement::Bottom).build(cx)),
        );

    // shift + force-align
    let d_shift = row()
        .flex_wrap()
        .gap(16.0)
        .child(
            col()
                .key("tt-shift-pane")
                .w(280.0)
                .h(140.0)
                .padding(12.0)
                .radius(theme.border_radius_lg)
                .border(1.0, theme.color_border_secondary)
                .fill(theme.color_fill_alter)
                .justify_between()
                .child(
                    row().justify_between().child(
                        Tooltip::new(
                            "tt-shift-tip",
                            "Thanks for using antd! Clamped cleanly inside container bounds.",
                            Button::new("Shift Inside Bounds")
                                .key("tt-shift-btn")
                                .primary()
                                .size(ComponentSize::Small)
                                .on_press(|g: &mut GalleryState| {
                                    mutate_doc::<TooltipDocState>(g, "tooltip", "tt-state", |d| d.shift_open = !d.shift_open);
                                })
                                .build(cx),
                        )
                        .placement(Placement::TopLeft)
                        .boundary_key("tt-shift-pane")
                        .open(st.shift_open)
                        .on_close(|g: &mut GalleryState, _| {
                            mutate_doc::<TooltipDocState>(g, "tooltip", "tt-state", |d| d.shift_open = false);
                        })
                        .build(cx),
                    ),
                )
                .child(
                    text("boundary_key + anchored_fit 防止提示溢出边缘。")
                        .font(theme.font_sm())
                        .color(theme.color_text_secondary)
                        .wrap(),
                ),
        )
        .child(
            col()
                .w(260.0)
                .min_h(140.0)
                .padding(12.0)
                .gap(8.0)
                .radius(theme.border_radius_lg)
                .border(1.0, theme.color_border_secondary)
                .child(
                    row()
                        .flex_wrap()
                        .gap(8.0)
                        .child(
                            Button::new(if st.force_loaded { "Reset Layout" } else { "Load Content (+48px)" })
                                .key("tt-force-toggle")
                                .size(ComponentSize::Small)
                                .on_press(|g: &mut GalleryState| {
                                    mutate_doc::<TooltipDocState>(g, "tooltip", "tt-state", |d| d.force_loaded = !d.force_loaded);
                                })
                                .build(cx),
                        )
                        .child(
                            Button::new(if st.force_open { "Hide" } else { "Show Aligned" })
                                .key("tt-force-open-btn")
                                .size(ComponentSize::Small)
                                .on_press(|g: &mut GalleryState| {
                                    mutate_doc::<TooltipDocState>(g, "tooltip", "tt-state", |d| d.force_open = !d.force_open);
                                })
                                .build(cx),
                        ),
                )
                .children(st.force_loaded.then(|| {
                    el().key("tt-force-loaded")
                        .w_full()
                        .min_h(48.0)
                        .px(8.0)
                        .py(6.0)
                        .center_y()
                        .radius(theme.border_radius_sm)
                        .fill(theme.info.bg)
                        .child(
                            text("Async content loaded — trigger shifted down!")
                                .grow(1.0)
                                .min_w(0.0)
                                .font(theme.font_sm())
                                .color(theme.info.text)
                                .wrap(),
                        )
                }))
                .child(
                    Tooltip::new(
                        "tt-force-tip",
                        "Tooltip stays aligned with moved trigger",
                        Button::new("Trigger").key("tt-force-trig").build(cx),
                    )
                    .placement(Placement::Top)
                    .open(st.force_open)
                    .on_close(|g: &mut GalleryState, _| {
                        mutate_doc::<TooltipDocState>(g, "tooltip", "tt-state", |d| d.force_open = false);
                    })
                    .build(cx),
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
        let is_open = st.active_color.as_deref() == Some(name);
        let key_name = name.trim_start_matches('#');
        let nm = name.to_owned();
        let btn = Button::new(name)
            .key(format!("tt-clr-btn-{key_name}"))
            .size(ComponentSize::Small)
            .on_press(move |g: &mut GalleryState| {
                mutate_doc::<TooltipDocState>(g, "tooltip", "tt-state", |d| {
                    d.active_color = if d.active_color.as_deref() == Some(nm.as_str()) {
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
                .arrow(arrow)
                .open(is_open)
                .on_close(|g: &mut GalleryState, _| {
                    mutate_doc::<TooltipDocState>(g, "tooltip", "tt-state", |d| d.active_color = None);
                })
                .build(cx),
        );
    }

    // disabled + wrap-custom-component
    let custom_card = row()
        .px(12.0)
        .py(8.0)
        .gap(8.0)
        .center_y()
        .radius(theme.border_radius)
        .border(1.0, theme.color_border)
        .fill(theme.color_bg_container)
        .child(Tag::new("Custom Card").preset(PresetColor::Geekblue).build(cx))
        .child(text("Wrapped component").font(theme.font_base()).color(theme.color_text));

    let d_disabled = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Button::new(if st.disabled_tip { "Enable Tooltip" } else { "Disable Tooltip" })
                .key("tt-dis-toggle")
                .on_press(|g: &mut GalleryState| {
                    mutate_doc::<TooltipDocState>(g, "tooltip", "tt-state", |d| d.disabled_tip = !d.disabled_tip);
                })
                .build(cx),
        )
        .child(
            Tooltip::optional(
                "tt-dis-target",
                (!st.disabled_tip).then(|| Slot::from("Visible when tooltip is enabled")),
                Button::new("Hover target").key("tt-dis-btn").build(cx),
            )
            .gpu_popup(true)
            .build(cx),
        )
        .child(
            Tooltip::new("tt-wrap-custom", "Wrapped custom element tooltip", custom_card)
                .gpu_popup(true)
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("tt-basic", "基本提示、箭头开关与 12 方位锚定", "支持原生悬停提示与点击展示高对比 GPU 气泡（.anchored_fit 自动防裁切、Escape 关闭）。", "Tooltip::new(\"tt\", \"prompt text\", trigger).placement(Placement::Top).build(cx)", d_basic),
            CodeBoxSpec::new("tt-smooth-transition", "共享平滑过渡 (TooltipGroup)", "同一 TooltipGroup 下的多个触发器复用唯一气泡实体，悬停移动时平滑过渡至目标锚点。", "let grp = TooltipGroup::new(\"grp\");\ngrp.tooltip(\"a\", \"Prompt\", btn_a).build(cx);", d_smooth),
            CodeBoxSpec::new("tt-shift", "边缘偏移防裁切与异步重对齐 (shift / force-align)", "通过 boundary_key 限定碰撞容器边界；异步内容改变触发器坐标时自动保持居中对齐。", "Tooltip::new(\"t\", \"text\", btn).boundary_key(\"pane\").open(open).build(cx)", d_shift),
            CodeBoxSpec::new("tt-colorful", "多彩文字提示 (color)", "点击预设或自定义色按钮预览多彩 Tooltip，前景色按相对亮度自动适配高对比文字。", "Tooltip::new(\"tt-c\", \"prompt text\", trigger).color(PresetColor::Cyan.seed()).open(true).build(cx)", color_row),
            CodeBoxSpec::new("tt-disabled", "条件禁用与自定义包裹组件", "title 为 None 或 disabled(true) 时自动抑制提示；可包裹任意自定义复合容器节点。", "Tooltip::optional(\"t\", opt_title, child).build(cx)", d_disabled),
        ],
        vec![
            ApiRow::new("title", "提示内容插槽（空或 None 时自动抑制弹出）", "impl Into<Slot>", "-"),
            ApiRow::new("placement / boundary_key", "12 个弹出方位与碰撞约束容器键", "Placement / Option<String>", "Top / None"),
            ApiRow::new("TooltipGroup / group", "共享平滑过渡分组器", "TooltipGroup", "None"),
            ApiRow::new("color / arrow / arrow_point_at_center", "背景色 / 箭头显隐 / 箭头指向触发器中心", "Option<Color> / bool / bool", "spotlight / true / false"),
            ApiRow::new("disabled / click_toggle / parts", "禁用提示 / 非受控点击切换 / TooltipPart 定制", "bool / bool / PartModifiers", "false"),
        ],
        vec![
            TokenRow::new("color_bg_spotlight", "Tooltip 深色气泡底色", "Color", "rgba(0,0,0,0.85) / #424242"),
            TokenRow::new("maxWidth", "文字提示最大宽度", "f32", "250.0"),
            TokenRow::new("border_radius", "气泡圆角与 6px 8px 内边距", "f32", "6.0"),
        ],
    )
}
