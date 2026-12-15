//! `@ant-design/colors` 10-step HSV palette derivation for light and dark algorithms.

use rune::Color;

use crate::types::{PresetColor, hex, linear_to_srgb, mix, srgb_to_linear};

const HUE_STEP: f32 = 2.0;
const SATURATION_STEP: f32 = 0.16;
const SATURATION_STEP_2: f32 = 0.05;
const BRIGHTNESS_STEP_1: f32 = 0.05;
const BRIGHTNESS_STEP_2: f32 = 0.15;
const LIGHT_COLOR_COUNT: usize = 5;
const DARK_COLOR_COUNT: usize = 4;

const DARK_COLOR_MAP: [(usize, f32); 10] = [
    (7, 0.15),
    (6, 0.25),
    (5, 0.30),
    (5, 0.45),
    (5, 0.65),
    (5, 0.85),
    (4, 0.90),
    (3, 0.95),
    (2, 0.97),
    (1, 0.98),
];

/// Converts a linear-sRGB `Color` to sRGB-space `(h_deg, s_0_1, v_0_1)`.
pub fn rgb_to_hsv(c: Color) -> (f32, f32, f32) {
    let r = linear_to_srgb(c.r).clamp(0.0, 1.0);
    let g = linear_to_srgb(c.g).clamp(0.0, 1.0);
    let b = linear_to_srgb(c.b).clamp(0.0, 1.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let s = if max <= 0.0 { 0.0 } else { d / max };
    let h = if d <= 1e-6 {
        0.0
    } else if (max - r).abs() < 1e-6 {
        let mut deg = 60.0 * ((g - b) / d);
        if deg < 0.0 {
            deg += 360.0;
        }
        deg
    } else if (max - g).abs() < 1e-6 {
        60.0 * (((b - r) / d) + 2.0)
    } else {
        60.0 * (((r - g) / d) + 4.0)
    };
    (h, s, max)
}

/// Converts sRGB-space `(h_deg, s_0_1, v_0_1)` to an opaque linear-sRGB `Color`.
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Color {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    Color {
        r: srgb_to_linear(r1 + m),
        g: srgb_to_linear(g1 + m),
        b: srgb_to_linear(b1 + m),
        a: 1.0,
    }
}

fn get_hue(h: f32, i: usize, light: bool) -> f32 {
    let h_round = h.round();
    let offset = HUE_STEP * i as f32;
    let mut hue = if h_round >= 60.0 && h_round <= 240.0 {
        if light { h_round - offset } else { h_round + offset }
    } else if light {
        h_round + offset
    } else {
        h_round - offset
    };
    if hue < 0.0 {
        hue += 360.0;
    } else if hue >= 360.0 {
        hue -= 360.0;
    }
    hue
}

fn get_saturation(h: f32, s: f32, i: usize, light: bool) -> f32 {
    if h == 0.0 && s == 0.0 {
        return s;
    }
    let mut sat = if light {
        s - SATURATION_STEP * i as f32
    } else if i == DARK_COLOR_COUNT {
        s + SATURATION_STEP
    } else {
        s + SATURATION_STEP_2 * i as f32
    };
    if sat > 1.0 {
        sat = 1.0;
    }
    if light && i == LIGHT_COLOR_COUNT && sat > 0.1 {
        sat = 0.1;
    }
    if sat < 0.06 {
        sat = 0.06;
    }
    (sat * 100.0).round() / 100.0
}

fn get_value(v: f32, i: usize, light: bool) -> f32 {
    let val = if light {
        v + BRIGHTNESS_STEP_1 * i as f32
    } else {
        v - BRIGHTNESS_STEP_2 * i as f32
    };
    (val.clamp(0.0, 1.0) * 100.0).round() / 100.0
}

/// Generates Ant Design's 10-step color palette (`[step1 .. step10]`, with `index 5 == seed` in light mode).
pub fn generate_palette(seed: Color, dark: bool, bg: Option<Color>) -> [Color; 10] {
    let (h, s, v) = rgb_to_hsv(seed);
    let mut light = [Color::TRANSPARENT; 10];

    for i in (1..=LIGHT_COLOR_COUNT).rev() {
        let idx = LIGHT_COLOR_COUNT - i;
        let hue = get_hue(h, i, true);
        let sat = get_saturation(h, s, i, true);
        let val = get_value(v, i, true);
        light[idx] = hsv_to_rgb(hue, sat, val);
    }

    light[5] = Color { a: 1.0, ..seed };

    for i in 1..=DARK_COLOR_COUNT {
        let idx = 5 + i;
        let hue = get_hue(h, i, false);
        let sat = get_saturation(h, s, i, false);
        let val = get_value(v, i, false);
        light[idx] = hsv_to_rgb(hue, sat, val);
    }

    if !dark {
        return light;
    }

    let bg_color = bg.unwrap_or_else(|| hex(0x141414));
    let mut out = [Color::TRANSPARENT; 10];
    for (slot, &(light_idx, weight)) in DARK_COLOR_MAP.iter().enumerate() {
        out[slot] = mix(light[light_idx], bg_color, weight);
    }
    out
}

impl PresetColor {
    /// Generates the 10-step color ramp for this preset color under light or dark mode.
    pub fn palette(self, dark: bool, bg: Option<Color>) -> [Color; 10] {
        generate_palette(self.seed(), dark, bg)
    }
}

/// Named color ramp aliases matching Ant Design's 10 functional color tokens (`1..=10`).
#[derive(Clone, Copy, Debug)]
pub struct ColorRamp {
    pub steps: [Color; 10],
    /// Step 1: faintest tinted background (`#E6F4FF` for blue).
    pub bg: Color,
    /// Step 2: hovered tinted background.
    pub bg_hover: Color,
    /// Step 3: tinted border.
    pub border: Color,
    /// Step 4: hovered tinted border.
    pub border_hover: Color,
    /// Step 5: hover fill for solid controls (`#4096FF` for blue).
    pub hover: Color,
    /// Step 6: primary seed color (`#1677FF` for blue).
    pub base: Color,
    /// Step 7: pressed/active fill (`#0958D9` for blue).
    pub active: Color,
    /// Step 8: hovered text on tinted bg.
    pub text_hover: Color,
    /// Step 9: high-contrast text.
    pub text: Color,
    /// Step 10: active/darkest text.
    pub text_active: Color,
}

impl ColorRamp {
    /// Wraps a 10-step palette array into named Ant Design semantic roles.
    pub const fn from_steps(steps: [Color; 10]) -> Self {
        Self {
            steps,
            bg: steps[0],
            bg_hover: steps[1],
            border: steps[2],
            border_hover: steps[3],
            hover: steps[4],
            base: steps[5],
            active: steps[6],
            text_hover: steps[7],
            text: steps[8],
            text_active: steps[9],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::to_hex;

    fn parse_rgb_bytes(hex_str: &str) -> [i32; 3] {
        let s = hex_str.trim_start_matches('#');
        [
            i32::from_str_radix(&s[0..2], 16).expect("r"),
            i32::from_str_radix(&s[2..4], 16).expect("g"),
            i32::from_str_radix(&s[4..6], 16).expect("b"),
        ]
    }

    #[test]
    fn blue_seed_generates_all_10_canonical_light_steps() {
        let ramp = generate_palette(hex(0x1677FF), false, None);
        let expected = [
            "#E6F4FF", "#BAE0FF", "#91CAFF", "#69B1FF", "#4096FF",
            "#1677FF", "#0958D9", "#003EB3", "#002C8C", "#001D66",
        ];
        for (idx, exp) in expected.iter().enumerate() {
            let actual = to_hex(ramp[idx]);
            let [ar, ag, ab] = parse_rgb_bytes(&actual);
            let [er, eg, eb] = parse_rgb_bytes(exp);
            assert!(
                (ar - er).abs() <= 1 && (ag - eg).abs() <= 1 && (ab - eb).abs() <= 1,
                "light step {}: expected {}, got {}",
                idx + 1,
                exp,
                actual
            );
        }
        assert_eq!(to_hex(ramp[0]), "#E6F4FF");
        assert_eq!(to_hex(ramp[4]), "#4096FF");
        assert_eq!(to_hex(ramp[5]), "#1677FF");
        assert_eq!(to_hex(ramp[6]), "#0958D9");
    }

    #[test]
    fn dark_algorithm_blends_into_dark_container_base_matching_antd_colors() {
        let dark_ramp = generate_palette(hex(0x1677FF), true, None);
        let expected_dark = [
            "#111A2C", "#112545", "#15325B", "#15417E", "#1554AD",
            "#1668DC", "#3C89E8", "#65A9F3", "#8DC5F8", "#B7DCFA",
        ];
        for (idx, exp) in expected_dark.iter().enumerate() {
            let actual = to_hex(dark_ramp[idx]);
            let [ar, ag, ab] = parse_rgb_bytes(&actual);
            let [er, eg, eb] = parse_rgb_bytes(exp);
            assert!(
                (ar - er).abs() <= 1 && (ag - eg).abs() <= 1 && (ab - eb).abs() <= 1,
                "dark step {}: expected {}, got {}",
                idx + 1,
                exp,
                actual
            );
        }
    }

    #[test]
    fn hsv_round_trips_all_preset_colors() {
        for &(preset, name) in PresetColor::ALL {
            let seed = preset.seed();
            let (h, s, v) = rgb_to_hsv(seed);
            let rt = hsv_to_rgb(h, s, v);
            assert_eq!(to_hex(rt), to_hex(seed), "preset {name} HSV round-trip mismatch");
        }
    }
}
