//! Pure-Rust ISO/IEC 18004 Byte-mode QR Code matrix encoder (`L`/`M`/`Q`/`H`, Versions 1..=8)
//! and SVG string serialization.

use std::fmt::Write as _;

use rune::Color;

use crate::types::linear_to_srgb;

/// QR Code error correction level (`L` 7%, `M` 15%, `Q` 25%, `H` 30%).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QrErrorLevel {
    L,
    #[default]
    M,
    Q,
    H,
}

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

#[derive(Clone, Copy)]
struct VersionSpec {
    ver: usize,
    g1_blocks: usize,
    g1_data: usize,
    g2_blocks: usize,
    g2_data: usize,
    ec_per_block: usize,
}

impl VersionSpec {
    const fn total_data(&self) -> usize {
        self.g1_blocks * self.g1_data + self.g2_blocks * self.g2_data
    }
}

const fn version_spec(ver: usize, level: QrErrorLevel) -> VersionSpec {
    use QrErrorLevel::*;
    match (ver, level) {
        (1, L) => VersionSpec { ver: 1, g1_blocks: 1, g1_data: 19, g2_blocks: 0, g2_data: 0, ec_per_block: 7 },
        (1, M) => VersionSpec { ver: 1, g1_blocks: 1, g1_data: 16, g2_blocks: 0, g2_data: 0, ec_per_block: 10 },
        (1, Q) => VersionSpec { ver: 1, g1_blocks: 1, g1_data: 13, g2_blocks: 0, g2_data: 0, ec_per_block: 13 },
        (1, H) => VersionSpec { ver: 1, g1_blocks: 1, g1_data: 9, g2_blocks: 0, g2_data: 0, ec_per_block: 17 },
        (2, L) => VersionSpec { ver: 2, g1_blocks: 1, g1_data: 34, g2_blocks: 0, g2_data: 0, ec_per_block: 10 },
        (2, M) => VersionSpec { ver: 2, g1_blocks: 1, g1_data: 28, g2_blocks: 0, g2_data: 0, ec_per_block: 16 },
        (2, Q) => VersionSpec { ver: 2, g1_blocks: 1, g1_data: 22, g2_blocks: 0, g2_data: 0, ec_per_block: 22 },
        (2, H) => VersionSpec { ver: 2, g1_blocks: 1, g1_data: 16, g2_blocks: 0, g2_data: 0, ec_per_block: 28 },
        (3, L) => VersionSpec { ver: 3, g1_blocks: 1, g1_data: 55, g2_blocks: 0, g2_data: 0, ec_per_block: 15 },
        (3, M) => VersionSpec { ver: 3, g1_blocks: 1, g1_data: 44, g2_blocks: 0, g2_data: 0, ec_per_block: 26 },
        (3, Q) => VersionSpec { ver: 3, g1_blocks: 2, g1_data: 17, g2_blocks: 0, g2_data: 0, ec_per_block: 18 },
        (3, H) => VersionSpec { ver: 3, g1_blocks: 2, g1_data: 13, g2_blocks: 0, g2_data: 0, ec_per_block: 22 },
        (4, L) => VersionSpec { ver: 4, g1_blocks: 1, g1_data: 80, g2_blocks: 0, g2_data: 0, ec_per_block: 20 },
        (4, M) => VersionSpec { ver: 4, g1_blocks: 2, g1_data: 32, g2_blocks: 0, g2_data: 0, ec_per_block: 18 },
        (4, Q) => VersionSpec { ver: 4, g1_blocks: 2, g1_data: 24, g2_blocks: 0, g2_data: 0, ec_per_block: 26 },
        (4, H) => VersionSpec { ver: 4, g1_blocks: 4, g1_data: 9, g2_blocks: 0, g2_data: 0, ec_per_block: 16 },
        (5, L) => VersionSpec { ver: 5, g1_blocks: 1, g1_data: 108, g2_blocks: 0, g2_data: 0, ec_per_block: 26 },
        (5, M) => VersionSpec { ver: 5, g1_blocks: 2, g1_data: 43, g2_blocks: 0, g2_data: 0, ec_per_block: 24 },
        (5, Q) => VersionSpec { ver: 5, g1_blocks: 2, g1_data: 15, g2_blocks: 2, g2_data: 16, ec_per_block: 18 },
        (5, H) => VersionSpec { ver: 5, g1_blocks: 2, g1_data: 11, g2_blocks: 2, g2_data: 12, ec_per_block: 22 },
        (6, L) => VersionSpec { ver: 6, g1_blocks: 2, g1_data: 68, g2_blocks: 0, g2_data: 0, ec_per_block: 18 },
        (6, M) => VersionSpec { ver: 6, g1_blocks: 4, g1_data: 27, g2_blocks: 0, g2_data: 0, ec_per_block: 16 },
        (6, Q) => VersionSpec { ver: 6, g1_blocks: 4, g1_data: 19, g2_blocks: 0, g2_data: 0, ec_per_block: 24 },
        (6, H) => VersionSpec { ver: 6, g1_blocks: 4, g1_data: 15, g2_blocks: 0, g2_data: 0, ec_per_block: 28 },
        (7, L) => VersionSpec { ver: 7, g1_blocks: 2, g1_data: 78, g2_blocks: 0, g2_data: 0, ec_per_block: 18 },
        (7, M) => VersionSpec { ver: 7, g1_blocks: 4, g1_data: 31, g2_blocks: 0, g2_data: 0, ec_per_block: 18 },
        (7, Q) => VersionSpec { ver: 7, g1_blocks: 2, g1_data: 14, g2_blocks: 4, g2_data: 15, ec_per_block: 18 },
        (7, H) => VersionSpec { ver: 7, g1_blocks: 4, g1_data: 13, g2_blocks: 1, g2_data: 14, ec_per_block: 26 },
        (8, L) => VersionSpec { ver: 8, g1_blocks: 2, g1_data: 97, g2_blocks: 0, g2_data: 0, ec_per_block: 24 },
        (8, M) => VersionSpec { ver: 8, g1_blocks: 2, g1_data: 38, g2_blocks: 2, g2_data: 39, ec_per_block: 22 },
        (8, Q) => VersionSpec { ver: 8, g1_blocks: 4, g1_data: 18, g2_blocks: 2, g2_data: 19, ec_per_block: 22 },
        (_, H) | (_, _) => VersionSpec { ver: 8, g1_blocks: 4, g1_data: 14, g2_blocks: 2, g2_data: 15, ec_per_block: 26 },
    }
}

