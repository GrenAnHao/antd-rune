//! Core Ant Design enums, placement helpers, and sRGB color utilities.

use rune::{Align, Color, Side};

/// Ant Design unified component size (`small`, `middle`, `large`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ComponentSize {
    Small,
    #[default]
    Middle,
    Large,
}

/// Ant Design v5/v6 surface variant for inputs, selects, cards, and form controls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Variant {
    #[default]
    Outlined,
    Filled,
    Borderless,
    Underlined,
}

/// Form field and feedback validation status.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ValidateStatus {
    Success,
    Warning,
    Error,
    Validating,
}

/// Ant Design's 13 preset categorical and semantic palette colors (`pink` aliases `magenta`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PresetColor {
    Blue,
    Purple,
    Cyan,
    Green,
    Magenta,
    Pink,
    Red,
    Orange,
    Yellow,
    Volcano,
    Geekblue,
    Gold,
    Lime,
}

impl PresetColor {
    /// All distinct preset colors with their canonical Ant Design display names.
    pub const ALL: &'static [(PresetColor, &'static str)] = &[
        (PresetColor::Blue, "blue"),
        (PresetColor::Purple, "purple"),
        (PresetColor::Cyan, "cyan"),
        (PresetColor::Green, "green"),
        (PresetColor::Magenta, "magenta"),
        (PresetColor::Red, "red"),
        (PresetColor::Orange, "orange"),
        (PresetColor::Yellow, "yellow"),
        (PresetColor::Volcano, "volcano"),
        (PresetColor::Geekblue, "geekblue"),
        (PresetColor::Gold, "gold"),
        (PresetColor::Lime, "lime"),
    ];

    /// Primary step-6 seed hex for this preset color.
    pub const fn seed(self) -> Color {
        match self {
            Self::Blue => hex(0x1677FF),
            Self::Purple => hex(0x722ED1),
            Self::Cyan => hex(0x13C2C2),
            Self::Green => hex(0x52C41A),
            Self::Magenta | Self::Pink => hex(0xEB2F96),
            Self::Red => hex(0xF5222D),
            Self::Orange => hex(0xFA8C16),
            Self::Yellow => hex(0xFADB14),
            Self::Volcano => hex(0xFA541C),
            Self::Geekblue => hex(0x2F54EB),
            Self::Gold => hex(0xFAAD14),
            Self::Lime => hex(0xA0D911),
        }
    }
}

/// Ant Design's 12 floating popup placements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Placement {
    Top,
    TopLeft,
    TopRight,
    #[default]
    Bottom,
    BottomLeft,
    BottomRight,
    Left,
    LeftTop,
    LeftBottom,
    Right,
    RightTop,
    RightBottom,
}

impl Placement {
    /// Converts to Rune's `(Side, Align)` anchor pair.
    pub const fn to_side_align(self) -> (Side, Align) {
        match self {
            Self::Top => (Side::Top, Align::Center),
            Self::TopLeft => (Side::Top, Align::Start),
            Self::TopRight => (Side::Top, Align::End),
            Self::Bottom => (Side::Bottom, Align::Center),
            Self::BottomLeft => (Side::Bottom, Align::Start),
            Self::BottomRight => (Side::Bottom, Align::End),
            Self::Left => (Side::Left, Align::Center),
            Self::LeftTop => (Side::Left, Align::Start),
            Self::LeftBottom => (Side::Left, Align::End),
            Self::Right => (Side::Right, Align::Center),
            Self::RightTop => (Side::Right, Align::Start),
            Self::RightBottom => (Side::Right, Align::End),
        }
    }
}

