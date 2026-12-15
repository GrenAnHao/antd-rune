//! Composable Ant Design theme algorithms: `Default`, `Dark`, and `Compact`.

use rune::{Color, Shadow};

use super::seed::SeedToken;
use crate::types::{hex, mix, rgba};

/// Theme derivation algorithms matching Ant Design `theme.defaultAlgorithm`, `darkAlgorithm`,
/// and `compactAlgorithm` (composable in a slice or `Vec`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemeAlgorithm {
    #[default]
    Default,
    Dark,
    Compact,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct AlgorithmFlags {
    pub dark: bool,
    pub compact: bool,
}

impl AlgorithmFlags {
    pub(crate) fn from_slice(algorithms: &[ThemeAlgorithm]) -> Self {
        let mut dark = false;
        let mut compact = false;
        for alg in algorithms {
            match alg {
                ThemeAlgorithm::Default => {}
                ThemeAlgorithm::Dark => dark = true,
                ThemeAlgorithm::Compact => compact = true,
            }
        }
        Self { dark, compact }
    }
}

pub(crate) struct SurfaceTokens {
    pub color_bg_base: Color,
    pub color_text_base: Color,
    pub color_bg_layout: Color,
    pub color_bg_container: Color,
    pub color_bg_elevated: Color,
    pub color_bg_spotlight: Color,
    pub color_bg_mask: Color,
    pub color_text: Color,
    pub color_text_secondary: Color,
    pub color_text_tertiary: Color,
    pub color_text_quaternary: Color,
    pub color_border: Color,
    pub color_border_secondary: Color,
    pub color_split: Color,
    pub color_fill: Color,
    pub color_fill_secondary: Color,
    pub color_fill_tertiary: Color,
    pub color_fill_quaternary: Color,
    pub color_fill_alter: Color,
    pub color_bg_container_disabled: Color,
}

impl SurfaceTokens {
    pub(crate) fn derive(dark: bool, seed: &SeedToken) -> Self {
        let color_bg_base = seed
            .color_bg_base
            .unwrap_or_else(|| if dark { hex(0x000000) } else { hex(0xFFFFFF) });
        let color_text_base = seed
            .color_text_base
            .unwrap_or_else(|| if dark { hex(0xFFFFFF) } else { hex(0x000000) });
        let custom_bg = seed.color_bg_base.is_some();

        if dark {
            let container = if custom_bg { mix(hex(0xFFFFFF), color_bg_base, 0.08) } else { hex(0x141414) };
            let elevated = if custom_bg { mix(hex(0xFFFFFF), color_bg_base, 0.12) } else { hex(0x1F1F1F) };
            let spotlight = if custom_bg { mix(hex(0xFFFFFF), color_bg_base, 0.26) } else { hex(0x424242) };
            let border_sec = if custom_bg { mix(hex(0xFFFFFF), color_bg_base, 0.19) } else { hex(0x303030) };
            let fill_alter = if custom_bg { mix(color_text_base, container, 0.04) } else { hex(0x1D1D1D) };
            Self {
                color_bg_base,
                color_text_base,
                color_bg_layout: color_bg_base,
                color_bg_container: container,
                color_bg_elevated: elevated,
                color_bg_spotlight: spotlight,
                color_bg_mask: rgba(0, 0, 0, 0.45),
                color_text: color_text_base.alpha(0.85),
                color_text_secondary: color_text_base.alpha(0.65),
                color_text_tertiary: color_text_base.alpha(0.45),
                color_text_quaternary: color_text_base.alpha(0.25),
                color_border: spotlight,
                color_border_secondary: border_sec,
                color_split: rgba(253, 253, 253, 0.12),
                color_fill: color_text_base.alpha(0.18),
                color_fill_secondary: color_text_base.alpha(0.12),
                color_fill_tertiary: color_text_base.alpha(0.08),
                color_fill_quaternary: color_text_base.alpha(0.04),
                color_fill_alter: fill_alter,
                color_bg_container_disabled: color_text_base.alpha(0.08),
            }
        } else {
            let layout = if custom_bg { mix(hex(0x000000), color_bg_base, 0.04) } else { hex(0xF5F5F5) };
            let border = if custom_bg { mix(hex(0x000000), color_bg_base, 0.15) } else { hex(0xD9D9D9) };
            let border_sec = if custom_bg { mix(hex(0x000000), color_bg_base, 0.06) } else { hex(0xF0F0F0) };
            let fill_alter = if custom_bg { mix(color_text_base, color_bg_base, 0.02) } else { hex(0xFAFAFA) };
            Self {
                color_bg_base,
                color_text_base,
                color_bg_layout: layout,
                color_bg_container: color_bg_base,
                color_bg_elevated: color_bg_base,
                color_bg_spotlight: rgba(0, 0, 0, 0.85),
                color_bg_mask: rgba(0, 0, 0, 0.45),
                color_text: color_text_base.alpha(0.88),
                color_text_secondary: color_text_base.alpha(0.65),
                color_text_tertiary: color_text_base.alpha(0.45),
                color_text_quaternary: color_text_base.alpha(0.25),
                color_border: border,
                color_border_secondary: border_sec,
                color_split: rgba(5, 5, 5, 0.06),
                color_fill: color_text_base.alpha(0.15),
                color_fill_secondary: color_text_base.alpha(0.06),
                color_fill_tertiary: color_text_base.alpha(0.04),
                color_fill_quaternary: color_text_base.alpha(0.02),
                color_fill_alter: fill_alter,
                color_bg_container_disabled: color_text_base.alpha(0.04),
            }
        }
    }
}

pub(crate) fn derive_shadows(dark: bool) -> (Vec<Shadow>, Vec<Shadow>, Vec<Shadow>, Vec<Shadow>) {
    let tertiary = vec![
        Shadow { y: 1.0, blur: 2.0, color: rgba(0, 0, 0, if dark { 0.24 } else { 0.05 }), ..Shadow::default() },
        Shadow { y: 1.0, blur: 6.0, spread: -1.0, color: rgba(0, 0, 0, if dark { 0.16 } else { 0.03 }), ..Shadow::default() },
        Shadow { y: 2.0, blur: 4.0, color: rgba(0, 0, 0, if dark { 0.16 } else { 0.03 }), ..Shadow::default() },
    ];
    let secondary = vec![
        Shadow { y: 6.0, blur: 16.0, color: rgba(0, 0, 0, if dark { 0.36 } else { 0.08 }), ..Shadow::default() },
        Shadow { y: 3.0, blur: 6.0, spread: -4.0, color: rgba(0, 0, 0, if dark { 0.48 } else { 0.12 }), ..Shadow::default() },
        Shadow { y: 9.0, blur: 28.0, spread: 8.0, color: rgba(0, 0, 0, if dark { 0.24 } else { 0.05 }), ..Shadow::default() },
    ];
    let card = vec![
        Shadow { y: 1.0, blur: 2.0, spread: -2.0, color: rgba(0, 0, 0, if dark { 0.36 } else { 0.16 }), ..Shadow::default() },
        Shadow { y: 3.0, blur: 6.0, color: rgba(0, 0, 0, if dark { 0.28 } else { 0.12 }), ..Shadow::default() },
        Shadow { y: 5.0, blur: 12.0, spread: 4.0, color: rgba(0, 0, 0, if dark { 0.22 } else { 0.09 }), ..Shadow::default() },
    ];
    (secondary.clone(), secondary, tertiary, card)
}
