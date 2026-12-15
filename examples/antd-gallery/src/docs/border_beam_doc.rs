//! Dedicated 1:1 Official Ant Design v6.7.3 `BorderBeam 边框流光` documentation page.

use antd_rune::other::border_beam::{BorderBeam, BorderBeamItem, BorderBeamPart};
use antd_rune::prelude::*;
use rune::{Color, El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Default)]
struct BeamDocState {
    preset_key: usize,
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_border_beam(meta, s, cx)
}

pub fn doc_border_beam(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: BeamDocState = read_doc(cx, "state");

    // 1. Basic & Custom Container (`demo/basic.tsx`, `demo/custom-container.tsx`)
    let d_basic = row()
        .gap(16.0)
        .flex_wrap()
        .child(
            el().w_full().child(
                BorderBeam::new(
                    Card::new()
                        .key("bb-doc-basic-c")
                        .title("Workspace overview")
                        .child(
                            text("Review task status, deployment health, and recent automation activity in one panel.")
                                .font(theme.font_base())
                                .color(theme.color_text_secondary)
                                .wrap(),
                        )
                        .build(cx),
                )
                .key("bb-doc-basic")
                .build(cx),
            ),
        )
        .child(
            el().w_full().child(
                BorderBeam::new(
                    col().w_full()
                        .min_h(116.0)
                        .padding(20.0)
                        .radius(theme.border_radius_lg)
                        .fill(theme.color_bg_container)
                        .border(1.0, theme.color_border_secondary)
                        .child(
                            text("Custom bordered container wrapped in BorderBeam without Card chrome.")
                                .font(theme.font_base())
                                .color(theme.color_text)
                                .wrap(),
                        ),
                )
                .key("bb-doc-custom-cont")
                .build(cx),
            ),
        );

    // 2. Count & Items (`demo/count.tsx`)
    let d_count = col()
        .gap(14.0)
        .child(
            BorderBeam::new(
                Card::new()
                    .key("bb-doc-cnt3-c")
                    .title("Multiple beams (count = 3)")
                    .child(
                        text("Set count to distribute multiple beams evenly around the container border.")
                            .font(theme.font_base())
                            .color(theme.color_text_secondary)
                            .wrap(),
                    )
                    .build(cx),
            )
            .key("bb-doc-cnt3")
            .count(3)
            .build(cx),
        )
        .child(
            BorderBeam::new(
                Card::new()
                    .key("bb-doc-items-c")
                    .title("Configured beams (items)")
                    .child(
                        text("Use items to customize the color and perimeter length of each beam.")
                            .font(theme.font_base())
                            .color(theme.color_text_secondary)
                            .wrap(),
                    )
                    .build(cx),
            )
            .key("bb-doc-items")
            .items(vec![
                BorderBeamItem::new(theme.primary.base).size(48.0),
                BorderBeamItem::new(theme.success.base).size(72.0),
            ])
            .build(cx),
        );

    // 3. Customized Color Presets (`demo/customized-color.tsx`)
    let presets: [(&str, &str, &str, [(f32, Color); 3]); 4] = [
        (
            "Ocean",
            "Dashboard",
            "A calm blue-green accent that works well for data views and cloud tooling.",
            [
                (0.0, theme.primary.base),
                (0.52, theme.preset(PresetColor::Cyan).base),
                (1.0, theme.success.hover),
            ],
        ),
        (
            "Sunset",
            "Upgrade",
            "A warm highlight for upgrade prompts, featured cards, and marketing blocks.",
            [
                (0.0, theme.preset(PresetColor::Volcano).base),
                (0.49, theme.error.base),
                (1.0, theme.preset(PresetColor::Magenta).base),
            ],
        ),
        (
            "Aurora",
            "AI",
            "A vivid cool-toned beam suited for AI assistants, copilots, and automation panels.",
            [
                (0.0, theme.preset(PresetColor::Purple).base),
                (0.57, theme.preset(PresetColor::Cyan).base),
                (1.0, theme.info.hover),
            ],
        ),
        (
            "Ember",
            "Alert",
            "A high-energy warm gradient for important alerts, launch cards, and hot paths.",
            [
                (0.0, theme.preset(PresetColor::Volcano).base),
                (0.46, theme.error.hover),
                (1.0, theme.warning.hover),
            ],
        ),
    ];
    let p_idx = st.preset_key % presets.len();
    let (p_name, p_usage, p_desc, p_stops) = presets[p_idx];
    let d_color = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "bb-doc-col-seg",
                presets
                    .iter()
                    .enumerate()
                    .map(|(i, (name, _, _, _))| SegmentedOption::new(i.to_string(), *name))
                    .collect(),
                p_idx.to_string(),
            )
            .on_change(|gs: &mut GalleryState, val, _| {
                if let Ok(i) = val.parse::<usize>() {
                    mutate_doc::<BeamDocState>(gs, "border-beam", "state", |d| d.preset_key = i);
                }
            })
            .build(cx),
        )
        .child(
            BorderBeam::new(
                Card::new()
                    .key("bb-doc-preset-c")
                    .title(p_name)
                    .extra(Tag::new(p_usage).variant(TagVariant::Filled).build(cx))
                    .child(text(p_desc).font(theme.font_base()).color(theme.color_text_secondary).wrap())
                    .build(cx),
            )
            .key("bb-doc-preset")
            .color_stops(p_stops)
            .build(cx),
        );

    // 4. Duration, Size, LineWidth, Delay & Reverse (`demo/duration.tsx`, `demo/size.tsx`, `demo/line-width.tsx`)
    let d_metrics = col()
        .gap(12.0)
        .child(
            row()
                .gap(12.0)
                .flex_wrap()
                .children([(3.0, "Fast"), (6.0, "Default"), (12.0, "Slow")].into_iter().map(|(secs, lbl)| {
                    el().w(210.0).child(
                        BorderBeam::new(
                            Card::new()
                                .key(format!("bb-dur-c-{lbl}"))
                                .title(lbl)
                                .extra(Tag::new(format!("{secs:.0}s")).variant(TagVariant::Filled).build(cx))
                                .child(text("Arc duration pacing").font(theme.font_sm()).color(theme.color_text_secondary))
                                .build(cx),
                        )
                        .key(format!("bb-dur-{lbl}"))
                        .duration(secs)
                        .build(cx),
                    )
                })),
        )
        .child(
            row()
                .gap(12.0)
                .flex_wrap()
                .child(
                    el().w(210.0).child(
                        BorderBeam::new(
                            Card::new()
                                .key("bb-sz-compact-c")
                                .title("Compact 56px")
                                .child(text("Short 56px arc").font(theme.font_sm()).color(theme.color_text_secondary))
                                .build(cx),
                        )
                        .key("bb-sz-compact")
                        .size(56.0)
                        .reverse(true)
                        .build(cx),
                    ),
                )
                .child(
                    el().w(210.0).child(
                        BorderBeam::new(
                            Card::new()
                                .key("bb-lw-c")
                                .title("LineWidth 2.5px + Delay")
                                .child(text("2.5px border beam").font(theme.font_sm()).color(theme.color_text_secondary))
                                .build(cx),
                        )
                        .key("bb-lw")
                        .line_width(2.5)
                        .delay(1.2)
                        .size(160.0)
                        .build(cx),
                    ),
                ),
        );

    // 5. Hover & Non-Uniform Radius (`demo/hover.tsx`, `demo/non-uniform-radius.tsx`)
    let d_hover_radius = row()
        .gap(16.0)
        .flex_wrap()
        .child(
            el().w(300.0).child(
                BorderBeam::new(
                    Card::new()
                        .key("bb-hover-c")
                        .title("Hover over the card")
                        .child(text("Appears on hover and rests at 0 FPS otherwise.").font(theme.font_base()).color(theme.color_text_secondary).wrap())
                        .build(cx),
                )
                .key("bb-hover")
                .hover_only(true)
                .build(cx),
            ),
        )
        .child(
            el().w(300.0).child(
                BorderBeam::new(
                    el().w_full()
                        .padding(16.0)
                        .corners([20.0, 20.0, 0.0, 0.0])
                        .fill(theme.color_bg_container)
                        .border(1.0, theme.color_border_secondary)
                        .child(text("Non-uniform 20px 20px 0 0 corner radii").font(theme.font_base()).color(theme.color_text).wrap()),
                )
                .key("bb-nonuni")
                .radii([20.0, 20.0, 0.0, 0.0])
                .parts(PartModifiers::<BorderBeamPart>::default())
                .build(cx),
            ),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("bb-basic", "基本流光与自定义容器 (basic & custom-container)", "用 GPU 圆角矩形周长追踪着色器沿着容器边缘平滑渲染亮边光束。", "BorderBeam::new(card).build(cx)", d_basic),
            CodeBoxSpec::new("bb-count", "多光束分布与独立参数配置 (count & items)", "支持通过 count 均分多段流光或使用 items 独立定制色彩与弧长。", "BorderBeam::new(card).items(vec![BorderBeamItem::new(c).size(48.0)]).build(cx)", d_count),
            CodeBoxSpec::new("bb-customized-color", "渐变停靠点与主题预设 (customized-color)", "传入多段 (percent, Color) 停靠点平滑采样光束光谱。", "BorderBeam::new(card).color_stops([(0.0, c1), (0.5, c2), (1.0, c3)]).build(cx)", d_color),
            CodeBoxSpec::new("bb-metrics", "时长、光束长度、线宽、延迟与反向 (duration / size / lineWidth)", "调节周期秒数、弧长像素、线宽、相位延迟与 reverse 逆时针运动。", "BorderBeam::new(card).duration(3.0).size(160.0).line_width(2.5).build(cx)", d_metrics),
            CodeBoxSpec::new("bb-hover-radius", "悬停触发与异形圆角贴合 (hover & non-uniform-radius)", "hover_only 模式闲置时完全静止 0 FPS；支持四角独立圆角半径追踪。", "BorderBeam::new(panel).hover_only(true).radii([20.0, 20.0, 0.0, 0.0]).build(cx)", d_hover_radius),
        ],
        vec![
            ApiRow::new("count / items", "均分流光数量 / 每束流光独立颜色与像素长度", "usize / Vec<BorderBeamItem>", "1 / []"),
            ApiRow::new("color_stops", "自定义多点渐变色标", "Vec<(f32, Color)>", "-"),
            ApiRow::new("size / line_width / duration", "光束可见弧长、边框线宽与循环秒数", "f32 / f32 / f64", "100.0 / 1.5 / 6.0"),
            ApiRow::new("delay / reverse / hover_only", "相位延迟、逆时针转向与悬停激活模式", "f64 / bool / bool", "0.0 / false / false"),
            ApiRow::new("radii / parts", "四角独立圆角半径与语义化部位扩展", "[f32; 4] / PartModifiers<BorderBeamPart>", "LG"),
        ],
        vec![
            TokenRow::new("sizeBeam", "默认光束可见像素长度", "f32", "100.0"),
        ],
    )
}
