//! Resolved `AntTheme` (MapToken + AliasToken + ComponentTokens) and `ConfigProvider`.

use rune::{Color, El, Shadow, TextStyle};

use super::algorithm::{AlgorithmFlags, ThemeAlgorithm};
use super::palette::{ColorRamp, generate_palette};
use super::seed::{ComponentTokenOverrides, SeedToken, ThemeConfig};
use crate::types::{ComponentSize, PresetColor, hex, mix, relative_luminance, rgba};

/// Resolved Ant Design design tokens ready for every component `.build(&theme)`.
#[derive(Clone, Debug)]
pub struct AntTheme {
    pub dark: bool,
    pub compact: bool,
    pub wireframe: bool,
    pub motion: bool,
    pub component_size: ComponentSize,
    pub viewport_width: f32,
    pub seed: SeedToken,

    // Surfaces (Three-layer model + spotlight + mask)
    pub color_bg_base: Color,
    pub color_bg_layout: Color,
    pub color_bg_container: Color,
    pub color_bg_elevated: Color,
    pub color_bg_spotlight: Color,
    pub color_bg_mask: Color,
    pub color_bg_text_hover: Color,
    pub color_bg_text_active: Color,

    // Neutral Text (rgba steps 0.88 / 0.65 / 0.45 / 0.25)
    pub color_text_base: Color,
    pub color_text: Color,
    pub color_text_secondary: Color,
    pub color_text_tertiary: Color,
    pub color_text_quaternary: Color,
    pub color_text_disabled: Color,
    pub color_text_placeholder: Color,
    pub color_text_light_solid: Color,

    // Borders, Splits & Fills
    pub color_border: Color,
    pub color_border_secondary: Color,
    pub color_split: Color,
    pub color_fill: Color,
    pub color_fill_secondary: Color,
    pub color_fill_tertiary: Color,
    pub color_fill_quaternary: Color,
    pub color_fill_alter: Color,
    pub color_bg_container_disabled: Color,

    // Semantic Ramps
    pub primary: ColorRamp,
    pub success: ColorRamp,
    pub warning: ColorRamp,
    pub error: ColorRamp,
    pub info: ColorRamp,
    pub link: ColorRamp,

    // Typography sizes & line heights
    pub font_size: f32,
    pub font_size_sm: f32,
    pub font_size_lg: f32,
    pub font_size_xl: f32,
    pub font_size_heading_1: f32,
    pub font_size_heading_2: f32,
    pub font_size_heading_3: f32,
    pub font_size_heading_4: f32,
    pub font_size_heading_5: f32,
    pub line_height_base: f32,
    pub line_height_sm: f32,
    pub line_height_lg: f32,
    pub font_weight_strong: f32,

    // Radii
    pub border_radius: f32,
    pub border_radius_xs: f32,
    pub border_radius_sm: f32,
    pub border_radius_lg: f32,

    // Spacing (4px grid; tighter when compact)
    pub padding_xxs: f32,
    pub padding_xs: f32,
    pub padding_sm: f32,
    pub padding: f32,
    pub padding_md: f32,
    pub padding_lg: f32,
    pub padding_xl: f32,
    pub margin_xxs: f32,
    pub margin_xs: f32,
    pub margin_sm: f32,
    pub margin: f32,
    pub margin_md: f32,
    pub margin_lg: f32,
    pub margin_xl: f32,

    // Control heights
    pub control_height_xs: f32,
    pub control_height_sm: f32,
    pub control_height: f32,
    pub control_height_lg: f32,

    // Shadows
    pub box_shadow: Vec<Shadow>,
    pub box_shadow_secondary: Vec<Shadow>,
    pub box_shadow_tertiary: Vec<Shadow>,
    pub box_shadow_card: Vec<Shadow>,

    // Component-level resolved tokens
    pub components: ResolvedComponentTokens,
}

/// Component-specific resolved tokens (matching Ant Design's Component Token layer).
#[derive(Clone, Debug)]
pub struct ResolvedComponentTokens {
    pub button_primary_color: Color,
    pub button_font_weight: f32,
    pub input_bg: Color,
    pub table_header_bg: Color,
    pub table_row_hover_bg: Color,
    pub card_padding_lg: f32,
    pub modal_header_bg: Color,
    pub menu_dark_bg: Color,
    pub menu_dark_item_bg: Color,
    pub menu_item_height: f32,
    pub tabs_ink_bar_color: Color,
    pub layout_sider_bg: Color,
    pub layout_header_bg: Color,
    pub layout_header_height: f32,
}

