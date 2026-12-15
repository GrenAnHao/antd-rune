//! Dedicated 1:1 Official Ant Design v6.7.3 `Collapse 折叠面板` documentation page.

use antd_rune::data_display::collapse::{CollapsePart, CollapsibleType, ExpandIconPlacement};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct CollapseDocLocal {
    size: ComponentSize,
    icon_place: ExpandIconPlacement,
}

impl Default for CollapseDocLocal {
    fn default() -> Self {
        Self {
            size: ComponentSize::Middle,
            icon_place: ExpandIconPlacement::Start,
        }
    }
}

fn body_text(msg: &str, theme: &AntTheme) -> El {
    text(msg.to_owned())
        .font(theme.font_base())
        .color(theme.color_text_secondary)
        .wrap()
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_collapse(meta, s, cx)
}

pub fn doc_collapse(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let local: CollapseDocLocal = read_doc(cx, "state");

    let sample_text = "A dog is a type of domesticated animal. Known for its loyalty and faithfulness, it can be found as a welcome guest in many households across the world.";
    let sample_panels = || {
        vec![
            CollapsePanel::new("1", "This is panel header 1", body_text(sample_text, theme))
                .extra(AntIcon::new(&icons::SETTING).size(14.0).color(theme.color_text_tertiary).build(cx)),
            CollapsePanel::new(
                "2",
                "This is panel header 2",
                body_text("SeedToken -> MapToken -> AliasToken -> ComponentTokens deterministic derivation.", theme),
            ),
            CollapsePanel::new(
                "3",
                "This is panel header 3 (Disabled)",
                body_text("Disabled panel body.", theme),
            )
            .disabled(true),
        ]
    };

    // 1. Basic (demo/basic.tsx)
    let d_basic = Collapse::new("col-doc-bdr", s.collapse_keys.clone(), sample_panels())
        .on_toggle(|g: &mut GalleryState, k, _| Collapse::toggle_key(&mut g.collapse_keys, k, false))
        .build(cx);

    // 2. Accordion (demo/accordion.tsx)
    let d_accordion = Collapse::new(
        "col-doc-acc",
        vec!["a1".into()],
        vec![
            CollapsePanel::new(
                "a1",
                "Accordion Panel 1",
                body_text("手风琴模式下每次只展开一个面板，点击其他面板自动收起当前项。", theme),
            ),
            CollapsePanel::new(
                "a2",
                "Accordion Panel 2",
                body_text("固定拓扑高度揭露动画 + 零回弹平滑箭头旋转，收敛即 0-FPS 静止。", theme),
            ),
            CollapsePanel::new(
                "a3",
                "Accordion Panel 3 (No Arrow)",
                body_text("该项通过 CollapsePanel::show_arrow(false) 隐藏展开箭头。", theme),
            )
            .show_arrow(false),
        ],
    )
    .accordion(true)
    .build(cx);

    // 3. Size (demo/size.tsx)
    let sz_key = match local.size {
        ComponentSize::Small => "small",
        ComponentSize::Middle => "middle",
        ComponentSize::Large => "large",
    };
    let d_size = col()
        .w_full()
        .gap(12.0)
        .child(
            Segmented::new(
                "col-sz-seg",
                vec![
                    SegmentedOption::new("small", "Small"),
                    SegmentedOption::new("middle", "Middle"),
                    SegmentedOption::new("large", "Large"),
                ],
                sz_key,
            )
            .on_change(|g: &mut GalleryState, v, _| {
                mutate_doc::<CollapseDocLocal>(g, "collapse", "state", |d| {
                    d.size = match v {
                        "small" => ComponentSize::Small,
                        "large" => ComponentSize::Large,
                        _ => ComponentSize::Middle,
                    };
                });
            })
            .build(cx),
        )
        .child(
            Collapse::new(
                "col-doc-sz",
                vec!["s1".into()],
                vec![
                    CollapsePanel::new(
                        "s1",
                        "Size-aware Header 1",
                        body_text("Small (8/12px)、Middle (12/16px)、Large (16/20px) 三档官方尺寸。", theme),
                    ),
                    CollapsePanel::new(
                        "s2",
                        "Size-aware Header 2",
                        body_text("点击上方尺寸分段器实时查看内边距与字号变化。", theme),
                    ),
                ],
            )
            .size(local.size)
            .expand_icon_end(true)
            .build(cx),
        );

    // 4. Nested Mix (demo/mix.tsx)
    let nested_inner = Collapse::new(
        "col-doc-mix-inner",
        vec![],
        vec![CollapsePanel::new(
            "mix-in-1",
            "This is panel nest panel",
            body_text(sample_text, theme),
        )],
    )
    .build(cx);
    let d_mix = Collapse::new(
        "col-doc-mix",
        vec!["m1".into()],
        vec![
            CollapsePanel::new("m1", "This is panel header 1", nested_inner),
            CollapsePanel::new("m2", "This is panel header 2", body_text(sample_text, theme)),
            CollapsePanel::new("m3", "This is panel header 3", body_text(sample_text, theme)),
        ],
    )
    .build(cx);

    // 5. Borderless (demo/borderless.tsx)
    let d_borderless = Collapse::new(
        "col-doc-nobdr",
        vec!["nb1".into()],
        vec![
            CollapsePanel::new(
                "nb1",
                "Borderless 简洁风格 1",
                body_text("bordered(false) 移除外边框，仅保留柔和底色与底部分割线。", theme),
            ),
            CollapsePanel::new(
                "nb2",
                "Borderless 简洁风格 2",
                body_text("适合嵌入纯白卡片或侧边信息区域。", theme),
            ),
            CollapsePanel::new("nb3", "Borderless 简洁风格 3", body_text(sample_text, theme)),
        ],
    )
    .bordered(false)
    .build(cx);

    // 6. Ghost (demo/ghost.tsx)
    let d_ghost = Collapse::new(
        "col-doc-gh",
        vec!["gh1".into()],
        vec![
            CollapsePanel::new(
                "gh1",
                "Ghost 幽灵面板 1",
                body_text("透明背景且无外边框与分隔线，适合嵌入侧栏或轻量手风琴。", theme),
            ),
            CollapsePanel::new(
                "gh2",
                "Ghost 幽灵面板 2",
                body_text("点击头部实时平滑展开或收起。", theme),
            ),
        ],
    )
    .ghost(true)
    .build(cx);

    // 7. Custom panel icon & PartModifiers (demo/custom.tsx)
    let cust_parts = PartModifiers::<CollapsePart>::default()
        .map_part(CollapsePart::Root, |elem, th| elem.fill(th.color_bg_container));
    let d_custom = Collapse::new(
        "col-doc-custom",
        vec!["cu1".into()],
        vec![
            CollapsePanel::new("cu1", "This is panel header 1 (CaretRight)", body_text(sample_text, theme)),
            CollapsePanel::new("cu2", "This is panel header 2 (Slot title)", body_text(sample_text, theme)),
        ],
    )
    .bordered(false)
    .expand_icon(&icons::CARET_RIGHT)
    .parts(cust_parts)
    .build(cx);

    // 8. Expand Icon Placement (demo/icon.tsx & extra.tsx)
    let place_key = match local.icon_place {
        ExpandIconPlacement::Start => "start",
        ExpandIconPlacement::End => "end",
    };
    let gear = || {
        AntIcon::new(&icons::SETTING)
            .size(14.0)
            .color(theme.color_text_tertiary)
            .build(cx)
    };
    let d_icon_extra = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(text("箭头位置:").font(theme.font_sm()).color(theme.color_text_secondary))
                .child(
                    Segmented::new(
                        "col-icon-place-seg",
                        vec![
                            SegmentedOption::new("start", "Start"),
                            SegmentedOption::new("end", "End"),
                        ],
                        place_key,
                    )
                    .size(ComponentSize::Small)
                    .on_change(|g: &mut GalleryState, v, _| {
                        mutate_doc::<CollapseDocLocal>(g, "collapse", "state", |d| {
                            d.icon_place = if v == "end" {
                                ExpandIconPlacement::End
                            } else {
                                ExpandIconPlacement::Start
                            };
                        });
                    })
                    .build(cx),
                ),
        )
        .child(
            Collapse::new(
                "col-doc-extra",
                vec!["ex1".into()],
                vec![
                    CollapsePanel::new("ex1", "Panel Header 1 (Extra)", body_text(sample_text, theme)).extra(gear()),
                    CollapsePanel::new("ex2", "Panel Header 2 (Extra Slot)", body_text(sample_text, theme))
                        .extra_slot(Slot::render(|ctx| {
                            AntIcon::new(&icons::SETTING)
                                .size(14.0)
                                .color(ctx.theme().primary.base)
                                .build(ctx)
                        })),
                ],
            )
            .expand_icon_placement(local.icon_place)
            .build(cx),
        );

    // 9. No Arrow (demo/noarrow.tsx)
    let d_noarrow = Collapse::new(
        "col-doc-noarrow",
        vec!["na1".into()],
        vec![
            CollapsePanel::new("na1", "This is panel header with arrow icon", body_text(sample_text, theme)),
            CollapsePanel::new("na2", "This is panel header with no arrow icon", body_text(sample_text, theme))
                .show_arrow(false),
        ],
    )
    .build(cx);

    // 10. Collapsible trigger target (demo/collapsible.tsx)
    let d_collapsible = col()
        .w_full()
        .gap(10.0)
        .child(
            Collapse::new(
                "col-doc-trig-hdr",
                vec![],
                vec![CollapsePanel::new(
                    "ch1",
                    "This panel can only be collapsed by clicking text/header",
                    body_text(sample_text, theme),
                )
                .collapsible(CollapsibleType::Header)],
            )
            .build(cx),
        )
        .child(
            Collapse::new(
                "col-doc-trig-icon",
                vec![],
                vec![CollapsePanel::new(
                    "ci1",
                    "This panel can only be collapsed by clicking icon",
                    body_text(sample_text, theme),
                )
                .collapsible(CollapsibleType::Icon)],
            )
            .build(cx),
        )
        .child(
            Collapse::new(
                "col-doc-trig-dis",
                vec![],
                vec![CollapsePanel::new(
                    "cd1",
                    "This panel can't be collapsed (CollapsibleType::Disabled)",
                    body_text(sample_text, theme),
                )
                .collapsible(CollapsibleType::Disabled)],
            )
            .build(cx),
        );

    let d_icon_place_only = el()
        .w_full()
        .child(
            Collapse::new(
                "col-doc-icon-pos",
                vec!["ip1".into()],
                vec![
                    CollapsePanel::new("ip1", "ExpandIconPlacement::End", body_text(sample_text, theme)),
                    CollapsePanel::new("ip2", "ExpandIconPlacement::End 2", body_text(sample_text, theme)),
                ],
            )
            .expand_icon_placement(ExpandIconPlacement::End)
            .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("col-basic", "折叠面板 (多展开 / extra / disabled)", "支持同时展开多个面板，带附加设置图标与禁用态面板。", "Collapse::new(\"col\", s.keys.clone(), panels).on_toggle(...).build(cx)", d_basic),
            CodeBoxSpec::new("col-size", "面板尺寸 (Small / Middle / Large) 与右置箭头", "提供三档官方尺寸，并支持 .expand_icon_end(true) 将展开图标置于右侧。", "Collapse::new(\"col-sz\", keys, panels).size(ComponentSize::Small).expand_icon_end(true).build(cx)", d_size),
            CodeBoxSpec::new("col-accordion", "手风琴模式 (accordion)", "开启 .accordion(true) 后每次只允许打开一个面板，展开平滑无抖动。", "Collapse::new(\"acc\", vec![\"a1\".into()], panels).accordion(true).build(cx)", d_accordion),
            CodeBoxSpec::new("col-mix", "面板嵌套 (mix)", "对照官方 mix.tsx：在父级折叠面板内容区中嵌套子级 Collapse。", "CollapsePanel::new(\"m1\", \"Panel 1\", inner_collapse)", d_mix),
            CodeBoxSpec::new("col-borderless", "简洁风格 (borderless)", "对照官方 borderless.tsx：设置 .bordered(false) 呈现无边框简洁手风琴。", "Collapse::new(\"nb\", keys, panels).bordered(false).build(cx)", d_borderless),
            CodeBoxSpec::new("col-custom", "自定义面板与图标 (custom)", "对照官方 custom.tsx：替换默认右箭头为 CARET_RIGHT 实心三角并保留 0->90° 平滑旋转。", "Collapse::new(\"cu\", keys, panels).bordered(false).expand_icon(&icons::CARET_RIGHT).build(cx)", d_custom),
            CodeBoxSpec::new("col-icon", "图标位置 (ExpandIconPlacement)", "通过 .expand_icon_placement(Start | End) 将展开箭头停靠至行首或行末。", "Collapse::new(\"ip\", keys, panels).expand_icon_placement(ExpandIconPlacement::End).build(cx)", d_icon_place_only),
            CodeBoxSpec::new("col-noarrow", "隐藏箭头 (showArrow = false)", "对照官方 noarrow.tsx：单面板配置 .show_arrow(false) 隐藏展开图标。", "CollapsePanel::new(\"na2\", \"No arrow\", body).show_arrow(false)", d_noarrow),
            CodeBoxSpec::new("col-extra", "额外节点与图标位置切换 (extra)", "对照官方 extra.tsx：右侧附加 Setting 图标并可动态切换箭头位置。", "CollapsePanel::new(\"1\", \"Header\", body).extra(gear).extra_slot(...)", d_icon_extra),
            CodeBoxSpec::new("col-ghost", "幽灵折叠面板 (ghost)", "完全透明背景与无边框分隔线，适合嵌在深浅色卡片容器中。", "Collapse::new(\"col-gh\", keys, panels).ghost(true).build(cx)", d_ghost),
            CodeBoxSpec::new("col-collapsible", "可折叠触发区域 (collapsible)", "分别指定 Header 文本点击触发、Icon 仅箭头图标点击触发与 Disabled 不可折叠。", "CollapsePanel::new(\"ch1\", \"Header\", body).collapsible(CollapsibleType::Icon)", d_collapsible),
        ],
        vec![
            ApiRow::new("accordion", "手风琴模式（同一时刻最多展开一项）", "bool", "false"),
            ApiRow::new("bordered / ghost", "带边框风格 / 背景透明无边框", "bool", "true / false"),
            ApiRow::new("size", "尺寸规格（Small | Middle | Large）", "ComponentSize", "Middle"),
            ApiRow::new("expand_icon_placement", "展开图标位置（Start | End）", "ExpandIconPlacement", "Start"),
            ApiRow::new("expand_icon / expand_icon_render", "自定义图标源或上下文渲染函数", "IconSource / Fn(bool, &UiCtx)", "RIGHT"),
            ApiRow::new("collapsible", "可触发折叠的交互区域（Header | Icon | Disabled）", "Option<CollapsibleType>", "None"),
            ApiRow::new("parts", "语义化结构样式覆盖", "PartModifiers<CollapsePart>", "Default"),
            ApiRow::new("CollapsePanel::extra / extra_slot / show_arrow", "面板右附加节点、Slot 与是否显示箭头", "El / Slot / bool", "None / true"),
        ],
        vec![
            TokenRow::new("headerBg / headerPadding", "面板头部背景色与三档内边距", "Color / f32", "colorFillAlter / 12,16"),
            TokenRow::new("contentBg / contentPadding", "内容区背景与内边距", "Color / f32", "colorBgContainer / 16"),
            TokenRow::new("motionDurationMid", "高度展开收起与箭头旋转过渡时长", "Duration", "200ms"),
        ],
    )
}
