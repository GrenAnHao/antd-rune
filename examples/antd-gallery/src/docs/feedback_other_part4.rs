//! Part 4 of Feedback & Other doc pages: `spin`, `watermark`, `affix`, `app`, `config-provider`.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, ScrollSpec, col, el, row, text};

use super::{mutate_demo, read_demo};
use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::{GalleryChromeTokens, GalleryShellLocale, GalleryState};

// ─────────────────────────────────────────────────────────────────────────────
// 10. Spin
// ─────────────────────────────────────────────────────────────────────────────

pub(super) fn doc_spin(
    meta: &ComponentMeta,
    s: &GalleryState,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let d = read_demo(cx);
    let (fullscreen, spin_pct) = (d.spin_fullscreen, d.spin_percent);

    let d_basic = Spin::new().key("spin-basic-dot").build(cx);

    let d_sizes = row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(Spin::new().key("spin-sz-sm").size(ComponentSize::Small).build(cx))
        .child(Spin::new().key("spin-sz-md").size(ComponentSize::Middle).build(cx))
        .child(Spin::new().key("spin-sz-lg").size(ComponentSize::Large).build(cx));

    let d_custom = row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(Spin::new().key("spin-cus-sm").indicator(AntIcon::new(&icons::LOADING).size(14.0).color(theme.primary.base).spin(theme.motion).build(cx)).build(cx))
        .child(Spin::new().key("spin-cus-md").indicator(AntIcon::new(&icons::LOADING).size(20.0).color(theme.primary.base).spin(theme.motion).build(cx)).build(cx))
        .child(Spin::new().key("spin-cus-lg").indicator(AntIcon::new(&icons::LOADING).size(32.0).color(theme.primary.base).spin(theme.motion).build(cx)).build(cx))
        .child(Spin::new().key("spin-cus-48").indicator(AntIcon::new(&icons::LOADING).size(48.0).color(theme.primary.base).spin(theme.motion).build(cx)).build(cx));

    let d2 = col()
        .gap(16.0)
        .child(
            Spin::new()
                .key("spin-nested-wrap")
                .spinning(s.spin_active)
                .content(
                    Alert::new("Alert message title")
                        .info()
                        .description("Further details about the context of this alert.")
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    text("Loading state：")
                        .font(theme.font_base())
                        .color(theme.color_text),
                )
                .child(
                    Switch::new("spin-doc-sw", s.spin_active)
                        .label("Loading state")
                        .on_change(|st: &mut GalleryState| st.spin_active = !st.spin_active)
                        .build(cx),
                ),
        );

    let tip_box = || el().w(100.0).h(100.0).radius(4.0).fill(theme.color_fill_quaternary);
    let d_tip = col()
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .child(Spin::new().key("spin-tip-sm").size(ComponentSize::Small).description("Loading").content(tip_box()).build(cx))
                .child(Spin::new().key("spin-tip-md").size(ComponentSize::Middle).description("Loading").content(tip_box()).build(cx))
                .child(Spin::new().key("spin-tip-lg").size(ComponentSize::Large).description("Loading").content(tip_box()).build(cx)),
        )
        .child(
            Spin::new()
                .key("spin-tip-alert")
                .description("Loading...")
                .content(
                    Alert::new("Alert message title")
                        .info()
                        .description("Further details about the context of this alert.")
                        .build(cx),
                )
                .build(cx),
        );

    let d3 = col()
        .gap(14.0)
        .child(
            row()
                .flex_wrap()
                .gap(20.0)
                .center_y()
                .child(Spin::new().size(ComponentSize::Small).percent(spin_pct).build(cx))
                .child(Spin::new().size(ComponentSize::Middle).percent(spin_pct).build(cx))
                .child(Spin::new().size(ComponentSize::Large).percent(spin_pct).build(cx))
                .child(text(format!("{spin_pct:.0}%")).font(theme.font_sm()).color(theme.color_text_secondary)),
        )
        .child(Slider::new("spin-pct-slider", spin_pct).range(0.0, 100.0).step(5.0).on_change(|st: &mut GalleryState, v, _| mutate_demo(st, "spin", |d| d.spin_percent = v)).build(cx))
        .child(row().child(Button::new("Show Fullscreen Spin").key("spin-fs-btn").primary().on_press(|st: &mut GalleryState| mutate_demo(st, "spin", |d| d.spin_fullscreen = true)).build(cx)));

    Spin::new()
        .key("spin-doc-fullscreen")
        .spinning(fullscreen)
        .size(ComponentSize::Large)
        .tip("Fullscreen Loading... (点击遮罩或按 Escape 关闭)")
        .fullscreen(true)
        .on_close(|st: &mut GalleryState, _| mutate_demo(st, "spin", |d| d.spin_fullscreen = false))
        .build(cx);

    let mut spin_demos = vec![
        CodeBoxSpec::new("spin-basic", "基本用法", "一个简单的 loading 状态。", "Spin::new().build(&theme)", d_basic),
        CodeBoxSpec::new("spin-sizes", "各种大小", "小的用于文本加载，默认用于卡片容器级加载，大的用于页面级加载（Small 14px / Middle 20px / Large 32px）。", "Spin::new().size(ComponentSize::Small).build(&theme)\nSpin::new().build(&theme)\nSpin::new().size(ComponentSize::Large).build(&theme)", d_sizes),
        CodeBoxSpec::new("spin-custom-indicator", "自定义指示符", "使用自定义指示符替代默认 4 点加载图形，与官方 LoadingOutlined (1s 线性旋转) 同步。", "Spin::new().indicator(AntIcon::new(&icons::LOADING).spin(true).build(&theme)).build(&theme)", d_custom),
        CodeBoxSpec::new("spin-nested", "卡片加载中", "可以直接把内容内嵌到 Spin 中，将现有容器变为加载状态。", "Spin::new().spinning(s.loading).wrap_content(card, &theme)", d2),
        CodeBoxSpec::new("spin-tip", "自定义描述文案", "使用 description / tip 自定义描述文案，默认配合柔和文字投影直接居中悬浮于半透明遮罩之上。", "Spin::new().description(\"Loading...\").wrap_content(alert, &theme)", d_tip),
        CodeBoxSpec::new("spin-percent", "进度环模式与全屏遮罩 (Fullscreen)", "v5.18 percent 模式支持百分比圆环指示；v5.11 build_fullscreen 挂载全视口暗化加载遮罩（支持 Escape / 点击退出）。", "Spin::new().percent(65.0).size(ComponentSize::Large).build(&theme)\nSpin::new().spinning(open).fullscreen(true).build_fullscreen(&theme, &mut layer);", d3).ribbon("5.18.0"),
    ];
    spin_demos.extend(super::part6::spin_extra_boxes(cx));

    render_doc_page(
        meta, s, cx, true,
        spin_demos,
        vec![
            ApiRow::new("spinning", "是否为加载中状态", "bool", "true"),
            ApiRow::new("size", "指示器尺寸规格", "ComponentSize (Small | Middle | Large)", "Middle"),
            ApiRow::new("tip / description", "加载描述文案", "Option<String>", "None"),
            ApiRow::new("indicator / percent", "自定义旋转指示符 / 百分比环形进度", "Option<El> / Option<f32>", "None"),
            ApiRow::new("wrap_content / build_fullscreen", "包裹局部内容遮罩 / 全屏遮罩浮层", "fn", "-"),
        ],
        vec![
            TokenRow::new("dotSizeSM", "小号指示器尺寸", "f32", "14.0"),
            TokenRow::new("dotSize", "默认指示器尺寸", "f32", "20.0"),
            TokenRow::new("dotSizeLG", "大号指示器尺寸", "f32", "32.0"),
            TokenRow::new("contentHeight", "嵌套内容默认高度上限", "f32", "400.0"),
        ],
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// 11. Watermark
// ─────────────────────────────────────────────────────────────────────────────

pub(super) fn doc_watermark(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let d = read_demo(cx);
    let (wm_rot, wm_alpha, wm_fs, wm_gap) = (d.wm_rotate, d.wm_opacity, d.wm_font_size, d.wm_gap);

    let d1 = Row::new()
        .gutter(16.0, 16.0)
        .col(Col::new(
            12,
            Watermark::new(
                "Ant Design v6.7.3",
                col()
                    .w_full()
                    .h(184.0)
                    .padding(24.0)
                    .gap(12.0)
                    .radius(theme.border_radius_lg)
                    .fill(theme.color_bg_container)
                    .border(1.0, theme.color_border_secondary)
                    .child(text("鼠标穿透的 -22° 倾斜平铺水印层，内部按钮与文本交互均不受阻挡。").font(theme.font_base()).color(theme.color_text_secondary).wrap())
                    .child(row().child(Button::new("水印下可点击按钮").key("wm-doc-btn").size(ComponentSize::Small).on_press_tx(|st: &mut GalleryState, tx| st.feedback.message.push_timed(NoticeKind::Success, "水印层完全穿透，点击生效！", tx)).build(cx))),
            )
            .build(cx),
        ))
        .col(Col::new(
            12,
            Watermark::multi_line(
                ["Ant Design", "Happy Working · v6.7.3"],
                col()
                    .w_full()
                    .h(184.0)
                    .padding(24.0)
                    .gap(8.0)
                    .radius(theme.border_radius_lg)
                    .fill(theme.color_bg_container)
                    .border(1.0, theme.color_border_secondary)
                    .child(text("多行水印 (Multi-Line)").font(theme.font_lg_strong()).color(theme.color_text))
                    .child(text("支持传入多行字符串数组，每枚水印印章自动居中堆叠主副文案。").font(theme.font_base()).color(theme.color_text_secondary).wrap()),
            )
            .build(cx),
        ))
        .build(cx);

    let d2 = col()
        .gap(14.0)
        .child(
            Row::new()
                .gutter(16.0, 12.0)
                .col(Col::new(6, col().gap(4.0).child(text(format!("Rotate 角度: {wm_rot:.0}°")).font(theme.font_sm()).color(theme.color_text_secondary)).child(Slider::new("wm-sl-rot", wm_rot).range(-90.0, 90.0).step(2.0).on_change(|st: &mut GalleryState, v, _| mutate_demo(st, "watermark", |d| d.wm_rotate = v)).build(cx))))
                .col(Col::new(6, col().gap(4.0).child(text(format!("Opacity 不透明度: {wm_alpha:.2}")).font(theme.font_sm()).color(theme.color_text_secondary)).child(Slider::new("wm-sl-alpha", wm_alpha * 100.0).range(5.0, 45.0).step(1.0).on_change(|st: &mut GalleryState, v, _| mutate_demo(st, "watermark", |d| d.wm_opacity = v / 100.0)).build(cx))))
                .col(Col::new(6, col().gap(4.0).child(text(format!("FontSize 字号: {wm_fs:.0}px")).font(theme.font_sm()).color(theme.color_text_secondary)).child(Slider::new("wm-sl-fs", wm_fs).range(12.0, 24.0).step(1.0).on_change(|st: &mut GalleryState, v, _| mutate_demo(st, "watermark", |d| d.wm_font_size = v)).build(cx))))
                .col(Col::new(6, col().gap(4.0).child(text(format!("Gap 间距: {wm_gap:.0}px")).font(theme.font_sm()).color(theme.color_text_secondary)).child(Slider::new("wm-sl-gap", wm_gap).range(64.0, 160.0).step(8.0).on_change(|st: &mut GalleryState, v, _| mutate_demo(st, "watermark", |d| d.wm_gap = v)).build(cx))))
                .build(cx),
        )
        .child(
            Watermark::multi_line(
                ["Ant Design", "Confidential"],
                col()
                    .w_full()
                    .h(180.0)
                    .padding(24.0)
                    .gap(8.0)
                    .radius(theme.border_radius_lg)
                    .fill(theme.color_bg_container)
                    .border(1.0, theme.color_border_secondary)
                    .child(text("自定义参数实时预览区").font(theme.font_lg_strong()).color(theme.color_text))
                    .child(text("拖动上方滑块实时调整旋转角度、透明度、字号与平铺间距。").font(theme.font_base()).color(theme.color_text_secondary).wrap()),
            )
            .rotate(wm_rot)
            .opacity(wm_alpha)
            .font_size(wm_fs)
            .gap(wm_gap)
            .build(cx),
        );

    let mut wm_demos = vec![
        CodeBoxSpec::new("wm-basic", "基本水印与多行水印", "默认 -22° 交错排布、裁剪边界且完全指针穿透；支持 multi_line 多行文本印章。", "Watermark::new(\"Ant Design v6.7.3\", box_el).build(&theme)\nWatermark::multi_line([\"Ant Design\", \"Happy Working\"], box_el).build(&theme)", d1),
        CodeBoxSpec::new("wm-custom", "自定义配置 (角度 / 透明度 / 字号 / 间距)", "实时调节 rotate、opacity、font_size 与 gap 预览水印视觉密度。", "Watermark::multi_line([\"Ant Design\", \"Confidential\"], box_el)\n    .rotate(-22.0).opacity(0.15).font_size(16.0).gap(96.0)\n    .build(&theme)", d2),
    ];
    wm_demos.extend(super::part6::watermark_extra_boxes(cx));

    render_doc_page(
        meta, s, cx, false,
        wm_demos,
        vec![
            ApiRow::new("Watermark::new / multi_line", "单行或多行水印文字内容", "String / IntoIterator<String>", "-"),
            ApiRow::new("rotate / opacity", "倾斜旋转角度（度） / 文字不透明度", "f32 / f32", "-22.0 / 0.15"),
            ApiRow::new("font_size / color", "水印字号 / 自定义前景色", "f32 / Option<Color>", "14.0 / colorText(0.15)"),
            ApiRow::new("gap / gap_xy / offset", "水印横纵间距与左上角偏移", "f32 / (f32, f32)", "96.0 / (20.0, 20.0)"),
        ],
        vec![
            TokenRow::new("rotate", "官方默认倾斜角度", "f32", "-22deg"),
            TokenRow::new("font.color", "默认水印文字颜色", "Color", "rgba(0,0,0,0.15)"),
            TokenRow::new("font.fontSize", "默认水印字号", "f32", "16.0"),
        ],
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// 12. Affix
// ─────────────────────────────────────────────────────────────────────────────

pub(super) fn doc_affix(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let d = read_demo(cx);
    let (top_px, bot_px, target_pinned) = (d.affix_top, d.affix_bottom, d.affix_target_pinned);

    let d1 = col()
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
                    .child(text(if s.affixed { format!("已吸顶固钉 (offsetTop = {top_px:.0}px · Elevated)") } else { format!("常规文档流 (offsetTop = {top_px:.0}px)") }).grow(1.0).min_w(0.0).font(theme.font_base()).color(theme.color_text_secondary).wrap())
                    .child(
                        row()
                            .gap(8.0)
                            .child(Button::new("Affix top +10px").key("aff-top-inc").size(ComponentSize::Small).on_press(|st: &mut GalleryState| mutate_demo(st, "affix", |d| d.affix_top += 10.0)).build(cx))
                            .child(
                                Button::new(if s.affixed { "Unpin 取消固钉" } else { "Affix Top 切换固钉态" })
                                    .key("aff-doc-btn")
                                    .primary()
                                    .size(ComponentSize::Small)
                                    .on_press_tx(|st: &mut GalleryState, tx| {
                                        st.affixed = !st.affixed;
                                        st.feedback.message.push_timed(NoticeKind::Info, format!("Affix onChange(affixed = {})", st.affixed), tx);
                                    })
                                    .build(cx),
                            ),
                    ),
            )
            .offset_top(top_px)
            .affixed(s.affixed)
            .build(cx),
        )
        .child(
            Affix::new(
                row()
                    .w_full()
                    .flex_wrap()
                    .px(16.0)
                    .py(10.0)
                    .gap(8.0)
                    .justify_between()
                    .center_y()
                    .child(text(format!("底部固钉预览 (offsetBottom = {bot_px:.0}px · 顶部分割线)")).grow(1.0).min_w(0.0).font(theme.font_sm()).color(theme.color_text_secondary).wrap())
                    .child(Button::new("Affix bottom +10px").key("aff-bot-inc").size(ComponentSize::Small).on_press(|st: &mut GalleryState| mutate_demo(st, "affix", |d| d.affix_bottom += 10.0)).build(cx)),
            )
            .offset_bottom(bot_px)
            .affixed(true)
            .build(cx),
        );

    let d2 = col()
        .gap(10.0)
        .child(
            row()
                .justify_between()
                .center_y()
                .child(text("滚动容器顶部固钉演示 (Target Container)").font(theme.font_sm()).color(theme.color_text_secondary))
                .child(Switch::new("aff-target-sw", target_pinned).label("固定工具栏").on_change(|st: &mut GalleryState| mutate_demo(st, "affix", |d| d.affix_target_pinned = !d.affix_target_pinned)).build(cx)),
        )
        .child(
            col()
                .w_full()
                .h(180.0)
                .radius(theme.border_radius_lg)
                .border(1.0, theme.color_border_secondary)
                .fill(theme.color_bg_layout)
                .clip_soft(0.0)
                .child(
                    Affix::new(
                        row()
                            .w_full()
                            .px(14.0)
                            .py(8.0)
                            .justify_between()
                            .center_y()
                            .child(text("Sticky Toolbar · 随滚动保持顶部可见").font(theme.font_strong()).color(theme.color_text))
                            .child(Tag::new(if target_pinned { "AFFIXED" } else { "STATIC" }).preset(if target_pinned { PresetColor::Blue } else { PresetColor::Cyan }).build(cx)),
                    )
                    .affixed(target_pinned)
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
                            el().w_full().px(12.0).py(8.0).radius(theme.border_radius_sm).fill(theme.color_bg_container).border(1.0, theme.color_border_secondary).child(text(format!("Scrollable Row #{i} · 滚动查看顶部 Affix 悬浮层次")).font(theme.font_sm()).color(theme.color_text_secondary))
                        })),
                ),
        );

    render_doc_page(
        meta, s, cx, true,
        vec![
            CodeBoxSpec::new("affix-basic", "基本固钉、偏移阈值与状态回调", "支持 offsetTop / offsetBottom 方向感知分割线，切换固钉态时自动应用 colorBgElevated 与三级投影并触发 onChange 反馈。", "Affix::new(bar).affixed(s.affixed).offset_top(100.0).build(&theme)", d1),
            CodeBoxSpec::new("affix-target", "滚动容器内固钉 (Target)", "在限定高度的滚动容器顶部固定工具栏，保持操作入口始终可见。", "Affix::new(toolbar).affixed(true).offset_top(0.0).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("affixed", "是否处于吸顶/吸底触发态", "bool", "false"),
            ApiRow::new("offset_top", "距离容器顶部偏移阈值（底边分割线）", "Option<f32>", "Some(0.0)"),
            ApiRow::new("offset_bottom", "距离容器底部偏移阈值（顶边分割线）", "Option<f32>", "None"),
        ],
        vec![
            TokenRow::new("zIndexPopup", "固钉浮层层级", "i32", "10"),
            TokenRow::new("colorBgElevated", "固钉激活态抬升背景色", "Color", "colorBgElevated"),
            TokenRow::new("boxShadowTertiary", "固钉激活态抬升投影", "[Shadow; 3]", "boxShadowTertiary"),
        ],
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// 13. App
// ─────────────────────────────────────────────────────────────────────────────

pub(super) fn doc_app(
    meta: &ComponentMeta,
    s: &GalleryState,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let app_modal_open = read_demo(cx).app_modal_open;

    let d1 = BorderBeam::new(
        col()
            .w_full()
            .padding(18.0)
            .gap(14.0)
            .child(
                col()
                    .gap(4.0)
                    .child(text("AntApp + AppFeedback (message / notification / modal)").font(theme.font_lg_strong()).color(theme.color_text))
                    .child(text("统一包裹根视图并按 Popups -> Modals -> Notifications -> Messages 四层顺序合成全部浮层，外框为 6s GPU 旋转流光 BorderBeam。").font(theme.font_base()).color(theme.color_text_secondary).wrap()),
            )
            .child(
                row()
                    .flex_wrap()
                    .gap(8.0)
                    .child(Button::new("Open message").key("app-doc-toast").primary().on_press_tx(|st: &mut GalleryState, tx| st.feedback.message.push_timed(NoticeKind::Success, "Success! 由 AntApp 顶层 OverlayLayer 渲染", tx)).build(cx))
                    .child(Button::new("Open modal").key("app-doc-modal").on_press(|st: &mut GalleryState| mutate_demo(st, "app", |d| d.app_modal_open = true)).build(cx))
                    .child(Button::new("Open notification").key("app-doc-notif").on_press_tx(|st: &mut GalleryState, tx| st.feedback.notification.open_placed(NoticeKind::Info, NotificationPlacement::TopLeft, "Notification topLeft", "Hello, Ant Design!! 浮层在根容器 OverlayLayer 统一合成。", 4.5, tx)).build(cx)),
            ),
    )
    .border_width(2.0)
    .duration(6.0)
    .build(cx);

    let d2 = col()
        .gap(12.0)
        .child(text("模拟 <App message={{ maxCount: 1 }} notification={{ placement: 'bottomLeft' }}> 全局反馈配置：").font(theme.font_base()).color(theme.color_text_secondary).wrap())
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Button::new("Message for only one").key("app-cfg-msg").primary().on_press_tx(|st: &mut GalleryState, tx| st.feedback.message.push_or_update("app-single", NoticeKind::Success, "Single-slot App message (maxCount: 1)", 3.0, tx)).build(cx))
                .child(Button::new("Notification for bottomLeft").key("app-cfg-ntf").on_press_tx(|st: &mut GalleryState, tx| st.feedback.notification.open_placed(NoticeKind::Info, NotificationPlacement::BottomLeft, "Notification (bottomLeft)", "Hello, Ant Design!! 默认定向至左下角。", 4.5, tx)).build(cx)),
        );

    Modal::method(ModalConfirmKind::Warning, "app-doc-modal-dlg", app_modal_open, "This is a warning message", text("some messages... some messages... (via AppFeedback::open_modal)").font(theme.font_base()).color(theme.color_text_secondary).wrap())
        .focus_return("app-doc-modal")
        .on_ok(|st: &mut GalleryState, _| mutate_demo(st, "app", |d| d.app_modal_open = false))
        .on_cancel(|st: &mut GalleryState, _| mutate_demo(st, "app", |d| d.app_modal_open = false))
        .build(cx);

    render_doc_page(
        meta, s, cx, true,
        vec![
            CodeBoxSpec::new("app-root", "基本用法：统一上下文反馈 (AntApp & AppFeedback)", "等价于 React 侧 App.useApp()，一次接入即可统一调度全局 message、modal 与 notification 并继承主题令牌。", "let mut fb = AppFeedback::new();\nfb.message_timed(NoticeKind::Success, \"Success!\", tx);\nAntApp::new(shell, layer).build(&theme)", d1),
            CodeBoxSpec::new("app-config", "全局反馈默认配置", "通过 AppFeedback::with_message_max_count(1).with_notification_placement(BottomLeft) 统一配置默认行为。", "AppFeedback::new()\n    .with_message_max_count(1)\n    .with_notification_placement(NotificationPlacement::BottomLeft)", d2),
        ],
        vec![
            ApiRow::new("AntApp::new(content, layer)", "合成主视图与四层浮层栈", "(El, OverlayLayer)", "-"),
            ApiRow::new("AppFeedback", "打包 Message / Notification / Modal 的统一控制器", "struct", "Default"),
            ApiRow::new("with_message_max_count", "限制全局同时展示的 Message 数量", "usize", "5"),
            ApiRow::new("with_notification_placement", "设置全局 Notification 默认方位", "NotificationPlacement", "TopRight"),
            ApiRow::new("BorderBeam::border_width / duration", "流光描边宽度 / 旋转周期（秒）", "f32 / f64", "1.5 / 6.0"),
        ],
        vec![
            TokenRow::new("colorBgLayout", "应用底层根背景色", "Color", "#F5F5F5 / #000000"),
            TokenRow::new("colorText", "通过 configure_cx 注入的默认前景色", "Color", "rgba(0,0,0,0.88)"),
        ],
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// 14. ConfigProvider
// ─────────────────────────────────────────────────────────────────────────────

pub(super) fn doc_config_provider(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let d = read_demo(cx);
    let (preset, dark, compact, radius, size, motion, cfg_density, cfg_zh) = (
        d.cfg_preset,
        d.cfg_dark,
        d.cfg_compact,
        d.cfg_radius,
        d.cfg_size,
        d.cfg_motion,
        d.cfg_density,
        d.cfg_zh,
    );

    let effective_density = if compact && cfg_density == DensityProfile::Standard {
        DensityProfile::Compact
    } else {
        cfg_density
    };
    let local_locale = if cfg_zh {
        AntLocale::zh_cn().with_ext(GalleryShellLocale::for_locale("zh-CN"))
    } else {
        AntLocale::en_us().with_ext(GalleryShellLocale::for_locale("en-US"))
    };
    let local_cx = ConfigProvider::from_ctx(cx)
        .primary(preset.seed())
        .dark(dark)
        .compact(compact)
        .density(effective_density)
        .border_radius(radius)
        .component_size(size)
        .motion(motion)
        .locale(local_locale)
        .register_token::<GalleryChromeTokens>()
        .apply_to_ctx(cx);
    let local_theme = local_cx.theme();

    let swatches = [
        ("Blue", PresetColor::Blue), ("Purple", PresetColor::Purple), ("Cyan", PresetColor::Cyan),
        ("Green", PresetColor::Green), ("Magenta", PresetColor::Magenta), ("Orange", PresetColor::Orange),
        ("Volcano", PresetColor::Volcano),
    ];
    let swatch_row = row().flex_wrap().gap(8.0).center_y().children(swatches.into_iter().map(|(name, pc)| {
        let mut btn = Button::new(name).key(format!("cfg-sw-{name}")).size(ComponentSize::Small).on_press(move |st: &mut GalleryState| mutate_demo(st, "config-provider", |d| d.cfg_preset = pc));
        if pc == preset { btn = btn.primary(); }
        btn.build(cx)
    }));

    let density_key = match cfg_density {
        DensityProfile::Standard => "standard",
        DensityProfile::Compact => "compact",
        DensityProfile::DesktopCompact => "desktop-compact",
        DensityProfile::IdeDense => "ide-dense",
    };
    let slot_badge = Slot::render(|scx| {
        let ext = scx.theme_ext::<GalleryChromeTokens>();
        let t = scx.theme();
        el().key("cfg-slot-badge")
            .px(8.0)
            .py(3.0)
            .radius(t.border_radius_sm)
            .fill(ext.density_badge_bg)
            .border(1.0, t.color_border)
            .child(
                text(format!(
                    "{} · {} · controlH={:.0}px",
                    ext.density_label,
                    scx.locale().lang_tag(),
                    ext.control_height,
                ))
                .font(t.font_tabular(t.font_size_sm))
                .color(ext.density_badge_fg),
            )
    })
    .render_el(&local_cx);
    let parts_btn = Button::new(if cfg_zh { "PartModifiers 定制按钮" } else { "PartModifiers Button" })
        .key("cfg-parts-btn")
        .icon(&icons::SETTING)
        .parts(PartModifiers::<ButtonPart>::new().map_root(|node, t| {
            node.border(1.5, t.primary.base)
        }))
        .build(&local_cx);

    let d1 = col()
        .gap(16.0)
        .child(
            col()
                .gap(12.0)
                .child(row().flex_wrap().gap(8.0).center_y().child(text("Primary:").font(theme.font_sm()).color(theme.color_text_secondary)).child(swatch_row))
                .child(
                    row()
                        .flex_wrap()
                        .gap(16.0)
                        .center_y()
                        .child(row().gap(6.0).center_y().child(Switch::new("cfg-sw-dark", dark).label("Dark 暗黑算法").on_change(|st: &mut GalleryState| mutate_demo(st, "config-provider", |d| d.cfg_dark = !d.cfg_dark)).build(cx)).child(text("Dark").font(theme.font_sm()).color(theme.color_text_secondary)))
                        .child(row().gap(6.0).center_y().child(Switch::new("cfg-sw-cmp", compact).label("Compact 紧凑算法").on_change(|st: &mut GalleryState| mutate_demo(st, "config-provider", |d| d.cfg_compact = !d.cfg_compact)).build(cx)).child(text("Compact").font(theme.font_sm()).color(theme.color_text_secondary)))
                        .child(row().gap(6.0).center_y().child(Switch::new("cfg-sw-mot", motion).label("Motion 动效").on_change(|st: &mut GalleryState| mutate_demo(st, "config-provider", |d| d.cfg_motion = !d.cfg_motion)).build(cx)).child(text("Motion").font(theme.font_sm()).color(theme.color_text_secondary)))
                        .child(row().gap(6.0).center_y().child(Switch::new("cfg-locale-sw", cfg_zh).checked_children("中文").unchecked_children("EN").label("Locale 局部语言").on_change(|st: &mut GalleryState| mutate_demo(st, "config-provider", |d| d.cfg_zh = !d.cfg_zh)).build(cx)).child(text("Locale").font(theme.font_sm()).color(theme.color_text_secondary))),
                )
                .child(
                    row()
                        .flex_wrap()
                        .gap(8.0)
                        .center_y()
                        .child(text("DensityProfile:").font(theme.font_sm()).color(theme.color_text_secondary))
                        .child(
                            Segmented::new(
                                "cfg-density-seg",
                                vec![
                                    SegmentedOption::new("standard", "Standard"),
                                    SegmentedOption::new("compact", "Compact"),
                                    SegmentedOption::new("desktop-compact", "DesktopCompact"),
                                    SegmentedOption::new("ide-dense", "IdeDense (24px)"),
                                ],
                                density_key,
                            )
                            .size(ComponentSize::Small)
                            .on_change(|st: &mut GalleryState, v, _| {
                                mutate_demo(st, "config-provider", |d| {
                                    d.cfg_density = match v {
                                        "compact" => DensityProfile::Compact,
                                        "desktop-compact" => DensityProfile::DesktopCompact,
                                        "ide-dense" => DensityProfile::IdeDense,
                                        _ => DensityProfile::Standard,
                                    };
                                });
                            })
                            .build(cx),
                        ),
                )
                .child(
                    row()
                        .gap(12.0)
                        .center_y()
                        .child(text(format!("BorderRadius: {radius:.0}px")).font(theme.font_sm()).color(theme.color_text_secondary))
                        .child(el().grow(1.0).max_w(260.0).child(Slider::new("cfg-sl-rad", radius).range(0.0, 16.0).step(1.0).on_change(|st: &mut GalleryState, v, _| mutate_demo(st, "config-provider", |d| d.cfg_radius = v)).build(cx))),
                ),
        )
        .child(
            col()
                .key("cfg-live-preview")
                .w_full()
                .padding(16.0)
                .gap(12.0)
                .radius(local_theme.border_radius_lg)
                .fill(local_theme.color_bg_layout)
                .border(1.0, local_theme.color_border_secondary)
                .child(
                    Card::new()
                        .key("cfg-nested-card")
                        .title(format!("局部 ConfigProvider 实时预览 ({} · {} · Radius {:.0}px)", antd_rune::to_hex(local_theme.primary.base), if dark { "Dark" } else { "Light" }, radius))
                        .child(
                            col()
                                .gap(12.0)
                                .child(
                                    row()
                                        .flex_wrap()
                                        .gap(8.0)
                                        .center_y()
                                        .child(Button::new("Primary 按钮").key("cfg-local-btn").primary().build(&local_cx))
                                        .child(Button::new("Filled 按钮").variant(ButtonVariant::Filled).color(ButtonColor::Primary).build(&local_cx))
                                        .child(parts_btn)
                                        .child(Tag::new(format!("Primary {}", antd_rune::to_hex(local_theme.primary.base))).preset(preset).build(&local_cx))
                                        .child(slot_badge),
                                )
                                .child(Alert::new("局部主题、密度梯度与 AntLocale 已即时生效于所有嵌套组件").info().show_icon(true).build(&local_cx))
                                .child(Empty::new().key("cfg-local-empty").simple(true).build(&local_cx))
                                .child(Progress::new(72.0).status(ProgressStatus::Active).build(&local_cx)),
                        )
                        .build(&local_cx),
                ),
        );

    let size_key = match size { ComponentSize::Small => "Small", ComponentSize::Middle => "Middle", ComponentSize::Large => "Large" };
    let d2 = col()
        .gap(14.0)
        .child(
            Segmented::new("cfg-size-seg", vec![SegmentedOption::new("Small", "Small (24px)"), SegmentedOption::new("Middle", "Middle (32px)"), SegmentedOption::new("Large", "Large (40px)")], size_key)
                .on_change(|st: &mut GalleryState, v, _| mutate_demo(st, "config-provider", |d| d.cfg_size = match v { "Small" => ComponentSize::Small, "Large" => ComponentSize::Large, _ => ComponentSize::Middle }))
                .build(cx),
        )
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(Button::new("Primary").key("cfg-sz-p").primary().build(&local_cx))
                .child(Button::new("Default").key("cfg-sz-d").build(&local_cx))
                .child(Button::new("Dashed").key("cfg-sz-ds").dashed().build(&local_cx))
                .child(RadioGroup::new("cfg-sz-rg", vec![ChoiceOption::new("a", "Hangzhou"), ChoiceOption::new("b", "Shanghai")], "a").option_type(RadioOptionType::Button).build(&local_cx)),
        );

    render_doc_page(
        meta, s, cx, false,
        vec![
            CodeBoxSpec::new("cfg-nested", "动态主题定制：种子主色、暗黑/紧凑算法与圆角", "实时调整局部 ConfigProvider 的 SeedToken 与 ThemeAlgorithm，观察卡片、按钮、Alert、Progress 与 Tag 无刷新同步变化。", "let local = ConfigProvider::new()\n    .primary(PresetColor::Purple.seed())\n    .dark(dark).compact(compact)\n    .border_radius(8.0).motion(true)\n    .resolve();\nButton::new(\"Local\").primary().build(&local)", d1),
            CodeBoxSpec::new("cfg-size", "全局组件尺寸 (componentSize)", "一键切换 Small (24px) / Middle (32px) / Large (40px)，自动级联至局部子树内的全部控件。", "let local = ConfigProvider::new().component_size(ComponentSize::Small).resolve();", d2),
        ],
        vec![
            ApiRow::new("primary", "设置品牌主色种子 (SeedToken::colorPrimary)", "Color", "#1677FF"),
            ApiRow::new("algorithms / dark / compact", "组合 Default / Dark / Compact 派生算法", "Vec<ThemeAlgorithm>", "[Default]"),
            ApiRow::new("border_radius", "覆盖全局圆角基准 (borderRadius)", "f32", "6.0"),
            ApiRow::new("component_size", "全局默认控件尺寸", "ComponentSize (Small | Middle | Large)", "Middle"),
            ApiRow::new("motion / wireframe", "开关全局动效 / 线框风格", "bool / bool", "true / false"),
            ApiRow::new("AntTheme::with_viewport", "绑定窗口宽度以驱动响应式断点", "f32", "1280.0"),
        ],
        vec![
            TokenRow::new("colorPrimary", "全局品牌种子主色", "Color", "#1677FF"),
            TokenRow::new("borderRadius", "基础圆角基准", "f32", "6.0"),
            TokenRow::new("controlHeight", "基础控件高度（Compact 下 28px）", "f32", "32.0"),
            TokenRow::new("fontSize", "基础字号", "f32", "14.0"),
        ],
    )
}
