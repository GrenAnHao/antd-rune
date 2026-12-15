//! Dedicated 1:1 Official Ant Design v6.7.3 `Statistic 统计数值` documentation page.

use antd_rune::data_display::collapse_desc::{Countdown, Statistic, StatisticPart};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct StatDocState {
    loading: bool,
    countdown_secs: u64,
}

impl Default for StatDocState {
    fn default() -> Self {
        Self {
            loading: false,
            countdown_secs: 172_800 + 3665,
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_statistic(meta, s, cx)
}

pub fn doc_statistic(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: StatDocState = read_doc(cx, "state");

    // 1. Basic (`demo/basic.tsx`)
    let d_basic = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(32.0)
                .items_start()
                .child(Statistic::number("Active Users", 112_893.0, 0).key("st-doc-users").loading(st.loading).build(cx))
                .child(
                    col()
                        .gap(10.0)
                        .child(Statistic::number("Account Balance (CNY)", 112_893.0, 2).key("st-doc-bal").loading(st.loading).build(cx))
                        .child(
                            row().child(
                                Button::new(if st.loading { "Loaded" } else { "Skeleton" })
                                    .key("st-doc-load")
                                    .primary()
                                    .size(ComponentSize::Small)
                                    .on_press(|gs: &mut GalleryState| {
                                        mutate_doc::<StatDocState>(gs, "statistic", "state", |d| d.loading = !d.loading);
                                    })
                                    .build(cx),
                            ),
                        ),
                ),
        );

    // 2. Unit (`demo/unit.tsx`)
    let mut parts = PartModifiers::default();
    parts.push_part(StatisticPart::Suffix, |el, t| el.color(t.color_text_tertiary));
    let d_unit = Row::new()
        .gutter(16.0, 16.0)
        .cols(vec![
            Col::new(
                12,
                Statistic::number("Feedback", 1128.0, 0)
                    .key("st-doc-like")
                    .prefix(&icons::LIKE)
                    .build(cx),
            ),
            Col::new(
                12,
                Statistic::number("Unmerged", 93.0, 0)
                    .key("st-doc-unm")
                    .suffix("/ 100")
                    .parts(parts)
                    .build(cx),
            ),
        ])
        .build(cx);

    // 3. In Card (`demo/card.tsx`)
    let d_card = rune::el()
        .w_full()
        .padding(20.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_layout)
        .child(
            Row::new()
                .gutter(16.0, 16.0)
                .cols(vec![
                    Col::new(
                        12,
                        Card::new()
                            .key("st-card-up")
                            .variant(Variant::Borderless)
                            .child(
                                Statistic::number("Active", 11.28, 2)
                                    .prefix(&icons::ARROW_UP)
                                    .suffix("%")
                                    .value_color(theme.success.base)
                                    .build(cx),
                            )
                            .build(cx),
                    ),
                    Col::new(
                        12,
                        Card::new()
                            .key("st-card-dn")
                            .variant(Variant::Borderless)
                            .child(
                                Statistic::number("Idle", 9.3, 2)
                                    .prefix(&icons::ARROW_DOWN)
                                    .suffix("%")
                                    .value_color(theme.error.base)
                                    .build(cx),
                            )
                            .build(cx),
                    ),
                ])
                .build(cx),
        );

    // 4. Countdown (`demo/countdown.tsx`)
    let d_countdown = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(20.0)
                .items_start()
                .child(Countdown::new("Countdown", st.countdown_secs).key("st-cd-1").build(cx))
                .child(Countdown::new("Day Level", st.countdown_secs).key("st-cd-2").day_format(true).build(cx)),
        )
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new("-10s")
                        .key("st-cd-step")
                        .size(ComponentSize::Small)
                        .on_press(|gs: &mut GalleryState| {
                            mutate_doc::<StatDocState>(gs, "statistic", "state", |d| {
                                d.countdown_secs = d.countdown_secs.saturating_sub(10);
                            });
                        })
                        .build(cx),
                )
                .child(text("Interactive Countdown stepping").font(theme.font_sm()).color(theme.color_text_secondary)),
        );

    let demos = vec![
        CodeBoxSpec::new("stat-basic", "基本 (basic)", "简单千分位数字展示与小数精度控制。", "Statistic::number(\"Active Users\", 112_893.0, 0).build(cx)", d_basic),
        CodeBoxSpec::new("stat-unit", "单位 (unit)", "通过 prefix 与 suffix 添加图标或单位文本。", "Statistic::number(\"Unmerged\", 93.0, 0).suffix(\"/ 100\").build(cx)", d_unit),
        CodeBoxSpec::new("stat-card", "在卡片中 (card)", "在统计卡片中配合红绿趋势色展示指标。", "Card::new().child(Statistic::number(\"Active\", 11.28, 2).value_color(theme.success.base).build(cx)).build(cx)", d_card),
        CodeBoxSpec::new("stat-countdown", "倒计时 (countdown)", "支持 HH:MM:SS 与天级格式化倒计时。", "Countdown::new(\"Day Level\", secs).day_format(true).build(cx)", d_countdown),
    ];

    let apis = vec![
        ApiRow::new("Statistic::new / number", "构造文本或自动千分位格式化数值统计", "(String, f64, usize)", "-"),
        ApiRow::new("prefix / prefix_text / prefix_el", "数值前缀图标、文本或自定义元素", "IconSource / String / El", "None"),
        ApiRow::new("suffix / suffix_el / value_color", "数值后缀与语义色值", "String / El / Color", "None"),
        ApiRow::new("loading", "是否开启骨架屏占位", "bool", "false"),
        ApiRow::new("parts", "语义子部件样式注入", "PartModifiers<StatisticPart>", "Default"),
    ];

    let tokens = vec![
        TokenRow::new("font_size_heading_3", "统计数值默认字号", "f32", "24.0"),
        TokenRow::new("color_text_tertiary", "统计标题颜色", "Color", "rgba(0,0,0,0.45)"),
    ];

    render_doc_page(meta, s, cx, true, demos, apis, tokens)
}
