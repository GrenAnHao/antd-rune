//! Dedicated doc page for Ant Design `Popover`: basic, 4 trigger modes with hover-bridge delays,
//! 12-way placement, viewport/container `shift`, and nested `hover-with-click` coordination.

use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Default)]
struct PopoverDocState {
    arrow_off: bool,
    open_main: bool,
    active_place: Option<Placement>,
    shift_open: bool,
    hwc_hover: bool,
    hwc_click: bool,
}

impl PopoverDocState {
    fn read(cx: &UiCtx) -> Self {
        read_doc(cx, "pop-state")
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = PopoverDocState::read(cx);
    let arrow = !st.arrow_off;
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
                    .on_press(|g: &mut GalleryState| {
                        mutate_doc::<PopoverDocState>(g, "popover", "pop-state", |d| d.open_main = false);
                    })
                    .build(cx),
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
                    .on_press(|g: &mut GalleryState| {
                        mutate_doc::<PopoverDocState>(g, "popover", "pop-state", |d| d.open_main = !d.open_main);
                    })
                    .build(cx),
                content,
            )
            .title("Title · 气泡卡片标题")
            .width(256.0)
            .open(st.open_main)
            .on_close(|g: &mut GalleryState, _| {
                mutate_doc::<PopoverDocState>(g, "popover", "pop-state", |d| d.open_main = false);
            })
            .build(cx),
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
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(
                    Switch::new("pop-arr-sw", arrow)
                        .label("显示指示箭头 (arrow)")
                        .on_change(|g: &mut GalleryState| {
                            mutate_doc::<PopoverDocState>(g, "popover", "pop-state", |d| d.arrow_off = !d.arrow_off);
                        })
                        .build(cx),
                )
                .child(text("显示箭头 (arrow)").font(theme.font_sm()).color(theme.color_text_secondary)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    Popover::new(
                        "pop-trig-hover",
                        Button::new("Hover me").key("pop-t-hov-btn").build(cx),
                        trigger_body("悬停自动展开，穿过间隙移动至卡片内部保持不闪烁。"),
                    )
                    .title("Hover Trigger + Bridge")
                    .arrow(arrow)
                    .trigger_mode(PopoverTrigger::Hover)
                    .build(cx),
                )
                .child(
                    Popover::new(
                        "pop-trig-focus",
                        Button::new("Focus me").key("pop-t-foc-btn").build(cx),
                        trigger_body("键盘聚焦展开的气泡卡片内容。"),
                    )
                    .title("Focus Trigger")
                    .arrow(arrow)
                    .trigger_mode(PopoverTrigger::Focus)
                    .build(cx),
                )
                .child(
                    Popover::new(
                        "pop-trig-click",
                        Button::new("Click me").key("pop-t-clk-btn").build(cx),
                        trigger_body("非受控点击切换，Escape 或点击遮罩关闭。"),
                    )
                    .title("Click Trigger")
                    .arrow(arrow)
                    .trigger_mode(PopoverTrigger::Click)
                    .build(cx),
                )
                .child(
                    Popover::new(
                        "pop-trig-ctx",
                        Button::new("Right click me").key("pop-t-ctx-btn").build(cx),
                        trigger_body("右键上下文触发卡片。"),
                    )
                    .title("ContextMenu Trigger")
                    .arrow(arrow)
                    .trigger_mode(PopoverTrigger::ContextMenu)
                    .build(cx),
                ),
        );

    let place_btn = |key: &str, lbl: &str, pl: Placement| {
        let is_open = st.active_place == Some(pl);
        let btn = Button::new(lbl)
            .key(format!("pop-pl-btn-{key}"))
            .size(ComponentSize::Small)
            .on_press(move |g: &mut GalleryState| {
                mutate_doc::<PopoverDocState>(g, "popover", "pop-state", |d| {
                    d.active_place = if d.active_place == Some(pl) { None } else { Some(pl) };
                });
            })
            .build(cx)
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
        .arrow(arrow)
        .open(is_open)
        .on_close(|g: &mut GalleryState, _| {
            mutate_doc::<PopoverDocState>(g, "popover", "pop-state", |d| d.active_place = None);
        })
        .build(cx)
    };

    let d_placement = col()
        .w_full()
        .items_center()
        .gap(8.0)
        .child(row().gap(8.0).child(place_btn("tl", "TL", Placement::TopLeft)).child(place_btn("top", "Top", Placement::Top)).child(place_btn("tr", "TR", Placement::TopRight)))
        .child(
            row()
                .w(360.0)
                .justify_between()
                .child(col().gap(8.0).child(place_btn("lt", "LT", Placement::LeftTop)).child(place_btn("left", "Left", Placement::Left)).child(place_btn("lb", "LB", Placement::LeftBottom)))
                .child(col().gap(8.0).child(place_btn("rt", "RT", Placement::RightTop)).child(place_btn("right", "Right", Placement::Right)).child(place_btn("rb", "RB", Placement::RightBottom))),
        )
        .child(row().gap(8.0).child(place_btn("bl", "BL", Placement::BottomLeft)).child(place_btn("bot", "Bottom", Placement::Bottom)).child(place_btn("br", "BR", Placement::BottomRight)));

    // shift clamping inside container
    let d_shift = col()
        .key("pop-shift-box")
        .w(320.0)
        .h(160.0)
        .padding(12.0)
        .radius(theme.border_radius_lg)
        .border(1.0, theme.color_border_secondary)
        .fill(theme.color_fill_alter)
        .justify_between()
        .child(
            Popover::new(
                "pop-shift-card",
                Button::new("Boundary Shift")
                    .key("pop-shift-btn")
                    .primary()
                    .size(ComponentSize::Small)
                    .on_press(|g: &mut GalleryState| {
                        mutate_doc::<PopoverDocState>(g, "popover", "pop-state", |d| d.shift_open = !d.shift_open);
                    })
                    .build(cx),
                text("Automatically shifted and flipped to stay inside pop-shift-box.")
                    .font(theme.font_base())
                    .color(theme.color_text)
                    .wrap(),
            )
            .title("Boundary Adjusted")
            .placement(Placement::TopLeft)
            .boundary_key("pop-shift-box")
            .open(st.shift_open)
            .on_close(|g: &mut GalleryState, _| {
                mutate_doc::<PopoverDocState>(g, "popover", "pop-state", |d| d.shift_open = false);
            })
            .build(cx),
        )
        .child(text("通过 .boundary_key(\"pop-shift-box\") 演示视口与局部边界自动防裁切。").font(theme.font_sm()).color(theme.color_text_secondary).wrap());

    // nested hover-with-click
    let click_pop = Popover::new(
        "pop-hwc-click",
        Button::new("Hover and click").key("pop-hwc-btn").build(cx),
        col()
            .gap(8.0)
            .child(text("This is click content.").font(theme.font_base()).color(theme.color_text))
            .child(
                Button::new("Close")
                    .key("pop-hwc-close")
                    .size(ComponentSize::Small)
                    .link_btn()
                    .on_press(|g: &mut GalleryState| {
                        mutate_doc::<PopoverDocState>(g, "popover", "pop-state", |d| {
                            d.hwc_click = false;
                            d.hwc_hover = false;
                        });
                    })
                    .build(cx),
            ),
    )
    .title("Click title")
    .trigger_mode(PopoverTrigger::Click)
    .open(st.hwc_click)
    .on_open_change(|g: &mut GalleryState, open, _| {
        mutate_doc::<PopoverDocState>(g, "popover", "pop-state", |d| {
            d.hwc_hover = false;
            d.hwc_click = open;
        });
    })
    .build(cx);

    let d_hover_click = Popover::new(
        "pop-hwc-hover",
        click_pop,
        text("This is hover content.").font(theme.font_base()).color(theme.color_text),
    )
    .title("Hover title")
    .width(260.0)
    .trigger_mode(PopoverTrigger::Hover)
    .open(st.hwc_hover)
    .on_open_change(|g: &mut GalleryState, open, _| {
        mutate_doc::<PopoverDocState>(g, "popover", "pop-state", |d| {
            d.hwc_hover = open;
            if open {
                d.hwc_click = false;
            }
        });
    })
    .build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("pop-basic", "基本气泡卡片与浮层内关闭", "触发器紧贴按钮零漂移，支持多行折行、文本选择、浮层内 Close 按钮与 Escape 退出。", "Popover::new(\"pop\", trigger, content).title(\"Title\").width(256.0).open(open).build(cx)", d_basic),
            CodeBoxSpec::new("pop-triggers", "触发方式与 Hover 间隙桥接", "支持 Click / Hover / Focus / ContextMenu 四种交互方式，悬停跨间隙移动不闪烁。", "Popover::new(\"pop\", trigger, content).trigger_mode(PopoverTrigger::Hover).build(cx)", d_triggers),
            CodeBoxSpec::new("pop-placement", "12 种锚定方位 (Placement)", "点击任意方位按钮预览对应箭头方向与 .anchored_fit(...) 贴边自适应。", "Popover::new(\"pop\", trigger, content).placement(Placement::TopRight).build(cx)", d_placement),
            CodeBoxSpec::new("pop-shift", "边缘偏移防裁切 (shift)", "限定 .boundary_key(\"pop-shift-box\") 自动翻转与平移以保证不超出边界。", "Popover::new(\"pop\", trigger, content).boundary_key(\"box\").open(open).build(cx)", d_shift),
            CodeBoxSpec::new("pop-hover-with-click", "悬停与点击嵌套协同", "外层 Hover Popover 包裹内层 Click Popover，悬停预览、点击切换互斥操作层。", "Popover::new(\"hov\", Popover::new(\"clk\", btn, c2).trigger_mode(Click).build(cx), c1).trigger_mode(Hover).build(cx)", d_hover_click),
        ],
        vec![
            ApiRow::new("title / width", "卡片标题插槽与定宽（最小 177px）", "impl Into<Slot> / f32", "None / 240.0"),
            ApiRow::new("placement / boundary_key", "12 种气泡锚定位置与边界约束键", "Placement / Option<String>", "Top / None"),
            ApiRow::new("trigger_mode / trigger_modes", "触发方式（Click | Hover | Focus | ContextMenu）", "PopoverTrigger", "Click"),
            ApiRow::new("arrow / arrow_point_at_center", "指示箭头显隐与中心对齐", "bool / bool", "true / false"),
            ApiRow::new("open / on_open_change / parts", "受控状态 / 打开变化回调 / PopoverPart 定制", "Option<bool> / Fn / PartModifiers", "None"),
        ],
        vec![
            TokenRow::new("titleMinWidth", "气泡卡片标题区最小宽度", "f32", "177.0"),
            TokenRow::new("color_bg_elevated", "气泡卡片浮层底色", "Color", "#FFFFFF / #1F1F1F"),
            TokenRow::new("border_radius_lg", "气泡卡片圆角", "f32", "8.0"),
        ],
    )
}