fn align_centers(ver: usize) -> &'static [usize] {
    match ver {
        1 => &[],
        2 => &[6, 18],
        3 => &[6, 22],
        4 => &[6, 26],
        5 => &[6, 30],
        6 => &[6, 34],
        7 => &[6, 22, 38],
        _ => &[6, 24, 42],
    }
}

const fn bch_format(level: QrErrorLevel) -> u16 {
    let ec_bits: u16 = match level {
        QrErrorLevel::L => 0b01,
        QrErrorLevel::M => 0b00,
        QrErrorLevel::Q => 0b11,
        QrErrorLevel::H => 0b10,
    };
    let data = ec_bits << 3;
    let mut rem = data << 10;
    let poly: u16 = 0b101_0011_0111;
    let mut shift = 4i32;
    while shift >= 0 {
        if (rem >> (shift + 10)) & 1 != 0 {
            rem ^= poly << shift;
        }
        shift -= 1;
    }
    ((data << 10) | rem) ^ 0b101_0100_0001_0010
}

const fn bch_version(ver: usize) -> u32 {
    let mut rem = (ver as u32) << 12;
    let poly: u32 = 0x1F25;
    let mut shift = 5i32;
    while shift >= 0 {
        if (rem >> (shift + 12)) & 1 != 0 {
            rem ^= poly << shift;
        }
        shift -= 1;
    }
    ((ver as u32) << 12) | rem
}

/// Encodes UTF-8 `text` into a square boolean QR matrix (`true` = dark module) using ECC level `L`.
pub fn encode_qr_matrix(text: &str) -> Vec<Vec<bool>> {
    encode_qr_matrix_with_level(text, QrErrorLevel::L)
}

