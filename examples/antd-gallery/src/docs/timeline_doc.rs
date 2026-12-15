//! Dedicated 1:1 Official Ant Design v6.7.3 `Timeline 时间轴` documentation page.

use antd_rune::data_display::segmented_timeline::{
    Timeline, TimelineColor, TimelineItem, TimelineMode, TimelineOrientation, TimelinePart,
    TimelineTitleSpan, TimelineVariant,
};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct TimelineDocState {
    reverse: bool,
    variant: TimelineVariant,
    horiz_mode: TimelineMode,
    alt_mode: TimelineMode,
    span_mode: String,
}

impl Default for TimelineDocState {
    fn default() -> Self {
        Self {
            reverse: false,
            variant: TimelineVariant::Outlined,
            horiz_mode: TimelineMode::Left,
            alt_mode: TimelineMode::Alternate,
            span_mode: "px".into(),
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_timeline(meta, s, cx)
}

pub fn doc_timeline(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: TimelineDocState = read_doc(cx, "state");

    // 1. Basic & Color (`demo/basic.tsx`, `demo/color.tsx`)
    let d_basic = Timeline::new(vec![
        TimelineItem::new("Create a services site 2026-09-01").color(TimelineColor::Green),
        TimelineItem::new("Solve initial network problems 2026-09-01").color(TimelineColor::Green),
        TimelineItem::new("Network anomaly testing & alert recovery").color(TimelineColor::Red),
        TimelineItem::new("Technical verification & rollout").color(TimelineColor::Blue),
        TimelineItem::new("Archived baseline snapshot").color(TimelineColor::Gray),
        TimelineItem::new("Custom brand milestone").color(TimelineColor::Custom(PresetColor::Purple.seed())),
    ])
    .key("tl-doc-basic")
    .build(cx);

    // 2. Variant (`demo/variant.tsx`)
    let d_variant = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "tl-var-seg",
                vec![
                    SegmentedOption::new("outlined", "Outlined"),
                    SegmentedOption::new("filled", "Filled"),
                ],
                if st.variant == TimelineVariant::Filled { "filled" } else { "outlined" },
            )
            .on_change(|gs: &mut GalleryState, val, _| {
                mutate_doc::<TimelineDocState>(gs, "timeline", "state", |t| {
                    t.variant = if val == "filled" { TimelineVariant::Filled } else { TimelineVariant::Outlined };
                });
            })
            .build(cx),
        )
        .child(
            Timeline::new(vec![
                TimelineItem::new("Design tokens aligned").color(TimelineColor::Blue),
                TimelineItem::new("GPU shaders verified").color(TimelineColor::Green),
                TimelineItem::new("Fallback gate flagged").color(TimelineColor::Red),
            ])
            .key("tl-doc-variant")
            .variant(st.variant)
            .build(cx),
        );

