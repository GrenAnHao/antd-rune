//! Dedicated 1:1 Official Ant Design v6.7.3 `QRCode 二维码` documentation page.

use antd_rune::data_display::popover::PopoverTrigger;
use antd_rune::data_display::qrcode::{QrCode, QrCodePart, QrErrorLevel, QrStatus, QrType};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Color, El, Key, KeyEvent, KeyHandler, TextEdit, col, row, text, text_input};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct QrDocState {
    base_edit: TextEdit,
    custom_size: f32,
    error_level: QrErrorLevel,
    dl_type: QrType,
    dl_notice: Option<String>,
    expired_status: QrStatus,
    custom_expired_status: QrStatus,
}

impl Default for QrDocState {
    fn default() -> Self {
        Self {
            base_edit: TextEdit::new("https://ant.design/"),
            custom_size: 160.0,
            error_level: QrErrorLevel::L,
            dl_type: QrType::Canvas,
            dl_notice: None,
            expired_status: QrStatus::Expired,
            custom_expired_status: QrStatus::Expired,
        }
    }
}

fn seg_opts(labels: &[&str]) -> Vec<SegmentedOption> {
    labels.iter().map(|&l| SegmentedOption::new(l, l)).collect()
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_qrcode(meta, s, cx)
}

pub fn doc_qrcode(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: QrDocState = read_doc(cx, "state");

    // 1. Base (`demo/base.tsx`)
    let val_or_dash = if st.base_edit.text.is_empty() {
        "-".to_owned()
    } else {
        st.base_edit.text.clone()
    };
    let base_input = row()
        .key("qr-doc-base-wrap")
        .w(184.0)
        .h(theme.control_height)
        .px(11.0)
        .center_y()
        .radius(theme.border_radius)
        .fill(theme.color_bg_container)
        .border(1.0, theme.color_border)
        .child(
            text_input(&st.base_edit, theme.font_base())
                .key("qr-doc-base-in")
                .label("QR Code content")
                .single_line()
                .grow(1.0)
                .min_w(0.0)
                .color(theme.color_text)
                .caret(theme.color_text, theme.primary.base.alpha(0.22))
                .placeholder("-", theme.color_text_placeholder)
                .focusable(true)
                .on_input_key_handler(KeyHandler::from_erased(|s, ev: &KeyEvent, _| {
                    let gs = s.downcast::<GalleryState>();
                    let mut handled = false;
                    mutate_doc::<QrDocState>(gs, "qrcode", "state", |d| match &ev.key {
                        Key::Text(ch) if d.base_edit.text.chars().count() < 60 => {
                            d.base_edit.text.push_str(ch);
                            handled = true;
                        }
                        Key::Backspace if !d.base_edit.text.is_empty() => {
                            d.base_edit.text.pop();
                            handled = true;
                        }
                        _ => {}
                    });
                    handled
                })),
        );
    let d_base = col()
        .gap(12.0)
        .items_center()
        .child(QrCode::new("qr-doc-base", val_or_dash).build(cx))
        .child(base_input);

    // 2. Icon (`demo/icon.tsx`)
    let d_icon = QrCode::new("qr-doc-icon", "https://ant.design/")
        .error_level(QrErrorLevel::H)
        .icon(&icons::ANT_DESIGN)
        .build(cx);

    // 3. Status (`demo/status.tsx`)
    let d_status = row()
        .gap(16.0)
        .flex_wrap()
        .child(
            QrCode::new("qr-doc-loading", "https://ant.design")
                .status(QrStatus::Loading)
                .build(cx),
        )
        .child(
            QrCode::new("qr-doc-expired", "https://ant.design")
                .status(st.expired_status)
                .on_refresh(|gs: &mut GalleryState| {
                    mutate_doc::<QrDocState>(gs, "qrcode", "state", |d| {
                        d.expired_status = QrStatus::Active;
                    });
                })
                .build(cx),
        )
        .child(
            QrCode::new("qr-doc-scanned", "https://ant.design")
                .status(QrStatus::Scanned)
                .build(cx),
        );

    // 4. customStatusRender (`demo/customStatusRender.tsx`)
    let d_custom_status = row()
        .gap(16.0)
        .flex_wrap()
        .child(
            QrCode::new("qr-doc-csr-loading", "https://ant.design")
                .status(QrStatus::Loading)
                .status_render(|_, cx| {
                    let t = cx.theme();
                    col()
                        .center()
                        .gap(6.0)
                        .child(Spin::new().key("csr-spin").build(cx))
                        .child(text("Loading...").font(t.font_sm()).color(t.color_text))
                })
                .build(cx),
        )
        .child(
            QrCode::new("qr-doc-csr-exp", "https://ant.design")
                .status(st.custom_expired_status)
                .on_refresh(|gs: &mut GalleryState| {
                    mutate_doc::<QrDocState>(gs, "qrcode", "state", |d| {
                        d.custom_expired_status = QrStatus::Active;
                    });
                })
                .status_render(|info, cx| {
                    let t = cx.theme();
                    col()
                        .center()
                        .gap(4.0)
                        .child(
                            row()
                                .gap(4.0)
                                .center_y()
                                .child(
                                    AntIcon::new(&icons::CLOSE_CIRCLE_FILLED)
                                        .size(15.0)
                                        .color(t.error.base)
                                        .build(cx),
                                )
                                .child(
                                    text(info.expired_text.clone())
                                        .font(t.font_sm())
                                        .color(t.color_text),
                                ),
                        )
                        .child(
                            Button::new(info.refresh_text.clone())
                                .key("csr-ref-btn")
                                .link_btn()
                                .on_press_handler(info.on_refresh.clone().unwrap())
                                .build(cx),
                        )
                })
                .build(cx),
        )
        .child(
            QrCode::new("qr-doc-csr-scan", "https://ant.design")
                .status(QrStatus::Scanned)
                .status_render(|info, cx| {
                    let t = cx.theme();
                    row()
                        .gap(4.0)
                        .center_y()
                        .child(
                            AntIcon::new(&icons::CHECK_CIRCLE_FILLED)
                                .size(15.0)
                                .color(t.success.base)
                                .build(cx),
                        )
                        .child(
                            text(info.scanned_text.clone())
                                .font(t.font_sm())
                                .color(t.color_text),
                        )
                })
                .build(cx),
        );

    // 5. Type (`demo/type.tsx`)
    let d_type = row()
        .gap(16.0)
        .flex_wrap()
        .child(
            QrCode::new("qr-doc-t-canvas", "https://ant.design/")
                .render_type(QrType::Canvas)
                .build(cx),
        )
        .child(
            QrCode::new("qr-doc-t-svg", "https://ant.design/")
                .render_type(QrType::Svg)
                .build(cx),
        );

    // 6. customSize (`demo/customSize.tsx`)
    let d_size = col()
        .gap(12.0)
        .items_start()
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new("Smaller")
                        .key("qr-doc-smaller")
                        .icon(&icons::MINUS)
                        .disabled(st.custom_size <= 48.0)
                        .on_press(|gs: &mut GalleryState| {
                            mutate_doc::<QrDocState>(gs, "qrcode", "state", |d| {
                                d.custom_size = (d.custom_size - 10.0).max(48.0);
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Larger")
                        .key("qr-doc-larger")
                        .icon(&icons::PLUS)
                        .disabled(st.custom_size >= 300.0)
                        .on_press(|gs: &mut GalleryState| {
                            mutate_doc::<QrDocState>(gs, "qrcode", "state", |d| {
                                d.custom_size = (d.custom_size + 10.0).min(300.0);
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            QrCode::new("qr-doc-sz", "https://ant.design/")
                .error_level(QrErrorLevel::H)
                .size(st.custom_size)
                .icon_size(st.custom_size / 4.0)
                .icon(&icons::ANT_DESIGN)
                .build(cx),
        );

    // 7. customColor (`demo/customColor.tsx`)
    let d_color = row()
        .gap(16.0)
        .flex_wrap()
        .child(
            QrCode::new("qr-doc-col-succ", "https://ant.design/")
                .color(theme.success.text)
                .build(cx),
        )
        .child(
            QrCode::new("qr-doc-col-info", "https://ant.design/")
                .color(theme.info.text)
                .bg_color(theme.color_bg_layout)
                .build(cx),
        );

    // 8. download (`demo/download.tsx`)
    let dl_type_lbl = if st.dl_type == QrType::Svg { "svg" } else { "canvas" };
    let dl_qr = QrCode::new("qr-doc-dl-code", "https://ant.design/")
        .render_type(st.dl_type)
        .bg_color(Color::WHITE.alpha(0.5))
        .icon(&icons::ANT_DESIGN);
    let svg_payload = dl_qr.to_svg_string(cx);
    let host = cx.host().clone();
    let d_download = col()
        .gap(12.0)
        .items_start()
        .child(
            Segmented::new("qr-doc-dl-seg", seg_opts(&["canvas", "svg"]), dl_type_lbl)
                .on_change(|gs: &mut GalleryState, val, _| {
                    mutate_doc::<QrDocState>(gs, "qrcode", "state", |d| {
                        d.dl_type = if val == "svg" { QrType::Svg } else { QrType::Canvas };
                    });
                })
                .build(cx),
        )
        .child(dl_qr.build(cx))
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("Download")
                        .key("qr-doc-dl-btn")
                        .primary()
                        .on_press(move |gs: &mut GalleryState| {
                            let ok = host.write_clipboard_text(&svg_payload);
                            mutate_doc::<QrDocState>(gs, "qrcode", "state", |d| {
                                d.dl_notice = Some(if ok {
                                    format!("Exported {} bytes SVG to host clipboard", svg_payload.len())
                                } else {
                                    format!("Prepared {} bytes QRCode SVG payload", svg_payload.len())
                                });
                            });
                        })
                        .build(cx),
                )
                .children(st.dl_notice.clone().map(|msg| {
                    text(msg).font(theme.font_sm()).color(theme.success.base)
                })),
        );

    // 9. errorlevel (`demo/errorlevel.tsx`)
    let err_lbl = match st.error_level {
        QrErrorLevel::L => "L",
        QrErrorLevel::M => "M",
        QrErrorLevel::Q => "Q",
        QrErrorLevel::H => "H",
    };
    let d_error = col()
        .gap(16.0)
        .items_start()
        .child(
            QrCode::new(
                "qr-doc-err",
                "https://gw.alipayobjects.com/zos/rmsportal/KDpgvguMpGfqaHPjicRK.svg",
            )
            .error_level(st.error_level)
            .build(cx),
        )
        .child(
            Segmented::new("qr-doc-err-seg", seg_opts(&["L", "M", "Q", "H"]), err_lbl)
                .on_change(|gs: &mut GalleryState, val, _| {
                    let lvl = match val {
                        "L" => QrErrorLevel::L,
                        "Q" => QrErrorLevel::Q,
                        "H" => QrErrorLevel::H,
                        _ => QrErrorLevel::M,
                    };
                    mutate_doc::<QrDocState>(gs, "qrcode", "state", |d| d.error_level = lvl);
                })
                .build(cx),
        );

    // 10. Popover (`demo/Popover.tsx`)
    let d_popover = Popover::new(
        "qr-doc-pop",
        Button::new("Hover me").key("qr-doc-pop-btn").primary().build(cx),
        QrCode::new("qr-doc-pop-qr", "https://ant.design")
            .bordered(false)
            .parts(PartModifiers::<QrCodePart>::default())
            .build(cx),
    )
    .trigger_mode(PopoverTrigger::Hover)
    .build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("qr-base", "基本使用 (base)", "实时输入网址文本同步生成 ISO/IEC 18004 二维码矩阵。", "QrCode::new(\"qr\", value).build(cx)", d_base),
            CodeBoxSpec::new("qr-icon", "带 Icon 的二维码 (icon)", "在 H 级纠错二维码中心嵌入品牌 Logo 图标遮罩。", "QrCode::new(\"qr\", url).error_level(QrErrorLevel::H).icon(&icons::ANT_DESIGN).build(cx)", d_icon),
            CodeBoxSpec::new("qr-status", "不同状态 (status)", "内置 Loading、Expired（带刷新回调）和 Scanned 状态遮罩。", "QrCode::new(\"qr\", url).status(QrStatus::Expired).build(cx)", d_status),
            CodeBoxSpec::new("qr-custom-status", "自定义状态渲染 (customStatusRender)", "通过 status_render 完全自定义 Loading / Expired / Scanned 遮罩内容。", "QrCode::new(...).status_render(|info, cx| ...).build(cx)", d_custom_status),
            CodeBoxSpec::new("qr-type", "自定义渲染类型 (type: canvas / svg)", "同时支持高清矢量 Canvas 与 SVG 渲染模式。", "QrCode::new(\"qr\", url).render_type(QrType::Svg).build(cx)", d_type),
            CodeBoxSpec::new("qr-custom-size", "自定义尺寸 (customSize)", "动态缩放二维码尺寸（48..300px）并按 size/4 等比缩放中心图标。", "QrCode::new(...).size(sz).icon_size(sz / 4.0).build(cx)", d_size),
            CodeBoxSpec::new("qr-custom-color", "自定义颜色 (customColor)", "使用设计令牌自定义前景码色与底层容器背景色。", "QrCode::new(...).color(t.info.text).bg_color(t.color_bg_layout).build(cx)", d_color),
            CodeBoxSpec::new("qr-download", "下载 / SVG 导出 (download)", "支持 canvas / svg 切换与生成完整 SVG 字符串并通过 host 剪贴板导出。", "let svg = qr.to_svg_string(cx); cx.host().write_clipboard_text(&svg);", d_download),
            CodeBoxSpec::new("qr-error-level", "纠错比例 (errorlevel: L / M / Q / H)", "切换 L/M/Q/H 实时重编码多块 Reed-Solomon 与 BCH 格式矩阵。", "QrCode::new(...).error_level(level).build(cx)", d_error),
            CodeBoxSpec::new("qr-popover", "高级用法：配合 Popover 使用", "将无边框二维码放入 Popover 气泡中随触发器弹出展示。", "Popover::new(..., trigger, QrCode::new(...).bordered(false).build(cx)).build(cx)", d_popover),
        ],
        vec![
            ApiRow::new("value / size", "二维码内容字符串与容器尺寸", "String / f32", "- / 160.0"),
            ApiRow::new("render_type", "渲染模式（Canvas | Svg）", "QrType", "Canvas"),
            ApiRow::new("error_level", "纠错等级（L / M / Q / H）", "QrErrorLevel", "M"),
            ApiRow::new("status / status_render", "遮罩状态与自定义状态渲染回调", "QrStatus / Fn(&QrStatusInfo, &UiCtx)", "Active / None"),
            ApiRow::new("icon / icon_size", "中心图标源与尺寸", "IconSource / f32", "None / 40.0"),
            ApiRow::new("parts", "语义化结构样式覆盖", "PartModifiers<QrCodePart>", "Default"),
        ],
        vec![
            TokenRow::new("QRCodeCoverBackgroundColor", "状态遮罩半透明背景", "Color", "colorBgContainer @ 96%"),
        ],
    )
}
