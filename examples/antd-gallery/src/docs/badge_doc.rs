//! Dedicated 1:1 Official Ant Design v6.7.3 `Badge 徽标数` documentation page.

use antd_rune::data_display::avatar_badge::{
    Badge, BadgeRibbon, BadgeSize, BadgeStatus, parse_css_color,
};
use antd_rune::icons;
use antd_rune::layout::SpaceCompact;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct BadgeDocState {
    count: u32,
    show_dot: bool,
    show_standalone: bool,
}

impl Default for BadgeDocState {
    fn default() -> Self {
        Self {
            count: 5,
            show_dot: true,
            show_standalone: true,
        }
    }
}

fn sq_box(theme: &AntTheme) -> El {
    el().w(40.0)
        .h(40.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_text_placeholder)
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_badge(meta, s, cx)
}

pub fn doc_badge(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: BadgeDocState = read_doc(cx, "state");

    // 1. Basic (`demo/basic.tsx`)
    let d_basic = row()
        .gap(16.0)
        .flex_wrap()
        .center_y()
        .child(Badge::count(5, sq_box(theme)).key("bdg-doc-basic").build(cx))
        .child(Badge::count(0, sq_box(theme)).show_zero(true).build(cx))
        .child(
            Badge::count(0, sq_box(theme))
                .count_icon(&icons::CLOCK_CIRCLE)
                .color(hex(0xF5222D))
                .build(cx),
        );

    // 2. Standalone (`demo/no-wrapper.tsx`)
    let mut d_standalone = row()
        .gap(8.0)
        .center_y()
        .child(
            Switch::new("bdg-doc-st-sw", st.show_standalone)
                .label("Show badge counts")
                .on_change(|gs: &mut GalleryState| {
                    mutate_doc::<BadgeDocState>(gs, "badge", "state", |d| {
                        d.show_standalone = !d.show_standalone;
                    });
                })
                .build(cx),
        )
        .child(
            Badge::standalone(if st.show_standalone { 11 } else { 0 })
                .show_zero(true)
                .color(hex(0xFAAD14))
                .build(cx),
        )
        .child(Badge::standalone(if st.show_standalone { 25 } else { 0 }).build(cx));
    if st.show_standalone {
        d_standalone = d_standalone.child(
            Badge::standalone(0)
                .count_icon(&icons::CLOCK_CIRCLE)
                .color(hex(0xF5222D))
                .build(cx),
        );
    }
    let d_standalone = d_standalone.child(
        Badge::standalone(if st.show_standalone { 109 } else { 0 })
            .color(hex(0x52C41A))
            .build(cx),
    );

    // 3. Overflow & Size & Offset & Dot (`demo/overflow.tsx`, `demo/size.tsx`, `demo/offset.tsx`, `demo/dot.tsx`)
    let d_overflow_size = row()
        .gap(24.0)
        .flex_wrap()
        .center_y()
        .child(Badge::count(99, sq_box(theme)).build(cx))
        .child(Badge::count(100, sq_box(theme)).build(cx))
        .child(Badge::count(99, sq_box(theme)).overflow_count(10).build(cx))
        .child(Badge::count(1000, sq_box(theme)).overflow_count(999).build(cx))
        .child(Badge::count(5, sq_box(theme)).size(BadgeSize::Small).build(cx))
        .child(Badge::count(5, sq_box(theme)).offset(10.0, 10.0).build(cx))
        .child(Badge::dot(AntIcon::new(&icons::NOTIFICATION).size(16.0).build(cx)).build(cx))
        .child(Badge::dot(text("Link something").font(theme.font_base()).color(theme.link.base)).build(cx));

    // 4. Rolling digit change (`demo/change.tsx`)
    let d_change = col()
        .gap(8.0)
        .child(
            row()
                .gap(24.0)
                .center_y()
                .child(Badge::count(st.count, sq_box(theme)).key("bdg-doc-roll").build(cx))
                .child(
                    SpaceCompact::new()
                        .child(
                            Button::icon_only(&icons::MINUS)
                                .key("bdg-doc-dec")
                                .on_press(|gs: &mut GalleryState| {
                                    mutate_doc::<BadgeDocState>(gs, "badge", "state", |d| {
                                        d.count = d.count.saturating_sub(1);
                                    });
                                })
                                .build(cx),
                        )
                        .child(
                            Button::icon_only(&icons::PLUS)
                                .key("bdg-doc-inc")
                                .on_press(|gs: &mut GalleryState| {
                                    mutate_doc::<BadgeDocState>(gs, "badge", "state", |d| {
                                        d.count = d.count.saturating_add(1);
                                    });
                                })
                                .build(cx),
                        )
                        .child(
                            Button::icon_only(&icons::QUESTION_CIRCLE)
                                .key("bdg-doc-rand")
                                .on_press(|gs: &mut GalleryState| {
                                    mutate_doc::<BadgeDocState>(gs, "badge", "state", |d| {
                                        d.count = (d.count.wrapping_mul(17).wrapping_add(23)) % 100;
                                    });
                                })
                                .build(cx),
                        )
                        .build(cx),
                ),
        )
        .child(
            row()
                .gap(24.0)
                .center_y()
                .child(Badge::count(0, sq_box(theme)).key("bdg-doc-dot-sw").show_dot(st.show_dot).build(cx))
                .child(
                    Switch::new("bdg-doc-dot-tog", st.show_dot)
                        .label("Show badge dot")
                        .on_change(|gs: &mut GalleryState| {
                            mutate_doc::<BadgeDocState>(gs, "badge", "state", |d| {
                                d.show_dot = !d.show_dot;
                            });
                        })
                        .build(cx),
                ),
        );

    // 5. Status + Colorful presets & CSS colors (`demo/status.tsx`, `demo/colorful.tsx`)
    let preset_list = [
        (PresetColor::Pink, "pink"),
        (PresetColor::Red, "red"),
        (PresetColor::Yellow, "yellow"),
        (PresetColor::Orange, "orange"),
        (PresetColor::Cyan, "cyan"),
        (PresetColor::Green, "green"),
        (PresetColor::Blue, "blue"),
        (PresetColor::Purple, "purple"),
        (PresetColor::Geekblue, "geekblue"),
        (PresetColor::Magenta, "magenta"),
        (PresetColor::Volcano, "volcano"),
        (PresetColor::Gold, "gold"),
        (PresetColor::Lime, "lime"),
    ];
    let custom_specs = [
        "#f50",
        "rgb(45, 183, 245)",
        "hsl(102, 53%, 61%)",
        "hwb(205 6% 9%)",
    ];
    let d_status = col()
        .gap(8.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(Badge::status_dot(BadgeStatus::Success).build(cx))
                .child(Badge::status_dot(BadgeStatus::Error).build(cx))
                .child(Badge::status_dot(BadgeStatus::Default).build(cx))
                .child(Badge::status_dot(BadgeStatus::Processing).build(cx))
                .child(Badge::status_dot(BadgeStatus::Warning).build(cx)),
        )
        .child(
            col()
                .gap(8.0)
                .child(Badge::status(BadgeStatus::Success, "Success").build(cx))
                .child(Badge::status(BadgeStatus::Error, "Error").build(cx))
                .child(Badge::status(BadgeStatus::Default, "Default").build(cx))
                .child(Badge::status(BadgeStatus::Processing, "Processing").build(cx))
                .child(Badge::status(BadgeStatus::Warning, "Warning").build(cx)),
        );

    // 5. Colorful (`demo/colorful.tsx`)
    let d_colorful = col()
        .w_full()
        .gap(8.0)
        .child(Divider::new().text("Presets").orientation(DividerOrientation::Left).build(cx))
        .child(col().gap(8.0).children(preset_list.into_iter().map(|(p, n)| {
            Badge::preset_status(p, n).build(cx)
        })))
        .child(Divider::new().text("Custom").orientation(DividerOrientation::Left).build(cx))
        .child(col().gap(8.0).children(custom_specs.into_iter().map(|spec| {
            Badge::status(BadgeStatus::Default, spec)
                .color(parse_css_color(spec).unwrap_or(theme.primary.base))
                .build(cx)
        })));

    // 6. Ribbon (`demo/ribbon.tsx`)
    let ribbon_presets: [Option<PresetColor>; 8] = [
        None,
        Some(PresetColor::Pink),
        Some(PresetColor::Red),
        Some(PresetColor::Cyan),
        Some(PresetColor::Green),
        Some(PresetColor::Purple),
        Some(PresetColor::Volcano),
        Some(PresetColor::Magenta),
    ];
    let mut d_ribbon = col().w_full().gap(16.0);
    for (idx, preset_opt) in ribbon_presets.into_iter().enumerate() {
        let card = Card::new()
            .key(format!("bdg-doc-rib-card-{idx}"))
            .title("Pushes open the window")
            .size(ComponentSize::Small)
            .child(
                text("and raises the spyglass.")
                    .font(theme.font_base())
                    .color(theme.color_text),
            )
            .build(cx);
        let mut rib = BadgeRibbon::new("Hippies", card).key(format!("bdg-doc-rib-{idx}"));
        if let Some(p) = preset_opt {
            rib = rib.preset(p);
        }
        d_ribbon = d_ribbon.child(rib.build(cx));
    }

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("bdg-basic", "基本、自定义图标与 Title 提示", "展示数值角标、showZero、图标角标与悬停 title 气泡提示。", "Badge::count(5, child).title(\"Custom hover text\").build(cx)", d_basic),
            CodeBoxSpec::new("bdg-standalone", "独立使用 (no-wrapper)", "不包裹任何子元素时作为行内计数器独立显示。", "Badge::standalone(109).color(theme.success.base).build(cx)", d_standalone),
            CodeBoxSpec::new("bdg-overflow", "封顶数字、小尺寸、偏移与红点", "overflowCount 封顶、Small 尺寸、offset(dx, dy) 坐标偏移及红点标识。", "Badge::count(100, child).offset(10.0, 10.0).build(cx)", d_overflow_size),
            CodeBoxSpec::new("bdg-change", "动态数字滚动动画 (change)", "数字增减时按增/减方向逐位上下滚动切换，支持 dot 开关联动。", "Badge::count(count, child).key(\"roll\").show_zero(true).build(cx)", d_change),
            CodeBoxSpec::new("bdg-status", "状态点 (status)", "用于表示状态的小圆点，包括 Success / Error / Default / Processing / Warning。", "Badge::status(BadgeStatus::Processing, \"Processing\").build(cx)", d_status),
            CodeBoxSpec::new("bdg-colorful", "多彩徽标 (colorful)", "13 种预设色及 hex/rgb/hsl/hwb 颜色解析。", "Badge::preset_status(PresetColor::Pink, \"pink\").build(cx)", d_colorful),
            CodeBoxSpec::new("bdg-ribbon", "缎带 (Ribbon)", "卡片右上角或左上角折叠缎带装饰角标。", "BadgeRibbon::new(\"Hippies\", card).preset(PresetColor::Cyan).build(cx)", d_ribbon),
        ],
        vec![
            ApiRow::new("count / standalone / dot", "数值徽标 / 独立计数 / 小红点模式", "u32 / bool", "-"),
            ApiRow::new("show_zero / overflow_count", "数值为 0 时是否显示 / 封顶阈值（+）", "bool / u32", "false / 99"),
            ApiRow::new("offset / title", "角标位置偏移像素 / 悬停提示文本", "(f32, f32) / String", "(0,0) / None"),
            ApiRow::new("parts", "语义化结构样式覆盖", "PartModifiers<BadgePart>", "Default"),
        ],
        vec![
            TokenRow::new("indicatorHeight / indicatorHeightSM", "默认与小尺寸徽标高度", "f32", "20.0 / 14.0"),
            TokenRow::new("dotSize", "徽标小红点直径", "f32", "6.0"),
        ],
    )
}