impl Default for AntTheme {
    fn default() -> Self {
        Self::light()
    }
}

impl AntTheme {
    /// Default Ant Design v6 light theme (`#1677FF`, 6px radius, 14px base font).
    pub fn light() -> Self {
        Self::from_config(&ThemeConfig::default())
    }

    /// Default Ant Design v6 dark theme (`#141414` container, `#000000` layout).
    pub fn dark() -> Self {
        Self::from_config(&ThemeConfig {
            algorithms: vec![ThemeAlgorithm::Dark],
            ..ThemeConfig::default()
        })
    }

    /// Compact light theme (`controlHeight: 28`, tighter padding).
    pub fn compact() -> Self {
        Self::from_config(&ThemeConfig {
            algorithms: vec![ThemeAlgorithm::Compact],
            ..ThemeConfig::default()
        })
    }

    /// Compact dark theme (`[Dark, Compact]`).
    pub fn dark_compact() -> Self {
        Self::from_config(&ThemeConfig {
            algorithms: vec![ThemeAlgorithm::Dark, ThemeAlgorithm::Compact],
            ..ThemeConfig::default()
        })
    }

    /// Resolves a full `AntTheme` from a `ThemeConfig` (`seed` + `algorithms` + `components`).
    pub fn from_config(cfg: &ThemeConfig) -> Self {
        let flags = AlgorithmFlags::from_slice(&cfg.algorithms);
        let dark = flags.dark;
        let compact = flags.compact;
        let seed = cfg.seed.clone();

        let color_bg_base = seed
            .color_bg_base
            .unwrap_or_else(|| if dark { hex(0x000000) } else { hex(0xFFFFFF) });
        let color_text_base = seed
            .color_text_base
            .unwrap_or_else(|| if dark { hex(0xFFFFFF) } else { hex(0x000000) });

        let (
            color_bg_layout,
            color_bg_container,
            color_bg_elevated,
            color_bg_spotlight,
            color_bg_mask,
            color_text,
            color_text_secondary,
            color_text_tertiary,
            color_text_quaternary,
            color_border,
            color_border_secondary,
            color_split,
            color_fill,
            color_fill_secondary,
            color_fill_tertiary,
            color_fill_quaternary,
            color_fill_alter,
            color_bg_container_disabled,
        ) = if dark {
            let custom_bg = seed.color_bg_base.is_some();
            let container = if custom_bg {
                mix(hex(0xFFFFFF), color_bg_base, 0.08)
            } else {
                hex(0x141414)
            };
            let elevated = if custom_bg {
                mix(hex(0xFFFFFF), color_bg_base, 0.12)
            } else {
                hex(0x1F1F1F)
            };
            let spotlight = if custom_bg {
                mix(hex(0xFFFFFF), color_bg_base, 0.26)
            } else {
                hex(0x424242)
            };
            let border_sec = if custom_bg {
                mix(hex(0xFFFFFF), color_bg_base, 0.19)
            } else {
                hex(0x303030)
            };
            let fill_alter = if custom_bg {
                mix(color_text_base, container, 0.04)
            } else {
                hex(0x1D1D1D)
            };
            (
                color_bg_base,
                container,
                elevated,
                spotlight,
                rgba(0, 0, 0, 0.45),
                color_text_base.alpha(0.85),
                color_text_base.alpha(0.65),
                color_text_base.alpha(0.45),
                color_text_base.alpha(0.25),
                spotlight,
                border_sec,
                rgba(253, 253, 253, 0.12),
                color_text_base.alpha(0.18),
                color_text_base.alpha(0.12),
                color_text_base.alpha(0.08),
                color_text_base.alpha(0.04),
                fill_alter,
                color_text_base.alpha(0.08),
            )
        } else {
            let custom_bg = seed.color_bg_base.is_some();
            let layout = if custom_bg {
                mix(hex(0x000000), color_bg_base, 0.04)
            } else {
                hex(0xF5F5F5)
            };
            let border = if custom_bg {
                mix(hex(0x000000), color_bg_base, 0.15)
            } else {
                hex(0xD9D9D9)
            };
            let border_sec = if custom_bg {
                mix(hex(0x000000), color_bg_base, 0.06)
            } else {
                hex(0xF0F0F0)
            };
            let fill_alter = if custom_bg {
                mix(color_text_base, color_bg_base, 0.02)
            } else {
                hex(0xFAFAFA)
            };
            (
                layout,
                color_bg_base,
                color_bg_base,
                rgba(0, 0, 0, 0.85),
                rgba(0, 0, 0, 0.45),
                color_text_base.alpha(0.88),
                color_text_base.alpha(0.65),
                color_text_base.alpha(0.45),
                color_text_base.alpha(0.25),
                border,
                border_sec,
                rgba(5, 5, 5, 0.06),
                color_text_base.alpha(0.15),
                color_text_base.alpha(0.06),
                color_text_base.alpha(0.04),
                color_text_base.alpha(0.02),
                fill_alter,
                color_text_base.alpha(0.04),
            )
        };

        let bg_for_dark = Some(color_bg_container);
        let primary = ColorRamp::from_steps(generate_palette(seed.color_primary, dark, bg_for_dark));
        let success = ColorRamp::from_steps(generate_palette(seed.color_success, dark, bg_for_dark));
        let warning = ColorRamp::from_steps(generate_palette(seed.color_warning, dark, bg_for_dark));
        let error = ColorRamp::from_steps(generate_palette(seed.color_error, dark, bg_for_dark));
        let info = ColorRamp::from_steps(generate_palette(seed.color_info, dark, bg_for_dark));
        let link_seed = seed.color_link.unwrap_or(seed.color_primary);
        let link = ColorRamp::from_steps(generate_palette(link_seed, dark, bg_for_dark));

        let base_font = if compact { (seed.font_size - 1.0).max(12.0) } else { seed.font_size };
        let font_size = base_font;
        let font_size_sm = (base_font - 2.0).max(10.0);
        let font_size_lg = base_font + 2.0;
        let font_size_xl = base_font + 6.0;

        let line_height_base = (font_size + 8.0).round();
        let line_height_sm = (font_size_sm + 8.0).round();
        let line_height_lg = (font_size_lg + 8.0).round();

        let (border_radius, border_radius_xs, border_radius_sm, border_radius_lg) = if seed.wireframe {
            (0.0, 0.0, 0.0, 0.0)
        } else {
            let r = seed.border_radius.max(0.0);
            let scale = r / 6.0;
            (r, (2.0 * scale).round(), (4.0 * scale).round(), (8.0 * scale).round())
        };

        let (padding_xxs, padding_xs, padding_sm, padding, padding_md, padding_lg, padding_xl) = if compact {
            (2.0, 4.0, 8.0, 12.0, 12.0, 16.0, 24.0)
        } else {
            let u = seed.size_unit;
            (u, u * 2.0, u * 3.0, u * 4.0, u * 4.0, u * 6.0, u * 8.0)
        };

        let base_h = if compact {
            (seed.control_height - 4.0).max(24.0)
        } else {
            seed.control_height
        };
        let control_height = base_h;
        let control_height_sm = (base_h - 8.0).max(20.0);
        let control_height_xs = (base_h - 16.0).max(16.0);
        let control_height_lg = base_h + 8.0;

        let box_shadow_tertiary = vec![
            Shadow { y: 1.0, blur: 2.0, color: rgba(0, 0, 0, if dark { 0.24 } else { 0.05 }), ..Shadow::default() },
            Shadow { y: 1.0, blur: 6.0, spread: -1.0, color: rgba(0, 0, 0, if dark { 0.16 } else { 0.03 }), ..Shadow::default() },
            Shadow { y: 2.0, blur: 4.0, color: rgba(0, 0, 0, if dark { 0.16 } else { 0.03 }), ..Shadow::default() },
        ];
        let box_shadow_secondary = vec![
            Shadow { y: 6.0, blur: 16.0, color: rgba(0, 0, 0, if dark { 0.36 } else { 0.08 }), ..Shadow::default() },
            Shadow { y: 3.0, blur: 6.0, spread: -4.0, color: rgba(0, 0, 0, if dark { 0.48 } else { 0.12 }), ..Shadow::default() },
            Shadow { y: 9.0, blur: 28.0, spread: 8.0, color: rgba(0, 0, 0, if dark { 0.24 } else { 0.05 }), ..Shadow::default() },
        ];
        let box_shadow = box_shadow_secondary.clone();
        let box_shadow_card = vec![
            Shadow { y: 1.0, blur: 2.0, spread: -2.0, color: rgba(0, 0, 0, if dark { 0.36 } else { 0.16 }), ..Shadow::default() },
            Shadow { y: 3.0, blur: 6.0, color: rgba(0, 0, 0, if dark { 0.28 } else { 0.12 }), ..Shadow::default() },
            Shadow { y: 5.0, blur: 12.0, spread: 4.0, color: rgba(0, 0, 0, if dark { 0.22 } else { 0.09 }), ..Shadow::default() },
        ];

        let primary_fg = if relative_luminance(primary.base) > 0.62 {
            hex(0x000000).alpha(0.88)
        } else {
            hex(0xFFFFFF)
        };

        let ov = &cfg.components;
        let components = ResolvedComponentTokens {
            button_primary_color: ov.button_primary_color.unwrap_or(primary_fg),
            button_font_weight: ov.button_font_weight.unwrap_or(400.0),
            input_bg: ov.input_bg.unwrap_or(color_bg_container),
            table_header_bg: ov.table_header_bg.unwrap_or(color_fill_alter),
            table_row_hover_bg: ov.table_row_hover_bg.unwrap_or(color_fill_alter),
            card_padding_lg: ov.card_padding_lg.unwrap_or(padding_lg),
            modal_header_bg: ov.modal_header_bg.unwrap_or(color_bg_elevated),
            menu_dark_bg: ov.menu_dark_bg.unwrap_or_else(|| hex(0x001529)),
            menu_dark_item_bg: hex(0x000C17),
            menu_item_height: ov.menu_item_height.unwrap_or(if compact { 32.0 } else { 40.0 }),
            tabs_ink_bar_color: ov.tabs_ink_bar_color.unwrap_or(primary.base),
            layout_sider_bg: ov.layout_sider_bg.unwrap_or_else(|| hex(0x001529)),
            layout_header_bg: ov.layout_header_bg.unwrap_or(color_bg_container),
            layout_header_height: ov.layout_header_height.unwrap_or(if compact { 52.0 } else { 64.0 }),
        };

        Self {
            dark,
            compact,
            wireframe: seed.wireframe,
            motion: seed.motion,
            component_size: cfg.component_size,
            seed,
            color_bg_base,
            color_bg_layout,
            color_bg_container,
            color_bg_elevated,
            color_bg_spotlight,
            color_bg_mask,
            color_bg_text_hover: color_fill_secondary,
            color_bg_text_active: color_fill,
            color_text_base,
            color_text,
            color_text_secondary,
            color_text_tertiary,
            color_text_quaternary,
            color_text_disabled: color_text_quaternary,
            color_text_placeholder: color_text_quaternary,
            color_text_light_solid: hex(0xFFFFFF),
            color_border,
            color_border_secondary,
            color_split,
            color_fill,
            color_fill_secondary,
            color_fill_tertiary,
            color_fill_quaternary,
            color_fill_alter,
            color_bg_container_disabled,
            primary,
            success,
            warning,
            error,
            info,
            link,
            font_size,
            font_size_sm,
            font_size_lg,
            font_size_xl,
            font_size_heading_1: 38.0,
            font_size_heading_2: 30.0,
            font_size_heading_3: 24.0,
            font_size_heading_4: 20.0,
            font_size_heading_5: 16.0,
            line_height_base,
            line_height_sm,
            line_height_lg,
            font_weight_strong: 600.0,
            border_radius,
            border_radius_xs,
            border_radius_sm,
            border_radius_lg,
            padding_xxs,
            padding_xs,
            padding_sm,
            padding,
            padding_md,
            padding_lg,
            padding_xl,
            margin_xxs: padding_xxs,
            margin_xs: padding_xs,
            margin_sm: padding_sm,
            margin: padding,
            margin_md: padding_md,
            margin_lg: padding_lg,
            margin_xl: padding_xl,
            control_height_xs,
            control_height_sm,
            control_height,
            control_height_lg,
            box_shadow,
            box_shadow_secondary,
            box_shadow_tertiary,
            box_shadow_card,
            components,
            viewport_width: 1280.0,
        }
    }

