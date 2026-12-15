//! Self-contained ISO/IEC 18004 Byte-mode QR Code matrix encoder (`L`/`M`/`Q`/`H`, Versions 1..=8)
//! + `QrCode` Rune component (`Data Display`) supporting `Canvas`/`Svg` modes, status masks,
//! `statusRender`, custom color/bg, center icon overlay, download SVG export, `QrCodePart`, and
//! uncontrolled refresh.

use std::rc::Rc;

use rune::{Color, Cursor, El, Shape, canvas_with, col, el, row, text};

use crate::context::UiCtx;
use crate::primitives::{IconSource, PartModifiers};
use crate::types::rgba;

#[path = "qrcode_encode.rs"]
mod qrcode_encode;
pub use qrcode_encode::{QrErrorLevel, encode_qr_matrix, encode_qr_matrix_with_level, qr_svg_markup};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct QrRefreshedState(bool);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QrStatus {
    #[default]
    Active,
    Expired,
    Loading,
    Scanned,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QrType {
    #[default]
    Canvas,
    Svg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QrCodePart {
    Root,
    Canvas,
    Icon,
    Cover,
}

/// Context passed into [`QrCode::status_render`].
#[derive(Clone)]
pub struct QrStatusInfo {
    pub status: QrStatus,
    pub expired_text: String,
    pub refresh_text: String,
    pub scanned_text: String,
    pub on_refresh: Option<rune::TxHandler>,
}

pub type QrStatusRenderFn = Rc<dyn Fn(&QrStatusInfo, &UiCtx) -> El>;

/// Vector GPU-rendered `QRCode` component supporting `Canvas`/`Svg` modes, custom colors,
/// center icon, L/M/Q/H error level, lazy `cx.locale()` status copy, `statusRender`,
/// `QrCodePart` semantic overrides, and `Active`/`Expired`/`Loading`/`Scanned` status masks.
pub struct QrCode {
    key: String,
    value: String,
    size: f32,
    color: Option<Color>,
    bg_color: Option<Color>,
    bordered: bool,
    status: QrStatus,
    error_level: QrErrorLevel,
    render_type: QrType,
    icon: Option<IconSource>,
    icon_size: f32,
    icon_color: Option<Color>,
    expired_text: Option<String>,
    refresh_text: Option<String>,
    scanned_text: Option<String>,
    on_refresh: Option<rune::TxHandler>,
    status_render: Option<QrStatusRenderFn>,
    parts: PartModifiers<QrCodePart>,
}

impl QrCode {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
            size: 160.0,
            color: None,
            bg_color: None,
            bordered: true,
            status: QrStatus::Active,
            error_level: QrErrorLevel::M,
            render_type: QrType::Canvas,
            icon: None,
            icon_size: 40.0,
            icon_color: None,
            expired_text: None,
            refresh_text: None,
            scanned_text: None,
            on_refresh: None,
            status_render: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(48.0);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn bg_color(mut self, bg: Color) -> Self {
        self.bg_color = Some(bg);
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn status(mut self, status: QrStatus) -> Self {
        self.status = status;
        self
    }

    pub fn error_level(mut self, level: QrErrorLevel) -> Self {
        self.error_level = level;
        self
    }

    /// Selects `Canvas` (default) or `Svg` rendering mode (`qr-code/demo/type.tsx`).
    pub fn render_type(mut self, render_type: QrType) -> Self {
        self.render_type = render_type;
        self
    }

    /// Centers an official icon inside a clean white rounded badge over the QR matrix (`qr-code/demo/icon.tsx`).
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = size.clamp(14.0, 64.0);
        self
    }

    pub fn icon_color(mut self, color: Color) -> Self {
        self.icon_color = Some(color);
        self
    }

    /// Overrides the expired status message (defaults to `cx.locale().qrcode.expired`).
    pub fn expired_text(mut self, label: impl Into<String>) -> Self {
        self.expired_text = Some(label.into());
        self
    }

    /// Overrides the refresh action label (defaults to `cx.locale().qrcode.refresh`).
    pub fn refresh_text(mut self, label: impl Into<String>) -> Self {
        self.refresh_text = Some(label.into());
        self
    }

    /// Overrides the scanned status label (defaults to `cx.locale().qrcode.scanned`).
    pub fn scanned_text(mut self, label: impl Into<String>) -> Self {
        self.scanned_text = Some(label.into());
        self
    }

    pub fn on_refresh<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_refresh = Some(rune::TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Custom status overlay renderer (`qr-code/demo/customStatusRender.tsx`).
    pub fn status_render(mut self, f: impl Fn(&QrStatusInfo, &UiCtx) -> El + 'static) -> Self {
        self.status_render = Some(Rc::new(f));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<QrCodePart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn map_root(mut self, f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    pub fn map_part(
        mut self,
        part: QrCodePart,
        f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Generates an SVG representation matching this `QRCode` configuration.
    pub fn to_svg_string(&self, cx: &UiCtx) -> String {
        let fg = self.color.unwrap_or_else(|| rgba(0, 0, 0, 0.88));
        let bg = self.bg_color.unwrap_or(cx.theme().color_bg_container);
        qr_svg_markup(&self.value, self.error_level, self.size, fg, bg)
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let qr_loc = &cx.locale().qrcode;
        let store = cx.store();
        let scope = cx.scope();

        let matrix = encode_qr_matrix_with_level(&self.value, self.error_level);
        let n = matrix.len().max(1) as f32;
        let fg = self.color.unwrap_or_else(|| rgba(0, 0, 0, 0.88));
        let bg = self.bg_color.unwrap_or(Color::WHITE);
        let pad = if self.bordered { 12.0 } else { 0.0 };
        let radius = if self.bordered { theme.border_radius_lg } else { 0.0 };
        let inner_sz = (self.size - 2.0 * pad).max(32.0);

        let effective_status = if self.status == QrStatus::Expired
            && self.on_refresh.is_none()
            && store
                .get::<QrRefreshedState>(scope, &self.key)
                .is_some_and(|st| st.0)
        {
            QrStatus::Active
        } else {
            self.status
        };

        let mode_lbl = match self.render_type {
            QrType::Canvas => "QRCode canvas",
            QrType::Svg => "QRCode svg",
        };
        let qr_canvas = canvas_with(move |box_sz, _scale| {
            let mod_w = box_sz[0] / n;
            let mod_h = box_sz[1] / n;
            let mut shape = Shape::new();
            for (r, row_bits) in matrix.iter().enumerate() {
                for (c, &dark) in row_bits.iter().enumerate() {
                    if dark {
                        shape = shape.rect([c as f32 * mod_w, r as f32 * mod_h, mod_w, mod_h], fg);
                    }
                }
            }
            shape
        })
        .key(format!("{}/canvas", self.key))
        .role("img")
        .label(mode_lbl)
        .size(inner_sz, inner_sz);
        let qr_canvas = self.parts.apply_part(QrCodePart::Canvas, qr_canvas, theme);

        let mut card = el()
            .key(self.key.clone())
            .w(self.size)
            .h(self.size)
            .padding(pad)
            .radius(radius)
            .clip_rounded(radius)
            .fill(bg)
            .center()
            .child(qr_canvas);

        if let Some(ic) = self.icon {
            let box_sz = self.icon_size.min(inner_sz * 0.34).max(16.0);
            let glyph_sz = (box_sz * 0.62).max(10.0);
            let ic_col = self.icon_color.unwrap_or(theme.primary.base);
            let badge = el()
                .key(format!("{}/icon", self.key))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .center()
                .child(
                    el().w(box_sz)
                        .h(box_sz)
                        .radius(theme.border_radius_sm)
                        .fill(bg)
                        .border(2.0, bg)
                        .center()
                        .child(
                            crate::icons::AntIcon::new(ic)
                                .size(glyph_sz)
                                .color(ic_col)
                                .build(cx),
                        ),
                );
            card = card.child(self.parts.apply_part(QrCodePart::Icon, badge, theme));
        }

        if self.bordered {
            card = card.border(1.0, theme.color_border_secondary);
        }

        if effective_status != QrStatus::Active {
            let expired_lbl = self
                .expired_text
                .unwrap_or_else(|| qr_loc.expired.clone());
            let refresh_lbl = self
                .refresh_text
                .unwrap_or_else(|| qr_loc.refresh.clone());
            let scanned_lbl = self
                .scanned_text
                .unwrap_or_else(|| qr_loc.scanned.clone());
            let refresh_handler = if let Some(rh) = self.on_refresh {
                rh
            } else {
                let st = store.clone();
                let sc = scope.to_owned();
                let k = self.key.clone();
                rune::TxHandler::from_erased(move |_, _| {
                    st.set(&sc, &k, QrRefreshedState(true));
                })
            };

            let mut mask = col()
                .key(format!("{}/cover", self.key))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .px(8.0)
                .radius(radius)
                .fill(theme.color_bg_container.alpha(0.96))
                .center()
                .gap(6.0);

            if let Some(custom) = self.status_render {
                let info = QrStatusInfo {
                    status: effective_status,
                    expired_text: expired_lbl,
                    refresh_text: refresh_lbl,
                    scanned_text: scanned_lbl,
                    on_refresh: Some(refresh_handler),
                };
                mask = mask.child(custom(&info, cx));
            } else {
                match effective_status {
                    QrStatus::Expired => {
                        mask = mask.child(
                            text(expired_lbl)
                                .font(theme.font_base())
                                .color(theme.color_text)
                                .wrap(),
                        );
                        let ref_btn = row()
                            .key(format!("{}/refresh", self.key))
                            .role("button")
                            .label(refresh_lbl.clone())
                            .px(8.0)
                            .py(2.0)
                            .gap(5.0)
                            .center_y()
                            .radius(theme.border_radius_sm)
                            .hover_group_pointer()
                            .hover_fill(theme.color_fill_tertiary)
                            .cursor(Cursor::Pointer)
                            .focusable(true)
                            .keyboard_focus_only()
                            .on_press(refresh_handler)
                            .child(
                                crate::icons::AntIcon::new(&crate::icons::RELOAD)
                                    .size(14.0)
                                    .color(theme.primary.base)
                                    .group_color(theme.primary.hover)
                                    .build(cx),
                            )
                            .child(
                                text(refresh_lbl)
                                    .font(theme.font_base())
                                    .color(theme.primary.base)
                                    .group_color(theme.primary.hover),
                            );
                        mask = mask.child(ref_btn);
                    }
                    QrStatus::Loading => {
                        mask = mask.child(
                            crate::feedback::Spin::new()
                                .key(format!("{}/spin", self.key))
                                .build(cx),
                        );
                    }
                    QrStatus::Scanned => {
                        mask = mask.child(
                            row()
                                .gap(6.0)
                                .center_y()
                                .child(
                                    crate::icons::AntIcon::new(&crate::icons::CHECK_CIRCLE_FILLED)
                                        .size(16.0)
                                        .color(theme.success.base)
                                        .build(cx),
                                )
                                .child(
                                    text(scanned_lbl)
                                        .font(theme.font_base())
                                        .color(theme.color_text),
                                ),
                        );
                    }
                    QrStatus::Active => {}
                }
            }
            card = card.child(self.parts.apply_part(QrCodePart::Cover, mask, theme));
        }

        self.parts.apply_root(card, theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_encoder_builds_valid_finder_patterns() {
        let m = encode_qr_matrix("https://ant.design");
        let n = m.len();
        assert!(n >= 21);
        assert!(m[0][0] && m[0][6] && m[6][0] && m[6][6] && m[3][3]);
        assert!(m[0][n - 1] && m[6][n - 7] && m[3][n - 4]);
        assert!(m[n - 1][0] && m[n - 7][6] && m[n - 4][3]);
    }

    #[test]
    fn qr_error_levels_produce_distinct_matrices_and_svg() {
        let url = "https://gw.alipayobjects.com/zos/rmsportal/KDpgvguMpGfqaHPjicRK.svg";
        let ml = encode_qr_matrix_with_level(url, QrErrorLevel::L);
        let mh = encode_qr_matrix_with_level(url, QrErrorLevel::H);
        assert!(mh.len() > ml.len(), "H level requires larger QR version for long URL");
        let svg = qr_svg_markup("https://ant.design", QrErrorLevel::M, 160.0, Color::BLACK, Color::WHITE);
        assert!(svg.starts_with("<svg ") && svg.contains("<path d=\""));
    }
}