/// Exact IEC 61966-2-1 sRGB `u8` (`0..=255`) -> linear-light `[0.0, 1.0]` lookup table,
/// enabling zero-cost `const fn` construction of linear-sRGB `rune::Color` values.
#[allow(clippy::excessive_precision)]
pub const SRGB_U8_TO_LINEAR: [f32; 256] = [
    0.0, 0.000303526991, 0.000607053982, 0.000910580973, 0.00121410796, 0.00151763496, 0.00182116195, 0.00212468882,
    0.00242821593, 0.00273174280, 0.00303526991, 0.00334653584, 0.00367650739, 0.00402471703, 0.00439144205, 0.00477695325,
    0.00518151652, 0.00560539169, 0.00604883302, 0.00651209056, 0.00699541019, 0.00749903219, 0.00802319311, 0.00856812578,
    0.00913405884, 0.00972121768, 0.0103298230, 0.0109600937, 0.0116122449, 0.0122864880, 0.0129830325, 0.0137020834,
    0.0144438436, 0.0152085144, 0.0159962941, 0.0168073755, 0.0176419541, 0.0185002200, 0.0193823613, 0.0202885624,
    0.0212190095, 0.0221738853, 0.0231533665, 0.0241576321, 0.0251868591, 0.0262412224, 0.0273208916, 0.0284260400,
    0.0295568351, 0.0307134446, 0.0318960324, 0.0331047662, 0.0343398079, 0.0356013142, 0.0368894488, 0.0382043719,
    0.0395462364, 0.0409151986, 0.0423114114, 0.0437350310, 0.0451862030, 0.0466650873, 0.0481718257, 0.0497065671,
    0.0512694567, 0.0528606474, 0.0544802770, 0.0561284907, 0.0578054301, 0.0595112368, 0.0612460524, 0.0630100146,
    0.0648032650, 0.0666259378, 0.0684781671, 0.0703600943, 0.0722718537, 0.0742135718, 0.0761853829, 0.0781874210,
    0.0802198201, 0.0822827071, 0.0843762085, 0.0865004584, 0.0886555836, 0.0908417106, 0.0930589661, 0.0953074694,
    0.0975873470, 0.0998987257, 0.102241732, 0.104616486, 0.107023105, 0.109461710, 0.111932427, 0.114435375,
    0.116970666, 0.119538426, 0.122138776, 0.124771819, 0.127437681, 0.130136475, 0.132868320, 0.135633335,
    0.138431609, 0.141263291, 0.144128472, 0.147027269, 0.149959788, 0.152926147, 0.155926466, 0.158960834,
    0.162029371, 0.165132195, 0.168269396, 0.171441108, 0.174647406, 0.177888423, 0.181164250, 0.184474990,
    0.187820777, 0.191201687, 0.194617838, 0.198069319, 0.201556250, 0.205078736, 0.208636865, 0.212230757,
    0.215860501, 0.219526201, 0.223227963, 0.226965874, 0.230740055, 0.234550580, 0.238397568, 0.242281124,
    0.246201321, 0.250158280, 0.254152089, 0.258182853, 0.262250662, 0.266355604, 0.270497799, 0.274677306,
    0.278894275, 0.283148736, 0.287440836, 0.291770637, 0.296138257, 0.300543785, 0.304987311, 0.309468925,
    0.313988715, 0.318546772, 0.323143214, 0.327778101, 0.332451522, 0.337163627, 0.341914415, 0.346704066,
    0.351532608, 0.356400132, 0.361306787, 0.366252601, 0.371237695, 0.376262128, 0.381326020, 0.386429429,
    0.391572475, 0.396755219, 0.401977777, 0.407240212, 0.412542611, 0.417885065, 0.423267663, 0.428690493,
    0.434153646, 0.439657182, 0.445201188, 0.450785786, 0.456411034, 0.462076992, 0.467783809, 0.473531485,
    0.479320168, 0.485149950, 0.491020858, 0.496932983, 0.502886474, 0.508881330, 0.514917672, 0.520995557,
    0.527115107, 0.533276379, 0.539479494, 0.545724452, 0.552011430, 0.558340371, 0.564711511, 0.571124852,
    0.577580452, 0.584078431, 0.590618849, 0.597201765, 0.603827357, 0.610495567, 0.617206573, 0.623960376,
    0.630757153, 0.637596846, 0.644479692, 0.651405632, 0.658374846, 0.665387273, 0.672443151, 0.679542482,
    0.686685324, 0.693871737, 0.701101899, 0.708375752, 0.715693474, 0.723055124, 0.730460763, 0.737910390,
    0.745404184, 0.752942204, 0.760524511, 0.768151164, 0.775822222, 0.783537805, 0.791297913, 0.799102724,
    0.806952238, 0.814846575, 0.822785735, 0.830769897, 0.838799000, 0.846873224, 0.854992628, 0.863157213,
    0.871367097, 0.879622400, 0.887923121, 0.896269381, 0.904661179, 0.913098633, 0.921581864, 0.930110872,
    0.938685715, 0.947306514, 0.955973327, 0.964686275, 0.973445296, 0.982250571, 0.991102099, 1.0,
];

