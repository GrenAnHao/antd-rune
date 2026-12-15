//! Dedicated 1:1 Official Ant Design v6.7.3 `Affix 固钉` documentation page.

use antd_rune::other::affix::{Affix, AffixPart};
use antd_rune::prelude::*;
use rune::{El, ScrollSpec, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct AffixDocState {
    offset_top: f32,
    on_change_scroll: f32,
    last_affixed: bool,
    change_count: usize,
    target_pinned: bool,
}

impl Default for AffixDocState {
    fn default() -> Self {
        Self {
            offset_top: 100.0,
            on_change_scroll: 40.0,
            last_affixed: false,
            change_count: 0,
            target_pinned: true,
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_affix(meta, s, cx)
}

pub fn doc_affix(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: AffixDocState = read_doc(cx, "state");

    // 1. Basic (`demo/basic.tsx`)
    let d_basic = col()
        .gap(12.0)
        .child(
            Affix::new(
                row()
                    .w_full()
                    .flex_wrap()
                    .px(16.0)
                    .py(12.0)
                    .gap(10.0)
                    .justify_between()
                    .center_y()
                    .child(
                        text(if s.affixed {
                            format!("已吸顶固钉 (offsetTop = {:.0}px · Elevated)", st.offset_top)
                        } else {
                            format!("常规文档流 (offsetTop = {:.0}px)", st.offset_top)
                        })
                        .grow(1.0)
                        .min_w(0.0)
                        .font(theme.font_base())
                        .color(theme.color_text_secondary)
                        .wrap(),
                    )
                    .child(
                        row()
                            .gap(8.0)
                            .child(
                                Button::new("Affix top +10px")
                                    .key("aff-top-inc")
                                    .size(ComponentSize::Small)
                                    .on_press(|gs: &mut GalleryState| {
                                        mutate_doc::<AffixDocState>(gs, "affix", "state", |a| a.offset_top += 10.0);
                                    })
                                    .build(cx),
                            )
                            .child(
                                Button::new(if s.affixed { "Unpin" } else { "Affix Top" })
                                    .key("aff-doc-btn")
                                    .primary()
                                    .size(ComponentSize::Small)
                                    .on_press_tx(|gs: &mut GalleryState, tx| {
                                        gs.affixed = !gs.affixed;
                                        gs.feedback.message.push_timed(
                                            NoticeKind::Info,
                                            format!("Affix affixed={}", gs.affixed),
                                            tx,
                                        );
                                    })
                                    .build(cx),
                            ),
                    ),
            )
            .key("affix-doc-basic")
            .offset_top(st.offset_top)
            .affixed(s.affixed)
            .build(cx),
        );

    // 2. OnChange (`demo/on-change.tsx`)
    let threshold = 120.0f32;
    let is_pinned = st.on_change_scroll >= threshold;
    let mut parts = PartModifiers::default();
    parts.push_part(AffixPart::Root, |el, t| el.radius(t.border_radius));
    let d_on_change = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(Text::new(format!("模拟滚动 Y: {:.0}px (阈值 120px)", st.on_change_scroll)).build(cx))
                .child(
                    Slider::new("aff-onchange-sld", st.on_change_scroll)
                        .min(0.0)
                        .max(240.0)
                        .width(180.0)
                        .on_change(move |gs: &mut GalleryState, val, tx| {
                            let next = val >= 120.0;
                            let mut changed = false;
                            mutate_doc::<AffixDocState>(gs, "affix", "state", |a| {
                                a.on_change_scroll = val;
                                if a.last_affixed != next {
                                    a.last_affixed = next;
                                    a.change_count += 1;
                                    changed = true;
                                }
                            });
                            if changed {
                                gs.feedback.message.push_timed(
                                    NoticeKind::Info,
                                    format!("Affix onChange({next})"),
                                    tx,
                                );
                            }
                        })
                        .build(cx),
                )
                .child(
                    Tag::new(format!("onChange calls: {}", st.change_count))
                        .preset(if is_pinned { PresetColor::Green } else { PresetColor::Blue })
                        .build(cx),
                ),
        )
        .child(
            Affix::new(
                row()
                    .w_full()
                    .px(14.0)
                    .py(10.0)
                    .justify_between()
                    .center_y()
                    .child(Text::new("120px to affix top").strong(true).build(cx))
                    .child(Text::new(if is_pinned { "Pinned" } else { "Unpinned" }).secondary().build(cx)),
            )
            .key("affix-doc-onchange")
            .offset_top(threshold)
            .scroll_offset(st.on_change_scroll)
            .parts(parts)
            .build(cx),
        );

    // 3. Target (`demo/target.tsx`)
    let d_target = col()
        .gap(10.0)
        .child(
            row()
                .justify_between()
                .center_y()
                .child(Text::new("固定在限定滚动容器顶部").secondary().build(cx))
                .child(
                    Button::new(if st.target_pinned { "取消容器固钉" } else { "开启容器固钉" })
                        .key("aff-tgt-btn")
                        .size(ComponentSize::Small)
                        .on_press(|gs: &mut GalleryState| {
                            mutate_doc::<AffixDocState>(gs, "affix", "state", |a| a.target_pinned = !a.target_pinned);
                        })
                        .build(cx),
                ),
        )
        .child(
            col()
                .w_full()
                .h(180.0)
                .radius(theme.border_radius_lg)
                .border(1.0, theme.color_border_secondary)
                .fill(theme.color_bg_layout)
                .child(
                    Affix::new(
                        row()
                            .w_full()
                            .px(14.0)
                            .py(10.0)
                            .justify_between()
                            .center_y()
                            .child(Text::new("Sticky Toolbar").strong(true).build(cx))
                            .child(
                                Tag::new(if st.target_pinned { "AFFIXED" } else { "STATIC" })
                                    .preset(if st.target_pinned { PresetColor::Blue } else { PresetColor::Cyan })
                                    .build(cx),
                            ),
                    )
                    .key("affix-doc-target")
                    .affixed(st.target_pinned)
                    .offset_top(0.0)
                    .build(cx),
                )
                .child(
                    col()
                        .w_full()
                        .grow(1.0)
                        .min_h(0.0)
                        .padding(14.0)
                        .gap(10.0)
                        .scroll(ScrollSpec { stick_bottom: false })
                        .children((1..=8).map(|i| {
                            el().w_full()
                                .px(12.0)
                                .py(8.0)
                                .radius(theme.border_radius_sm)
                                .fill(theme.color_bg_container)
                                .border(1.0, theme.color_border_secondary)
                                .child(text(format!("Scrollable Row #{i}")).font(theme.font_sm()).color(theme.color_text_secondary))
                        })),
                ),
        );

    let demos = vec![
        CodeBoxSpec::new("affix-basic", "基本 (basic)", "最简单的用法，配合 offset_top 固定触发高度并应用三级浮层阴影。", "Affix::new(bar).offset_top(100.0).affixed(pinned).build(cx)", d_basic),
        CodeBoxSpec::new("affix-on-change", "固定状态改变的回调 (on-change)", "监听滚动跨越 offset_top 阈值时触发状态切换通知。", "Affix::new(bar).offset_top(120.0).scroll_offset(y).on_change(...).build(cx)", d_on_change),
        CodeBoxSpec::new("affix-target", "滚动容器 (target)", "把 Affix 固定在可滚动区域的顶部工具栏。", "Affix::new(toolbar).affixed(pinned).offset_top(0.0).build(cx)", d_target),
    ];

    let apis = vec![
        ApiRow::new("affixed", "受控指定固钉激活态", "Option<bool>", "None"),
        ApiRow::new("offset_top / offset_bottom", "距容器顶部或底部触发阈值", "Option<f32>", "Some(0.0) / None"),
        ApiRow::new("scroll_offset", "由宿主滚动条偏移量自动判定吸顶状态", "Option<f32>", "None"),
        ApiRow::new("on_change", "固定状态改变时的回调函数", "Fn(&mut S, bool, &mut Tx)", "None"),
        ApiRow::new("parts", "语义子部件样式注入", "PartModifiers<AffixPart>", "Default"),
    ];

    let tokens = vec![
        TokenRow::new("color_bg_elevated", "固钉激活态容器表面色", "Color", "#FFFFFF"),
        TokenRow::new("box_shadow_tertiary", "固钉悬浮层三级阴影", "Vec<Shadow>", "boxShadowTertiary"),
    ];

    render_doc_page(meta, s, cx, true, demos, apis, tokens)
}