    // 3. Horizontal (`demo/horizontal.tsx`)
    let d_horiz = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "tl-h-seg",
                vec![
                    SegmentedOption::new("start", "Start"),
                    SegmentedOption::new("alternate", "Alternate"),
                    SegmentedOption::new("end", "End"),
                ],
                match st.horiz_mode {
                    TimelineMode::Left => "start",
                    TimelineMode::Alternate => "alternate",
                    TimelineMode::Right => "end",
                },
            )
            .on_change(|gs: &mut GalleryState, val, _| {
                mutate_doc::<TimelineDocState>(gs, "timeline", "state", |t| {
                    t.horiz_mode = match val {
                        "start" => TimelineMode::START,
                        "end" => TimelineMode::END,
                        _ => TimelineMode::Alternate,
                    };
                });
            })
            .build(cx),
        )
        .child(
            Timeline::new(vec![
                TimelineItem::new("Init").title("09:00").color(TimelineColor::Green),
                TimelineItem::new("Build").title("11:30").color(TimelineColor::Blue),
                TimelineItem::new("Verify").title("14:00").color(TimelineColor::Blue),
                TimelineItem::new("Release").title("17:00").color(TimelineColor::Gray),
            ])
            .key("tl-doc-horiz")
            .orientation(TimelineOrientation::Horizontal)
            .mode(st.horiz_mode)
            .build(cx),
        );

    // 4. Pending & Reverse (`demo/pending.tsx`)
    let d_pending = col()
        .gap(12.0)
        .child(
            Timeline::new(vec![
                TimelineItem::new("Create a services site 2026-09-01").color(TimelineColor::Green),
                TimelineItem::new("Solve initial network problems 2026-09-01").color(TimelineColor::Blue),
                TimelineItem::new("Technical testing 2026-09-01").color(TimelineColor::Blue),
            ])
            .key("tl-doc-pending")
            .pending("Recording...")
            .reverse(st.reverse)
            .build(cx),
        )
        .child(
            row().child(
                Button::new("Toggle Reverse")
                    .key("tl-doc-rev-btn")
                    .primary()
                    .size(ComponentSize::Small)
                    .on_press(|gs: &mut GalleryState| {
                        mutate_doc::<TimelineDocState>(gs, "timeline", "state", |t| t.reverse = !t.reverse);
                    })
                    .build(cx),
            ),
        );

    // 5. Custom dot & dashed rail (`demo/custom.tsx`)
    let clock_dot = AntIcon::new(&icons::CLOCK_CIRCLE).size(15.0).color(theme.error.base).build(cx);
    let d_custom = Timeline::new(vec![
        TimelineItem::new("Create a services site 2026-09-01"),
        TimelineItem::new("Solve initial network problems 2026-09-01").dashed_rail(true),
        TimelineItem::new("Technical testing 2026-09-01").dot(clock_dot).color(TimelineColor::Red),
        TimelineItem::new("Network problems being solved 2026-09-01"),
    ])
    .key("tl-doc-custom")
    .build(cx);

    // 6. Alternate & End (`demo/alternate.tsx`, `demo/end.tsx`)
    let d_alternate = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "tl-alt-seg",
                vec![
                    SegmentedOption::new("left", "Start"),
                    SegmentedOption::new("alternate", "Alternate"),
                    SegmentedOption::new("right", "End"),
                ],
                match st.alt_mode {
                    TimelineMode::Left => "left",
                    TimelineMode::Alternate => "alternate",
                    TimelineMode::Right => "right",
                },
            )
            .on_change(|gs: &mut GalleryState, val, _| {
                mutate_doc::<TimelineDocState>(gs, "timeline", "state", |t| {
                    t.alt_mode = match val {
                        "left" => TimelineMode::START,
                        "right" => TimelineMode::END,
                        _ => TimelineMode::Alternate,
                    };
                });
            })
            .build(cx),
        )
        .child(
            Timeline::new(vec![
                TimelineItem::new("Create a services site").title("09:00").color(TimelineColor::Green),
                TimelineItem::new("Solve initial network problems").title("11:30").color(TimelineColor::Blue),
                TimelineItem::new("Sed ut perspiciatis unde omnis iste natus error sit voluptatem.")
                    .dot(AntIcon::new(&icons::CLOCK_CIRCLE).size(15.0).color(theme.error.base).build(cx))
                    .color(TimelineColor::Red),
                TimelineItem::new("Network problems being solved").title("16:40").color(TimelineColor::Green),
            ])
            .key("tl-doc-alt")
            .mode(st.alt_mode)
            .build(cx),
        );

    let d_end = Timeline::new(vec![
        TimelineItem::new("Create a services site 2026-09-01").color(TimelineColor::Green),
        TimelineItem::new("Solve initial network problems 2026-09-01").color(TimelineColor::Blue),
        TimelineItem::new("Network problems being solved 2026-09-01").color(TimelineColor::Red),
    ])
    .key("tl-doc-end")
    .mode(TimelineMode::END)
    .build(cx);

    // 7. Title & TitleSpan (`demo/title.tsx`, `demo/title-span.tsx`)
    let d_title = Timeline::new(vec![
        TimelineItem::new("Create a services").title("2026-09-01"),
        TimelineItem::new("Solve initial network problems").title("2026-09-01 09:12:11"),
        TimelineItem::new("Technical testing").color(TimelineColor::Green),
        TimelineItem::new("Network problems being solved").title("2026-09-01 16:00:00"),
    ])
    .key("tl-doc-title")
    .label_column(true)
    .build(cx);

    let span_val = match st.span_mode.as_str() {
        "pct" => TimelineTitleSpan::Percent(30.0),
        "cols" => TimelineTitleSpan::Cols(6),
        _ => TimelineTitleSpan::Px(130.0),
    };
    let d_title_span = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "tl-span-seg",
                vec![
                    SegmentedOption::new("px", "Px(130)"),
                    SegmentedOption::new("pct", "Percent(30%)"),
                    SegmentedOption::new("cols", "Cols(6/24)"),
                ],
                st.span_mode,
            )
            .on_change(|gs: &mut GalleryState, val, _| {
                mutate_doc::<TimelineDocState>(gs, "timeline", "state", |t| t.span_mode = val.to_owned());
            })
            .build(cx),
        )
        .child(
            Timeline::new(vec![
                TimelineItem::new("Create services cluster").title("09:12:11"),
                TimelineItem::new("Deploy shard replicas").title("11:45:00"),
                TimelineItem::new("Rollout health passed").title("16:20:05"),
            ])
            .key("tl-doc-span")
            .title_span(span_val)
            .build(cx),
        );

    // 8. Semantic (`demo/semantic.tsx`)
    let mut parts = PartModifiers::default();
    parts.push_part(TimelinePart::Rail, |el, t| el.fill(t.primary.border_hover));
    parts.push_part(TimelinePart::Title, |el, t| el.color(t.primary.base));
    let d_semantic = Timeline::new(vec![
        TimelineItem::new("Semantic styled rail & title node").title("Stage 1"),
        TimelineItem::new("Custom theme-token colored title").title("Stage 2"),
    ])
    .key("tl-doc-sem")
    .label_column(true)
    .parts(parts)
    .build(cx);

    let demos = vec![
        CodeBoxSpec::new("tl-basic", "基本用法与圆点色彩 (basic & color)", "垂直展示一系列信息，不同节点色彩表达成功、警告/异常、进行中或次要历史。", "Timeline::new(items).build(cx)", d_basic),
        CodeBoxSpec::new("tl-variant", "变体样式 (variant)", "支持 Outlined 空心环点与 Filled 实心圆点切换。", "Timeline::new(items).variant(TimelineVariant::Filled).build(cx)", d_variant),
        CodeBoxSpec::new("tl-horizontal", "水平时间轴 (horizontal)", "通过 orientation(Horizontal) 水平展开，支持 Start / Alternate / End 对齐。", "Timeline::new(items).orientation(TimelineOrientation::Horizontal).build(cx)", d_horiz),
        CodeBoxSpec::new("tl-pending", "最后一个及排序方向 (pending)", "pending 自动附加旋转加载尾节点与虚线连接轨，reverse 反转排序。", "Timeline::new(items).pending(\"Recording...\").reverse(reverse).build(cx)", d_pending),
        CodeBoxSpec::new("tl-custom", "自定义时间轴点与虚线轨 (custom)", "可传入自定义图标 dot 及 dashed_rail(true) 渲染虚线连接线段。", "TimelineItem::new(\"...\").dot(clock).dashed_rail(true)", d_custom),
        CodeBoxSpec::new("tl-alternate", "交替展现 (alternate)", "内容在时间轴两侧交替分布，适用于对称型历史事件。", "Timeline::new(items).mode(TimelineMode::Alternate).build(cx)", d_alternate),
        CodeBoxSpec::new("tl-end", "轴点在右侧 (end / Right)", "通过 TimelineMode::END 将时间轴节点对齐在右侧。", "Timeline::new(items).mode(TimelineMode::END).build(cx)", d_end),
        CodeBoxSpec::new("tl-title", "标签标题列 (title)", "使用 title 与 label_column(true) 在左侧独立列展示时间标签。", "Timeline::new(items).label_column(true).build(cx)", d_title),
        CodeBoxSpec::new("tl-title-span", "自定义标签宽度 (title-span)", "支持 Px(130) / Percent(30%) / Cols(6/24) 调节时间列占比。", "Timeline::new(items).title_span(TimelineTitleSpan::Percent(30.0)).build(cx)", d_title_span),
        CodeBoxSpec::new("tl-semantic", "语义结构样式定制 (semantic)", "使用 PartModifiers<TimelinePart> 独立微调 Rail、Dot、Title 与 Content。", "Timeline::new(items).parts(parts).build(cx)", d_semantic),
    ];

    let apis = vec![
        ApiRow::new("mode", "内容相对轴线位置（Left/START | Alternate | Right/END）", "TimelineMode", "Left"),
        ApiRow::new("orientation", "排列方向（Vertical | Horizontal）", "TimelineOrientation", "Vertical"),
        ApiRow::new("variant", "节点圆点样式（Outlined | Filled）", "TimelineVariant", "Outlined"),
        ApiRow::new("title_span / label_column", "独立标签列开启与宽度规格（Auto/Px/Percent/Cols）", "Option<TimelineTitleSpan> / bool", "None / false"),
        ApiRow::new("pending / reverse", "末尾幽灵加载节点文案与逆序开关", "Option<String> / bool", "None / false"),
        ApiRow::new("parts", "语义子部件样式注入", "PartModifiers<TimelinePart>", "Default"),
    ];

    let tokens = vec![
        TokenRow::new("color_split", "轴线连线默认分割色", "Color", "rgba(5,5,5,0.06)"),
        TokenRow::new("primary.base", "进行中节点及加载图标主色", "Color", "#1677FF"),
    ];

    render_doc_page(meta, s, cx, true, demos, apis, tokens)
}
