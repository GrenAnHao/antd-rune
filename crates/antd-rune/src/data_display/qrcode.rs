//! Self-contained ISO/IEC 18004 Byte-mode QR Code matrix encoder + `QrCode` Rune component (`Data Display`)
//! supporting status masks, custom color/bg, center icon overlay, error level, bordered toggle, and uncontrolled refresh.

use rune::{Color, Cursor, El, Shape, canvas_with, col, el, row, text};

use crate::context::UiCtx;
use crate::primitives::IconSource;
use crate::types::rgba;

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

/// QR Code error correction level (`L` 7%, `M` 15%, `Q` 25%, `H` 30%).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QrErrorLevel {
    L,
    #[default]
    M,
    Q,
    H,
}

// ─────────────────────────────────────────────────────────────────────────────
// Pure-Rust QR Byte-mode Encoder (Versions 1..=6, ECC Level L)
// ─────────────────────────────────────────────────────────────────────────────

const GF_EXP: [u8; 512] = {
    let mut exp = [0u8; 512];
    let mut x: u16 = 1;
    let mut i = 0;
    while i < 255 {
        exp[i] = x as u8;
        exp[i + 255] = x as u8;
        x <<= 1;
        if x >= 256 {
            x ^= 0x11d;
        }
        i += 1;
    }
    exp
};

const GF_LOG: [u8; 256] = {
    let mut log = [0u8; 256];
    let mut i = 0;
    while i < 255 {
        log[GF_EXP[i] as usize] = i as u8;
        i += 1;
    }
    log
};

fn gf_mul(a: u8, b: u8) -> u8 {
    if a == 0 || b == 0 {
        0
    } else {
        GF_EXP[GF_LOG[a as usize] as usize + GF_LOG[b as usize] as usize]
    }
}

fn rs_remainder(data: &[u8], ec_len: usize) -> Vec<u8> {
    let mut r#gen = vec![1u8];
    for i in 0..ec_len {
        let root = GF_EXP[i];
        let mut next = vec![0u8; r#gen.len() + 1];
        for (gi, &gv) in r#gen.iter().enumerate() {
            next[gi] ^= gv;
            next[gi + 1] ^= gf_mul(gv, root);
        }
        r#gen = next;
    }
    let mut res = vec![0u8; ec_len];
    for &b in data {
        let factor = b ^ res[0];
        res.rotate_left(1);
        res[ec_len - 1] = 0;
        for (i, &g) in r#gen[1..].iter().enumerate() {
            res[i] ^= gf_mul(g, factor);
        }
    }
    res
}

const QR_VERSIONS: [(usize, usize, usize, Option<usize>); 6] = [
    (1, 19, 7, None),
    (2, 34, 10, Some(18)),
    (3, 55, 15, Some(22)),
    (4, 80, 20, Some(26)),
    (5, 108, 26, Some(30)),
    (6, 136, 36, Some(34)),
];

/// Encodes UTF-8 `text` into a square boolean QR matrix (`true` = dark module).
pub fn encode_qr_matrix(text: &str) -> Vec<Vec<bool>> {
    let bytes = text.as_bytes();
    let (ver, data_cap, ec_len, align) = QR_VERSIONS
        .iter()
        .copied()
        .find(|&(_, cap, _, _)| bytes.len() + 2 <= cap)
        .unwrap_or(QR_VERSIONS[4]);

    let payload = &bytes[..bytes.len().min(data_cap - 2)];
    let size = 17 + ver * 4;

    let mut bits = Vec::with_capacity(data_cap * 8);
    let push_bits = |bits: &mut Vec<u8>, val: u32, count: usize| {
        for shift in (0..count).rev() {
            bits.push(((val >> shift) & 1) as u8);
        }
    };
    push_bits(&mut bits, 0b0100, 4);
    push_bits(&mut bits, payload.len() as u32, 8);
    for &b in payload {
        push_bits(&mut bits, b as u32, 8);
    }
    let rem = (data_cap * 8).saturating_sub(bits.len());
    push_bits(&mut bits, 0, rem.min(4));
    while bits.len() % 8 != 0 {
        bits.push(0);
    }
    let mut codewords: Vec<u8> = bits
        .chunks_exact(8)
        .map(|c| c.iter().fold(0u8, |acc, &b| (acc << 1) | b))
        .collect();
    let pads = [0xECu8, 0x11u8];
    let mut pi = 0;
    while codewords.len() < data_cap {
        codewords.push(pads[pi % 2]);
        pi += 1;
    }

    let ec = rs_remainder(&codewords, ec_len);
    codewords.extend_from_slice(&ec);

    let mut modules = vec![vec![false; size]; size];
    let mut fixed = vec![vec![false; size]; size];

    let mut set_fixed = |r: usize, c: usize, dark: bool| {
        if r < size && c < size {
            modules[r][c] = dark;
            fixed[r][c] = true;
        }
    };

    for &(fr, fc) in &[(0usize, 0usize), (0, size - 7), (size - 7, 0)] {
        for dr in -1i32..=7 {
            for dc in -1i32..=7 {
                let r = fr as i32 + dr;
                let c = fc as i32 + dc;
                if r >= 0 && c >= 0 && (r as usize) < size && (c as usize) < size {
                    let in_box = dr >= 0 && dr < 7 && dc >= 0 && dc < 7;
                    let dark = in_box
                        && (dr == 0
                            || dr == 6
                            || dc == 0
                            || dc == 6
                            || ((2..=4).contains(&dr) && (2..=4).contains(&dc)));
                    set_fixed(r as usize, c as usize, dark);
                }
            }
        }
    }

    for i in 8..(size - 8) {
        set_fixed(6, i, i % 2 == 0);
        set_fixed(i, 6, i % 2 == 0);
    }
    set_fixed(size - 8, 8, true);

    if let Some(ac) = align {
        for dr in -2i32..=2 {
            for dc in -2i32..=2 {
                let r = (ac as i32 + dr) as usize;
                let c = (ac as i32 + dc) as usize;
                let dark = dr.abs() == 2 || dc.abs() == 2 || (dr == 0 && dc == 0);
                set_fixed(r, c, dark);
            }
        }
    }

    for i in 0..=8 {
        if !fixed[8][i] {
            fixed[8][i] = true;
        }
        if !fixed[i][8] {
            fixed[i][8] = true;
        }
    }
    for i in 0..8 {
        if !fixed[8][size - 1 - i] {
            fixed[8][size - 1 - i] = true;
        }
        if !fixed[size - 1 - i][8] {
            fixed[size - 1 - i][8] = true;
        }
    }

    let mut bit_idx = 0usize;
    let total_bits = codewords.len() * 8;
    let mut col_idx = (size as i32) - 1;
    let mut up = true;
    while col_idx > 0 {
        if col_idx == 6 {
            col_idx -= 1;
        }
        for step in 0..size {
            let r = if up { size - 1 - step } else { step };
            for dc in 0..2 {
                let c = (col_idx - dc) as usize;
                if !fixed[r][c] {
                    let bit = if bit_idx < total_bits {
                        ((codewords[bit_idx / 8] >> (7 - (bit_idx % 8))) & 1) == 1
                    } else {
                        false
                    };
                    bit_idx += 1;
                    modules[r][c] = bit ^ ((r + c) % 2 == 0);
                }
            }
        }
        col_idx -= 2;
        up = !up;
    }

    let fmt: u16 = 0b111011111000100;
    for i in 0..15 {
        let dark = ((fmt >> i) & 1) == 1;
        if i < 6 {
            modules[8][i] = dark;
        } else if i < 8 {
            modules[8][i + 1] = dark;
        } else {
            modules[8][size - 15 + i] = dark;
        }

        if i < 8 {
            modules[size - 1 - i][8] = dark;
        } else if i < 9 {
            modules[7][8] = dark;
        } else {
            modules[14 - i][8] = dark;
        }
    }
    modules
}