/// Decodes a single gamma-encoded sRGB channel (`0.0..=1.0`) to linear light (`0.0..=1.0`)
/// per IEC 61966-2-1 (`<= 0.04045 => x / 12.92`, else `((x + 0.055) / 1.055)^2.4`).
#[inline]
pub fn srgb_to_linear(c: f32) -> f32 {
    let x = c.clamp(0.0, 1.0) as f64;
    if x <= 0.04045 {
        (x / 12.92) as f32
    } else {
        ((x + 0.055) / 1.055).powf(2.4) as f32
    }
}

/// Encodes a single linear-light sRGB channel (`0.0..=1.0`) to gamma-encoded sRGB (`0.0..=1.0`)
/// per IEC 61966-2-1 (`<= 0.0031308 => 12.92 * c`, else `1.055 * c^(1/2.4) - 0.055`).
#[inline]
pub fn linear_to_srgb(c: f32) -> f32 {
    let x = c.clamp(0.0, 1.0) as f64;
    if x <= 0.0031308 {
        (12.92 * x) as f32
    } else {
        (1.055 * x.powf(1.0 / 2.4) - 0.055) as f32
    }
}

/// Constructs an opaque linear-sRGB `rune::Color` from a `0xRRGGBB` sRGB literal.
#[inline]
pub const fn hex(rgb: u32) -> Color {
    let r = ((rgb >> 16) & 0xFF) as u8;
    let g = ((rgb >> 8) & 0xFF) as u8;
    let b = (rgb & 0xFF) as u8;
    rgba(r, g, b, 1.0)
}

/// Constructs a linear-sRGB `rune::Color` from `0..=255` sRGB channels and `0.0..=1.0` alpha.
#[inline]
pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color {
        r: SRGB_U8_TO_LINEAR[r as usize],
        g: SRGB_U8_TO_LINEAR[g as usize],
        b: SRGB_U8_TO_LINEAR[b as usize],
        a,
    }
}

/// Straight-sRGB channel mix matching `@ant-design/colors` / TinyColor `mix(rgb1, rgb2, amount)`
/// where `weight` (`0.0..=1.0`) is the proportion of `fg` blended over `bg`, returning linear `Color`.
#[inline]
pub fn mix(fg: Color, bg: Color, weight: f32) -> Color {
    let w = weight.clamp(0.0, 1.0);
    let fg_r = linear_to_srgb(fg.r);
    let fg_g = linear_to_srgb(fg.g);
    let fg_b = linear_to_srgb(fg.b);
    let bg_r = linear_to_srgb(bg.r);
    let bg_g = linear_to_srgb(bg.g);
    let bg_b = linear_to_srgb(bg.b);
    Color {
        r: srgb_to_linear(bg_r + (fg_r - bg_r) * w),
        g: srgb_to_linear(bg_g + (fg_g - bg_g) * w),
        b: srgb_to_linear(bg_b + (fg_b - bg_b) * w),
        a: bg.a + (fg.a - bg.a) * w,
    }
}

/// Alpha-composites `fg` over `bg` in straight-sRGB space (Porter-Duff `src_over`), returning linear `Color`.
///
/// Useful for flattening translucent fills inside concentric borderless rings so outer rims never bleed through.
#[inline]
pub fn alpha_over(fg: Color, bg: Color) -> Color {
    let a_fg = fg.a.clamp(0.0, 1.0);
    let a_bg = bg.a.clamp(0.0, 1.0);
    let out_a = a_fg + a_bg * (1.0 - a_fg);
    if out_a <= 1e-6 {
        return Color::TRANSPARENT;
    }
    let fg_r = linear_to_srgb(fg.r);
    let fg_g = linear_to_srgb(fg.g);
    let fg_b = linear_to_srgb(fg.b);
    let bg_r = linear_to_srgb(bg.r);
    let bg_g = linear_to_srgb(bg.g);
    let bg_b = linear_to_srgb(bg.b);
    let inv = a_bg * (1.0 - a_fg);
    Color {
        r: srgb_to_linear((fg_r * a_fg + bg_r * inv) / out_a),
        g: srgb_to_linear((fg_g * a_fg + bg_g * inv) / out_a),
        b: srgb_to_linear((fg_b * a_fg + bg_b * inv) / out_a),
        a: out_a,
    }
}