    /// Attaches live window width (`cx.window_size().0`) for responsive `Grid` and layouts.
    pub fn with_viewport(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 { self.viewport_width = width; }
        self
    }
    pub fn breakpoint(&self) -> crate::layout::Breakpoint { crate::layout::Breakpoint::from_width(self.viewport_width) }
    pub fn screens(&self) -> crate::layout::ScreenMap { crate::layout::ScreenMap::from_width(self.viewport_width) }

    /// Resolves control height for a `ComponentSize`.
    pub fn size_height(&self, size: ComponentSize) -> f32 {
        match size {
            ComponentSize::Small => self.control_height_sm,
            ComponentSize::Middle => self.control_height,
            ComponentSize::Large => self.control_height_lg,
        }
    }

    /// Resolves base typography `TextStyle` for a `ComponentSize`.
    pub fn size_font(&self, size: ComponentSize) -> TextStyle {
        match size {
            ComponentSize::Small => self.font_base(),
            ComponentSize::Middle => self.font_base(),
            ComponentSize::Large => self.font_lg(),
        }
    }

    /// `12px` body-sm text style (`400` weight).
    pub fn font_sm(&self) -> TextStyle {
        TextStyle::new(self.font_size_sm, 400.0).lh(self.line_height_sm)
    }

    /// `14px` body-md text style (`400` weight).
    pub fn font_base(&self) -> TextStyle {
        TextStyle::new(self.font_size, 400.0).lh(self.line_height_base)
    }

