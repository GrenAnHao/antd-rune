//! Dedicated doc pages for Data Display Part B (`qrcode`, `statistic`, `table`, `tag`,
//! `timeline`, `tree`). `popover`, `segmented`, `tooltip`, and `tour` live in standalone
//! `*_doc.rs` files.

#[path = "display_b_table.rs"]
mod display_b_table;
#[path = "display_b_nav.rs"]
mod display_b_nav;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Debug)]
struct DisplayBDemoState {
    qr_size: f32,
    qr_level: QrErrorLevel,
}

impl Default for DisplayBDemoState {
    fn default() -> Self {
        Self {
            qr_size: 160.0,
            qr_level: QrErrorLevel::H,
        }
    }
}

fn read_b(cx: &UiCtx) -> DisplayBDemoState {
    read_doc(cx, "state")
}

fn mutate_b(g: &mut GalleryState, slug: &str, f: impl FnOnce(&mut DisplayBDemoState)) {
    mutate_doc::<DisplayBDemoState>(g, slug, "state", f);
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    match meta.slug {
        "qrcode" => doc_qrcode(meta, s, cx),
        "statistic" => display_b_table::doc_statistic(meta, s, cx),
        "table" => display_b_table::doc_table(meta, s, cx),
        "tag" => display_b_table::doc_tag(meta, s, cx),
        "timeline" => display_b_nav::doc_timeline(meta, s, cx),
        _ => display_b_nav::doc_tree(meta, s, cx),
    }
}