/// Formats a linear-sRGB `Color` into `#RRGGBB` uppercase sRGB hex.
pub fn to_hex(c: Color) -> String {
    let r = (linear_to_srgb(c.r).clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (linear_to_srgb(c.g).clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (linear_to_srgb(c.b).clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// Parses `#RGB`, `#RRGGBB`, or `#RRGGBBAA` sRGB strings into linear-sRGB `Color`.
pub fn parse_hex(input: &str) -> Option<Color> {
    let s = input.trim().strip_prefix('#').unwrap_or(input.trim());
    match s.len() {
        3 => {
            let r = u8::from_str_radix(&s[0..1], 16).ok()?;
            let g = u8::from_str_radix(&s[1..2], 16).ok()?;
            let b = u8::from_str_radix(&s[2..3], 16).ok()?;
            Some(rgba(r * 17, g * 17, b * 17, 1.0))
        }
        6 => {
            let v = u32::from_str_radix(s, 16).ok()?;
            Some(hex(v))
        }
        8 => {
            let r = u8::from_str_radix(&s[0..2], 16).ok()?;
            let g = u8::from_str_radix(&s[2..4], 16).ok()?;
            let b = u8::from_str_radix(&s[4..6], 16).ok()?;
            let a = u8::from_str_radix(&s[6..8], 16).ok()? as f32 / 255.0;
            Some(rgba(r, g, b, a))
        }
        _ => None,
    }
}

/// Computes WCAG 2.1 relative luminance (`0.0..=1.0`) directly from linear-sRGB `rune::Color`.
#[inline]
pub fn relative_luminance(c: Color) -> f32 {
    0.2126 * c.r.clamp(0.0, 1.0) + 0.7152 * c.g.clamp(0.0, 1.0) + 0.0722 * c.b.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_lut_round_trips_all_256_bytes_and_matches_rune_decode() {
        for byte in 0u8..=255u8 {
            let lut = SRGB_U8_TO_LINEAR[byte as usize];
            let decoded = srgb_to_linear(byte as f32 / 255.0);
            assert!((lut - decoded).abs() < 1e-6, "byte {byte}: lut={lut} decoded={decoded}");
            let encoded = (linear_to_srgb(lut).clamp(0.0, 1.0) * 255.0).round() as u8;
            assert_eq!(encoded, byte, "byte {byte} round-tripped to {encoded}");
        }

        // Verify linear-sRGB decoding matches rune::color::hex("#1677FF") and avoids gamma wash.
        let primary = hex(0x1677FF);
        let rune_primary = rune::color::hex("#1677FF").expect("valid hex");
        assert!((primary.r - rune_primary.r).abs() < 1e-6);
        assert!((primary.g - rune_primary.g).abs() < 1e-6);
        assert!((primary.b - rune_primary.b).abs() < 1e-6);

        let dark_container = hex(0x141414);
        assert!(dark_container.r < 0.01, "#141414 in linear sRGB must be ~0.007, not 0.078");
        assert_eq!(to_hex(primary), "#1677FF");
        assert_eq!(to_hex(dark_container), "#141414");
        assert_eq!(to_hex(hex(0x001529)), "#001529");
        assert_eq!(to_hex(hex(0xD9D9D9)), "#D9D9D9");
    }

    #[test]
    fn srgb_mix_and_wcag_luminance_match_antd_color_math() {
        assert_eq!(to_hex(mix(hex(0xFFFFFF), hex(0x000000), 0.5)), "#808080");
        assert_eq!(to_hex(mix(hex(0x000000), hex(0xFFFFFF), 0.04)), "#F5F5F5");
        assert_eq!(to_hex(mix(hex(0xFFFFFF), hex(0x000000), 0.08)), "#141414");
        assert_eq!(to_hex(mix(hex(0xFFFFFF), hex(0x000000), 0.12)), "#1F1F1F");

        assert!((relative_luminance(hex(0x000000)) - 0.0).abs() < 1e-6);
        assert!((relative_luminance(hex(0xFFFFFF)) - 1.0).abs() < 1e-6);
        let lum_blue = relative_luminance(hex(0x1677FF));
        assert!((lum_blue - 0.2058).abs() < 0.002, "unexpected #1677FF luminance {lum_blue}");
    }
}