    /// `16px` body-lg text style (`400` weight).
    pub fn font_lg(&self) -> TextStyle {
        TextStyle::new(self.font_size_lg, 400.0).lh(self.line_height_lg)
    }

    /// `14px` strong title-md text style (`600` weight).
    pub fn font_strong(&self) -> TextStyle {
        TextStyle::new(self.font_size, self.font_weight_strong).lh(self.line_height_base)
    }

    /// `16px` strong title-lg text style (`600` weight).
    pub fn font_lg_strong(&self) -> TextStyle {
        TextStyle::new(self.font_size_lg, self.font_weight_strong).lh(self.line_height_lg)
    }

    /// Monospace code text style (`13px`).
    pub fn font_code(&self) -> TextStyle {
        TextStyle::new((self.font_size - 1.0).max(11.0), 400.0)
            .lh(self.line_height_sm)
            .family(rune::tok::Family::SystemMono)
    }

    /// Heading typography for levels `1..=5` (`600` weight).
    pub fn heading(&self, level: u8) -> TextStyle {
        let (size, lh) = match level {
            1 => (self.font_size_heading_1, 46.0),
            2 => (self.font_size_heading_2, 38.0),
            3 => (self.font_size_heading_3, 32.0),
            4 => (self.font_size_heading_4, 28.0),
            _ => (self.font_size_heading_5, 24.0),
        };
        TextStyle::new(size, self.font_weight_strong).lh(lh)
    }