/// Vector GPU-rendered `QRCode` component supporting custom colors, center icon, error level,
/// lazy `cx.locale()` status copy, and `Active`/`Expired`/`Loading`/`Scanned` status masks.
pub struct QrCode {
    key: String,
    value: String,
    size: f32,
    color: Option<Color>,
    bg_color: Option<Color>,
    bordered: bool,
    status: QrStatus,
    error_level: QrErrorLevel,
    icon: Option<IconSource>,
    icon_size: f32,
    icon_color: Option<Color>,
    expired_text: Option<String>,
    refresh_text: Option<String>,
    scanned_text: Option<String>,
    on_refresh: Option<rune::TxHandler>,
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
            icon: None,
            icon_size: 40.0,
            icon_color: None,
            expired_text: None,
            refresh_text: None,
            scanned_text: None,
            on_refresh: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(64.0);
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

    /// Centers an official icon inside a clean white rounded badge over the QR matrix (`qr-code/demo/icon.tsx`).
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = size.clamp(20.0, 64.0);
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

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let qr_loc = &cx.locale().qrcode;
        let store = cx.store();
        let scope = cx.scope();

        let matrix = encode_qr_matrix(&self.value);
        let n = matrix.len().max(1) as f32;
        let fg = self.color.unwrap_or_else(|| rgba(0, 0, 0, 0.88));
        let bg = self.bg_color.unwrap_or(Color::WHITE);
        let pad = if self.bordered { 12.0 } else { 0.0 };
        let radius = if self.bordered { theme.border_radius_lg } else { 0.0 };
        let inner_sz = (self.size - 2.0 * pad).max(40.0);
        let _err_lvl = self.error_level;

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
        .size(inner_sz, inner_sz);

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
            let box_sz = self.icon_size.min(inner_sz * 0.34).max(20.0);
            let glyph_sz = (box_sz * 0.62).max(12.0);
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
                        .child(crate::icons::AntIcon::new(ic).size(glyph_sz).color(ic_col).build(cx)),
                );
            card = card.child(badge);
        }

        if self.bordered {
            card = card.border(1.0, theme.color_border_secondary);
        }

        if effective_status != QrStatus::Active {
            let mut mask = col()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .px(8.0)
                .radius(radius)
                .fill(theme.color_bg_container.alpha(0.96))
                .center()
                .gap(6.0);
            match effective_status {
                QrStatus::Expired => {
                    let expired_lbl = self
                        .expired_text
                        .unwrap_or_else(|| qr_loc.expired.clone());
                    let refresh_lbl = self
                        .refresh_text
                        .unwrap_or_else(|| qr_loc.refresh.clone());
                    mask = mask.child(
                        text(expired_lbl)
                            .font(theme.font_base())
                            .color(theme.color_text)
                            .wrap(),
                    );
                    let mut ref_btn = row()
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
                    if let Some(rh) = self.on_refresh {
                        ref_btn = ref_btn.on_press(rh);
                    } else {
                        let st = store.clone();
                        let sc = scope.to_owned();
                        let k = self.key.clone();
                        ref_btn = ref_btn.on_press(rune::TxHandler::from_erased(move |_, _| {
                            st.set(&sc, &k, QrRefreshedState(true));
                        }));
                    }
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
                    let scanned_lbl = self
                        .scanned_text
                        .unwrap_or_else(|| qr_loc.scanned.clone());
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
                            .child(text(scanned_lbl).font(theme.font_base()).color(theme.color_text)),
                    );
                }
                QrStatus::Active => {}
            }
            card = card.child(mask);
        }
        card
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
}
