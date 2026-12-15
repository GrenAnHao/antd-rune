//! Part 4 of Feedback & Other doc pages: `spin`, `watermark`.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use super::{mutate_demo, read_demo};
use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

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