    /// Applies an Ant Design shadow list onto an `El`.
    pub fn apply_shadow(&self, mut el: El, shadows: &[Shadow]) -> El {
        for &s in shadows {
            el = el.box_shadow(s);
        }
        el
    }

    /// Ant Design focus ring shadow (`2px` soft halo).
    pub fn focus_ring(&self, color: Color) -> Shadow {
        Shadow {
            spread: 2.0,
            color: color.alpha(0.18),
            ..Shadow::default()
        }
    }

    /// Resolves the 10-step ramp for a `PresetColor` under this theme's appearance.
    pub fn preset(&self, color: PresetColor) -> ColorRamp {
        ColorRamp::from_steps(color.palette(self.dark, Some(self.color_bg_container)))
    }
}

/// Scoped theme builder mimicking React Ant Design's `<ConfigProvider theme={...}>`.
#[derive(Clone, Debug)]
pub struct ConfigProvider {
    config: ThemeConfig,
}

impl Default for ConfigProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl ConfigProvider {
    /// Starts a fresh `ConfigProvider` from default light tokens.
    pub fn new() -> Self {
        Self {
            config: ThemeConfig::default(),
        }
    }

    /// Inherits seed, algorithms, and overrides from an existing `AntTheme`.
    pub fn from_theme(theme: &AntTheme) -> Self {
        let mut algorithms = Vec::new();
        if theme.dark {
            algorithms.push(ThemeAlgorithm::Dark);
        }
        if theme.compact {
            algorithms.push(ThemeAlgorithm::Compact);
        }
        if algorithms.is_empty() {
            algorithms.push(ThemeAlgorithm::Default);
        }
        Self {
            config: ThemeConfig {
                seed: theme.seed.clone(),
                algorithms,
                components: ComponentTokenOverrides::default(),
                component_size: theme.component_size,
            },
        }
    }