fn doc_qrcode(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = read_b(cx);
    let status_key = match s.qr_status {
        QrStatus::Active => "Active",
        QrStatus::Expired => "Expired",
        QrStatus::Loading => "Loading",
        QrStatus::Scanned => "Scanned",
    };

    let d_status = col()
        .gap(16.0)
        .child(
            Segmented::new(
                "qr-status-seg",
                vec![
                    SegmentedOption::new("Active", "Active"),
                    SegmentedOption::new("Expired", "Expired"),
                    SegmentedOption::new("Loading", "Loading"),
                    SegmentedOption::new("Scanned", "Scanned"),
                ],
                status_key,
            )
            .on_change(|g: &mut GalleryState, v, _| {
                g.qr_status = match v {
                    "Expired" => QrStatus::Expired,
                    "Loading" => QrStatus::Loading,
                    "Scanned" => QrStatus::Scanned,
                    _ => QrStatus::Active,
                };
            })
            .build(cx),
        )
        .child(
            row()
                .flex_wrap()
                .gap(20.0)
                .center_y()
                .child(
                    QrCode::new("qr-doc-1", "https://ant-design.antgroup.com/")
                        .size(160.0)
                        .status(s.qr_status)
                        .on_refresh(|g: &mut GalleryState| {
                            g.qr_status = QrStatus::Active;
                            g.feedback.message.success("二维码已刷新");
                        })
                        .build(cx),
                )
                .child(
                    QrCode::new("qr-doc-exp-auto", "https://ant.design")
                        .size(160.0)
                        .status(QrStatus::Expired)
                        .build(cx),
                ),
        );

    let d_icon_color = row()
        .flex_wrap()
        .gap(14.0)
        .center_y()
        .child(
            QrCode::new("qr-doc-icon", "https://ant.design/")
                .size(138.0)
                .error_level(QrErrorLevel::H)
                .icon(&icons::ANT_DESIGN)
                .icon_size(36.0)
                .build(cx),
        )
        .child(
            QrCode::new("qr-doc-brand", "https://github.com/anomalyco/rune")
                .size(138.0)
                .color(theme.success.text)
                .build(cx),
        )
        .child(
            QrCode::new("qr-doc-bg", "https://ant.design")
                .size(138.0)
                .color(theme.info.text)
                .bg_color(theme.color_bg_layout)
                .build(cx),
        )
        .child(
            QrCode::new("qr-doc-borderless", "https://ant.design")
                .size(124.0)
                .bordered(false)
                .build(cx),
        );

    let lvl_key = match st.qr_level {
        QrErrorLevel::L => "L",
        QrErrorLevel::M => "M",
        QrErrorLevel::Q => "Q",
        QrErrorLevel::H => "H",
    };
    let d_size = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    ButtonGroup::new()
                        .child(
                            Button::new("Smaller")
                                .key("qr-sz-dec")
                                .icon(&icons::MINUS)
                                .size(ComponentSize::Small)
                                .disabled(st.qr_size <= 96.0)
                                .on_press(|g: &mut GalleryState| mutate_b(g, "qrcode", |d| d.qr_size = (d.qr_size - 16.0).max(96.0)))
                                .build(cx),
                        )
                        .child(
                            Button::new("Larger")
                                .key("qr-sz-inc")
                                .icon(&icons::PLUS)
                                .size(ComponentSize::Small)
                                .disabled(st.qr_size >= 224.0)
                                .on_press(|g: &mut GalleryState| mutate_b(g, "qrcode", |d| d.qr_size = (d.qr_size + 16.0).min(224.0)))
                                .build(cx),
                        )
                        .build(cx),
                )
                .child(
                    Segmented::new(
                        "qr-lvl-seg",
                        vec![
                            SegmentedOption::new("L", "L"),
                            SegmentedOption::new("M", "M"),
                            SegmentedOption::new("Q", "Q"),
                            SegmentedOption::new("H", "H"),
                        ],
                        lvl_key,
                    )
                    .size(ComponentSize::Small)
                    .on_change(|g: &mut GalleryState, v, _| {
                        mutate_b(g, "qrcode", |d| {
                            d.qr_level = match v {
                                "L" => QrErrorLevel::L,
                                "M" => QrErrorLevel::M,
                                "Q" => QrErrorLevel::Q,
                                _ => QrErrorLevel::H,
                            };
                        });
                    })
                    .build(cx),
                ),
        )
        .child(
            QrCode::new("qr-doc-custom-sz", "https://ant.design/")
                .size(st.qr_size)
                .error_level(st.qr_level)
                .icon(&icons::ANT_DESIGN)
                .icon_size(st.qr_size * 0.25)
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("qr-status", "不同状态 (Active / Expired / Loading / Scanned)", "12px 静区白底圆角容器，支持切换状态遮罩以及受控/非受控 Refresh 刷新。", "QrCode::new(\"qr\", \"https://ant.design\").status(s.qr_status).on_refresh(...).build(&theme)", d_status),
            CodeBoxSpec::new("qr-icon-color", "带 Icon、自定义配色与无边框", "内置居中官方 Logo 图标底框，支持自定义码色 color、背景色 bg_color 与 bordered(false)。", "QrCode::new(\"qr\", \"https://ant.design/\").icon(&icons::ANT_DESIGN).color(theme.success.text).build(&theme)", d_icon_color),
            CodeBoxSpec::new("qr-size", "自定义尺寸与纠错等级", "点击 Smaller / Larger 动态调整矢量二维码像素尺寸，支持 L/M/Q/H 纠错级别配置。", "QrCode::new(\"qr\", \"https://ant.design/\").size(192.0).error_level(QrErrorLevel::H).build(&theme)", d_size),
        ],
        vec![
            ApiRow::new("size", "二维码像素宽高（最小 64px）", "f32", "160.0"),
            ApiRow::new("status", "二维码遮罩状态", "QrStatus (Active | Expired | Loading | Scanned)", "Active"),
            ApiRow::new("icon / icon_size / icon_color", "中心图标、图标尺寸与着色", "&'static Icon / f32 / Color", "None / 40.0 / primary"),
            ApiRow::new("bordered", "是否显示 12px 静区内边距与 1px 描边", "bool", "true"),
            ApiRow::new("color / bg_color", "码点颜色与画布底色", "Option<Color>", "rgba(0,0,0,0.88) / #FFFFFF"),
            ApiRow::new("error_level / on_refresh", "纠错等级与 Expired 刷新回调", "QrErrorLevel / Fn", "M / None"),
        ],
        vec![
            TokenRow::new("QRCodeCoverBackgroundColor", "过期/加载遮罩底色", "Color", "colorBgContainer @ 96%"),
            TokenRow::new("padding_sm / border_radius_lg", "静区内边距与外框圆角", "f32", "12.0 / 8.0"),
        ],
    )
}