/// Encodes UTF-8 `text` into a square boolean QR matrix honoring [`QrErrorLevel`] (`L`/`M`/`Q`/`H`).
pub fn encode_qr_matrix_with_level(text: &str, level: QrErrorLevel) -> Vec<Vec<bool>> {
    let bytes = text.as_bytes();
    let spec = (1..=8)
        .map(|v| version_spec(v, level))
        .find(|s| bytes.len() + 2 <= s.total_data())
        .unwrap_or_else(|| version_spec(8, level));

    let data_cap = spec.total_data();
    let payload = &bytes[..bytes.len().min(data_cap.saturating_sub(2))];
    let size = 17 + spec.ver * 4;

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
    let mut raw_data: Vec<u8> = bits
        .chunks_exact(8)
        .map(|c| c.iter().fold(0u8, |acc, &b| (acc << 1) | b))
        .collect();
    let pads = [0xECu8, 0x11u8];
    let mut pi = 0;
    while raw_data.len() < data_cap {
        raw_data.push(pads[pi % 2]);
        pi += 1;
    }

    let mut data_blocks = Vec::with_capacity(spec.g1_blocks + spec.g2_blocks);
    let mut ec_blocks = Vec::with_capacity(spec.g1_blocks + spec.g2_blocks);
    let mut offset = 0;
    for _ in 0..spec.g1_blocks {
        let blk = &raw_data[offset..offset + spec.g1_data];
        data_blocks.push(blk.to_vec());
        ec_blocks.push(rs_remainder(blk, spec.ec_per_block));
        offset += spec.g1_data;
    }
    for _ in 0..spec.g2_blocks {
        let blk = &raw_data[offset..offset + spec.g2_data];
        data_blocks.push(blk.to_vec());
        ec_blocks.push(rs_remainder(blk, spec.ec_per_block));
        offset += spec.g2_data;
    }

    let max_d = spec.g1_data.max(spec.g2_data);
    let mut codewords = Vec::with_capacity(
        data_cap + (spec.g1_blocks + spec.g2_blocks) * spec.ec_per_block,
    );
    for col in 0..max_d {
        for blk in &data_blocks {
            if let Some(&b) = blk.get(col) {
                codewords.push(b);
            }
        }
    }
    for col in 0..spec.ec_per_block {
        for ec in &ec_blocks {
            if let Some(&b) = ec.get(col) {
                codewords.push(b);
            }
        }
    }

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
                    let in_box = (0..7).contains(&dr) && (0..7).contains(&dc);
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

    let centers = align_centers(spec.ver);
    for &ar in centers {
        for &ac in centers {
            let overlaps_finder =
                (ar <= 8 && ac <= 8) || (ar <= 8 && ac >= size - 8) || (ar >= size - 8 && ac <= 8);
            if overlaps_finder {
                continue;
            }
            for dr in -2i32..=2 {
                for dc in -2i32..=2 {
                    let r = (ar as i32 + dr) as usize;
                    let c = (ac as i32 + dc) as usize;
                    let dark = dr.abs() == 2 || dc.abs() == 2 || (dr == 0 && dc == 0);
                    set_fixed(r, c, dark);
                }
            }
        }
    }

    if spec.ver >= 7 {
        let vinfo = bch_version(spec.ver);
        for i in 0..18 {
            let dark = ((vinfo >> i) & 1) == 1;
            let r = i / 3;
            let c = size - 11 + (i % 3);
            set_fixed(r, c, dark);
            set_fixed(c, r, dark);
        }
    }
    drop(set_fixed);

    for i in 0..=8 {
        fixed[8][i] = true;
        fixed[i][8] = true;
    }
    for i in 0..8 {
        fixed[8][size - 1 - i] = true;
        fixed[size - 1 - i][8] = true;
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

    let fmt = bch_format(level);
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

fn color_css_hex(c: Color) -> String {
    let r = (linear_to_srgb(c.r).clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (linear_to_srgb(c.g).clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (linear_to_srgb(c.b).clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// Serializes the encoded QR matrix into a clean standalone `<svg>` document string.
pub fn qr_svg_markup(
    value: &str,
    level: QrErrorLevel,
    size: f32,
    fg: Color,
    bg: Color,
) -> String {
    let matrix = encode_qr_matrix_with_level(value, level);
    let n = matrix.len().max(1);
    let fg_hex = color_css_hex(fg);
    let bg_hex = color_css_hex(bg);
    let mut path = String::new();
    for (r, row_bits) in matrix.iter().enumerate() {
        for (c, &dark) in row_bits.iter().enumerate() {
            if dark {
                let _ = write!(path, "M{c},{r}h1v1h-1z");
            }
        }
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{s}\" height=\"{s}\" viewBox=\"0 0 {n} {n}\"><rect width=\"{n}\" height=\"{n}\" fill=\"{bg_hex}\"/><path d=\"{path}\" fill=\"{fg_hex}\"/></svg>",
        s = size.round() as i32
    )
}