    pub fn primary(mut self, color: Color) -> Self { self.config.seed.color_primary = color; self }
    pub fn success(mut self, color: Color) -> Self { self.config.seed.color_success = color; self }
    pub fn warning(mut self, color: Color) -> Self { self.config.seed.color_warning = color; self }
    pub fn error(mut self, color: Color) -> Self { self.config.seed.color_error = color; self }

    pub fn info(mut self, color: Color) -> Self {
        self.config.seed.color_info = color;
        self
    }

    pub fn link(mut self, color: Color) -> Self {
        self.config.seed.color_link = Some(color);
        self
    }

    pub fn bg_base(mut self, color: Color) -> Self {
        self.config.seed.color_bg_base = Some(color);
        self
    }

    pub fn text_base(mut self, color: Color) -> Self {
        self.config.seed.color_text_base = Some(color);
        self
    }

    pub fn motion(mut self, motion: bool) -> Self {
        self.config.seed.motion = motion;
        self
    }

    pub fn dark(mut self, dark: bool) -> Self {
        self.config.algorithms.retain(|&a| a != ThemeAlgorithm::Dark);
        if dark {
            self.config.algorithms.push(ThemeAlgorithm::Dark);
        }
        self
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.config.algorithms.retain(|&a| a != ThemeAlgorithm::Compact);
        if compact {
            self.config.algorithms.push(ThemeAlgorithm::Compact);
        }
        self
    }

    pub fn algorithms(mut self, algorithms: impl Into<Vec<ThemeAlgorithm>>) -> Self {
        self.config.algorithms = algorithms.into();
        self
    }

    pub fn border_radius(mut self, radius: f32) -> Self {
        self.config.seed.border_radius = radius;
        self
    }

    pub fn font_size(mut self, font_size: f32) -> Self {
        self.config.seed.font_size = font_size;
        self
    }

    pub fn control_height(mut self, height: f32) -> Self {
        self.config.seed.control_height = height;
        self
    }

    pub fn wireframe(mut self, wireframe: bool) -> Self {
        self.config.seed.wireframe = wireframe;
        self
    }

    pub fn component_size(mut self, size: ComponentSize) -> Self {
        self.config.component_size = size;
        self
    }

    pub fn components(mut self, f: impl FnOnce(&mut ComponentTokenOverrides)) -> Self {
        f(&mut self.config.components);
        self
    }

    /// Resolves the configured `AntTheme`.
    pub fn resolve(&self) -> AntTheme {
        AntTheme::from_config(&self.config)
    }

    /// Runs `build(&scoped_theme)` with the resolved theme.
    pub fn render<T>(&self, build: impl FnOnce(&AntTheme) -> T) -> T {
        let theme = self.resolve();
        build(&theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::to_hex;

    #[test]
    fn default_light_and_dark_tokens_match_antd_v6() {
        let light = AntTheme::light();
        assert_eq!(to_hex(light.color_bg_base), "#FFFFFF");
        assert_eq!(to_hex(light.color_bg_container), "#FFFFFF");
        assert_eq!(to_hex(light.color_bg_elevated), "#FFFFFF");
        assert_eq!(to_hex(light.color_bg_layout), "#F5F5F5");
        assert_eq!(light.color_bg_spotlight, rgba(0, 0, 0, 0.85));
        assert_eq!(light.color_bg_mask, rgba(0, 0, 0, 0.45));
        assert_eq!(to_hex(light.color_border), "#D9D9D9");
        assert_eq!(to_hex(light.color_border_secondary), "#F0F0F0");
        assert_eq!(light.color_split, rgba(5, 5, 5, 0.06));
        assert_eq!(light.color_fill, rgba(0, 0, 0, 0.15));
        assert_eq!(light.color_fill_secondary, rgba(0, 0, 0, 0.06));
        assert_eq!(light.color_fill_tertiary, rgba(0, 0, 0, 0.04));
        assert_eq!(light.color_fill_quaternary, rgba(0, 0, 0, 0.02));
        assert_eq!(to_hex(light.color_fill_alter), "#FAFAFA");
        assert_eq!(light.color_text, rgba(0, 0, 0, 0.88));
        assert_eq!(light.color_text_secondary, rgba(0, 0, 0, 0.65));
        assert_eq!(light.color_text_tertiary, rgba(0, 0, 0, 0.45));
        assert_eq!(light.color_text_quaternary, rgba(0, 0, 0, 0.25));
        assert_eq!(to_hex(light.primary.base), "#1677FF");
        assert_eq!(light.control_height, 32.0);
        assert_eq!(
            (light.border_radius_xs, light.border_radius_sm, light.border_radius, light.border_radius_lg),
            (2.0, 4.0, 6.0, 8.0)
        );
        assert_eq!((light.font_size_sm, light.line_height_sm), (12.0, 20.0));
        assert_eq!((light.font_size, light.line_height_base), (14.0, 22.0));
        assert_eq!((light.font_size_lg, light.line_height_lg), (16.0, 24.0));
        assert_eq!(
            (
                light.font_size_heading_1,
                light.font_size_heading_2,
                light.font_size_heading_3,
                light.font_size_heading_4,
                light.font_size_heading_5,
                light.font_weight_strong,
            ),
            (38.0, 30.0, 24.0, 20.0, 16.0, 600.0)
        );
        assert_eq!(light.box_shadow_tertiary.len(), 3);
        assert_eq!(light.box_shadow_secondary.len(), 3);
        assert_eq!(light.box_shadow.len(), 3);
        assert_eq!(light.box_shadow_card.len(), 3);

        let dark = AntTheme::dark();
        assert!(dark.dark);
        assert_eq!(to_hex(dark.color_bg_base), "#000000");
        assert_eq!(to_hex(dark.color_bg_layout), "#000000");
        assert_eq!(to_hex(dark.color_bg_container), "#141414");
        assert_eq!(to_hex(dark.color_bg_elevated), "#1F1F1F");
        assert_eq!(to_hex(dark.color_bg_spotlight), "#424242");
        assert_eq!(to_hex(dark.color_border), "#424242");
        assert_eq!(to_hex(dark.color_border_secondary), "#303030");
        assert_eq!(dark.color_split, rgba(253, 253, 253, 0.12));
        assert_eq!(dark.color_fill, rgba(255, 255, 255, 0.18));
        assert_eq!(dark.color_fill_secondary, rgba(255, 255, 255, 0.12));
        assert_eq!(dark.color_fill_tertiary, rgba(255, 255, 255, 0.08));
        assert_eq!(dark.color_fill_quaternary, rgba(255, 255, 255, 0.04));
        assert_eq!(to_hex(dark.color_fill_alter), "#1D1D1D");
        assert_eq!(dark.color_text, rgba(255, 255, 255, 0.85));
        assert_eq!(dark.color_text_secondary, rgba(255, 255, 255, 0.65));
        assert_eq!(dark.color_text_tertiary, rgba(255, 255, 255, 0.45));
        assert_eq!(dark.color_text_quaternary, rgba(255, 255, 255, 0.25));

        let compact = AntTheme::compact();
        assert!(compact.compact);
        assert_eq!(compact.control_height, 28.0);
        assert_eq!(compact.font_size, 13.0);
    }

    #[test]
    fn config_provider_derives_custom_seed_and_component_tokens() {
        let theme = ConfigProvider::new()
            .primary(hex(0x722ED1))
            .dark(true)
            .compact(true)
            .border_radius(8.0)
            .components(|c| {
                c.table_header_bg = Some(hex(0x262626));
            })
            .resolve();
        assert!(theme.dark && theme.compact);
        assert_eq!(theme.border_radius, 8.0);
        assert_eq!(to_hex(theme.components.table_header_bg), "#262626");
    }
}
