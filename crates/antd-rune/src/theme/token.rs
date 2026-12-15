//! Resolved `AntTheme` (MapToken + AliasToken + ComponentTokens) and `ConfigProvider`.

use std::rc::Rc;

use rune::{Color, El, Shadow, TextStyle};

#[derive(Clone)]
pub struct RenderEmptyHook(Rc<dyn Fn(&str, &UiCtx) -> El>);

impl std::fmt::Debug for RenderEmptyHook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RenderEmptyHook(..)")
    }
}

use super::algorithm::{AlgorithmFlags, SurfaceTokens, ThemeAlgorithm, derive_shadows};
use super::density::DensityProfile;
use super::ext::{CustomToken, ThemeExtensions};
use super::palette::{ColorRamp, generate_palette};
use super::seed::{ComponentTokenOverrides, SeedToken, ThemeConfig};
use crate::context::UiCtx;
use crate::host::DesktopHost;
use crate::locale::AntLocale;
use crate::store::WidgetStore;
use crate::types::{ComponentSize, PresetColor, hex, relative_luminance};

/// Resolved Ant Design design tokens ready for every component `.build(&theme)`.
#[derive(Clone, Debug)]
pub struct AntTheme {
    pub dark: bool,
    pub compact: bool,
    pub density: DensityProfile,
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

    // Open custom extension tokens
    pub extensions: ThemeExtensions,

    // Wave behavior & ConfigProvider renderEmpty hook
    pub wave_disabled: bool,
    pub wave_inset: bool,
    pub render_empty: Option<RenderEmptyHook>,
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
    pub button_default_bg_disabled: Option<Color>,
    pub button_dashed_bg_disabled: Option<Color>,
    pub button_default_border_disabled: Option<Color>,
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

    /// Desktop-first compact light theme (`controlHeight: 26`, `fontSize: 13`).
    pub fn desktop_compact() -> Self {
        Self::from_config(&ThemeConfig {
            density: Some(DensityProfile::DesktopCompact),
            ..ThemeConfig::default()
        })
    }

    /// High-density IDE/workbench light theme (`controlHeight: 24`, `fontSize: 12`).
    pub fn ide_dense() -> Self {
        Self::from_config(&ThemeConfig {
            density: Some(DensityProfile::IdeDense),
            ..ThemeConfig::default()
        })
    }

    /// Resolves a full `AntTheme` from a `ThemeConfig` (`seed` + `algorithms` + `density` + `components`).
    pub fn from_config(cfg: &ThemeConfig) -> Self {
        let flags = AlgorithmFlags::from_slice(&cfg.algorithms);
        let dark = flags.dark;
        let density = DensityProfile::resolve(cfg.density, flags.compact);
        let compact = density.is_compact();
        let seed = cfg.seed.clone();
        let surf = SurfaceTokens::derive(dark, &seed);

        let bg_for_dark = Some(surf.color_bg_container);
        let primary = ColorRamp::from_steps(generate_palette(seed.color_primary, dark, bg_for_dark));
        let success = ColorRamp::from_steps(generate_palette(seed.color_success, dark, bg_for_dark));
        let warning = ColorRamp::from_steps(generate_palette(seed.color_warning, dark, bg_for_dark));
        let error = ColorRamp::from_steps(generate_palette(seed.color_error, dark, bg_for_dark));
        let info = ColorRamp::from_steps(generate_palette(seed.color_info, dark, bg_for_dark));
        let link_seed = seed.color_link.unwrap_or(seed.color_primary);
        let link = ColorRamp::from_steps(generate_palette(link_seed, dark, bg_for_dark));

        let m = density.resolve_metrics(&seed);
        let (box_shadow, box_shadow_secondary, box_shadow_tertiary, box_shadow_card) =
            derive_shadows(dark);

        let primary_fg = if relative_luminance(primary.base) > 0.62 {
            hex(0x000000).alpha(0.88)
        } else {
            hex(0xFFFFFF)
        };

        let ov = &cfg.components;
        let components = ResolvedComponentTokens {
            button_primary_color: ov.button_primary_color.unwrap_or(primary_fg),
            button_font_weight: ov.button_font_weight.unwrap_or(400.0),
            input_bg: ov.input_bg.unwrap_or(surf.color_bg_container),
            table_header_bg: ov.table_header_bg.unwrap_or(surf.color_fill_alter),
            table_row_hover_bg: ov.table_row_hover_bg.unwrap_or(surf.color_fill_alter),
            card_padding_lg: ov.card_padding_lg.unwrap_or(m.padding_lg),
            modal_header_bg: ov.modal_header_bg.unwrap_or(surf.color_bg_elevated),
            menu_dark_bg: ov.menu_dark_bg.unwrap_or_else(|| hex(0x001529)),
            menu_dark_item_bg: hex(0x000C17),
            menu_item_height: ov.menu_item_height.unwrap_or(m.menu_item_height),
            tabs_ink_bar_color: ov.tabs_ink_bar_color.unwrap_or(primary.base),
            layout_sider_bg: ov.layout_sider_bg.unwrap_or_else(|| hex(0x001529)),
            layout_header_bg: ov.layout_header_bg.unwrap_or(surf.color_bg_container),
            layout_header_height: ov.layout_header_height.unwrap_or(m.layout_header_height),
            button_default_bg_disabled: None,
            button_dashed_bg_disabled: None,
            button_default_border_disabled: None,
        };

        let mut theme = Self {
            dark,
            compact,
            density,
            wireframe: seed.wireframe,
            motion: seed.motion,
            component_size: cfg.component_size,
            seed,
            color_bg_base: surf.color_bg_base,
            color_bg_layout: surf.color_bg_layout,
            color_bg_container: surf.color_bg_container,
            color_bg_elevated: surf.color_bg_elevated,
            color_bg_spotlight: surf.color_bg_spotlight,
            color_bg_mask: surf.color_bg_mask,
            color_bg_text_hover: surf.color_fill_secondary,
            color_bg_text_active: surf.color_fill,
            color_text_base: surf.color_text_base,
            color_text: surf.color_text,
            color_text_secondary: surf.color_text_secondary,
            color_text_tertiary: surf.color_text_tertiary,
            color_text_quaternary: surf.color_text_quaternary,
            color_text_disabled: surf.color_text_quaternary,
            color_text_placeholder: surf.color_text_quaternary,
            color_text_light_solid: hex(0xFFFFFF),
            color_border: surf.color_border,
            color_border_secondary: surf.color_border_secondary,
            color_split: surf.color_split,
            color_fill: surf.color_fill,
            color_fill_secondary: surf.color_fill_secondary,
            color_fill_tertiary: surf.color_fill_tertiary,
            color_fill_quaternary: surf.color_fill_quaternary,
            color_fill_alter: surf.color_fill_alter,
            color_bg_container_disabled: surf.color_bg_container_disabled,
            primary,
            success,
            warning,
            error,
            info,
            link,
            font_size: m.font_size,
            font_size_sm: m.font_size_sm,
            font_size_lg: m.font_size_lg,
            font_size_xl: m.font_size_xl,
            font_size_heading_1: 38.0,
            font_size_heading_2: 30.0,
            font_size_heading_3: 24.0,
            font_size_heading_4: 20.0,
            font_size_heading_5: 16.0,
            line_height_base: m.line_height_base,
            line_height_sm: m.line_height_sm,
            line_height_lg: m.line_height_lg,
            font_weight_strong: 600.0,
            border_radius: m.border_radius,
            border_radius_xs: m.border_radius_xs,
            border_radius_sm: m.border_radius_sm,
            border_radius_lg: m.border_radius_lg,
            padding_xxs: m.padding_xxs,
            padding_xs: m.padding_xs,
            padding_sm: m.padding_sm,
            padding: m.padding,
            padding_md: m.padding_md,
            padding_lg: m.padding_lg,
            padding_xl: m.padding_xl,
            margin_xxs: m.padding_xxs,
            margin_xs: m.padding_xs,
            margin_sm: m.padding_sm,
            margin: m.padding,
            margin_md: m.padding_md,
            margin_lg: m.padding_lg,
            margin_xl: m.padding_xl,
            control_height_xs: m.control_height_xs,
            control_height_sm: m.control_height_sm,
            control_height: m.control_height,
            control_height_lg: m.control_height_lg,
            box_shadow,
            box_shadow_secondary,
            box_shadow_tertiary,
            box_shadow_card,
            components,
            extensions: ThemeExtensions::from_registry(&cfg.extensions),
            viewport_width: 1280.0,
            wave_disabled: false,
            wave_inset: false,
            render_empty: None,
        };
        cfg.extensions.derive_into(&mut theme);
        theme
    }

    /// Invokes a custom `ConfigProvider::render_empty` hook if registered on this theme.
    pub fn try_render_empty(&self, component_name: &str, cx: &UiCtx) -> Option<El> {
        self.render_empty.as_ref().map(|hook| (hook.0)(component_name, cx))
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

    /// Tabular-numeral (`'tnum' 1`) text style at `size` px (`400` weight) for jitter-free
    /// telemetry counters, table cells, slider readouts, and status bars.
    pub fn font_tabular(&self, size: f32) -> TextStyle {
        let sz = if size.is_finite() && size > 0.0 { size } else { self.font_size };
        let lh_pad = (self.line_height_base - self.font_size).max(4.0);
        TextStyle::new(sz, 400.0)
            .lh((sz + lh_pad).round())
            .features("'tnum' 1")
    }

    /// Returns the pre-derived `Rc<T>` from [`ThemeExtensions`] if registered, or deterministically
    /// derives `T::derive(self)` on demand without panicking.
    pub fn ext<T: CustomToken + 'static>(&self) -> Rc<T> {
        self.extensions
            .get::<T>()
            .unwrap_or_else(|| Rc::new(T::derive(self)))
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

/// Scoped theme and locale builder mimicking React Ant Design's `<ConfigProvider theme={...} locale={...}>`.
#[derive(Clone, Debug)]
pub struct ConfigProvider {
    config: ThemeConfig,
    locale: Option<AntLocale>,
    theme_overridden: bool,
    wave_disabled: Option<bool>,
    wave_inset: Option<bool>,
    render_empty: Option<Option<RenderEmptyHook>>,
    button_default_bg_disabled: Option<Color>,
    button_dashed_bg_disabled: Option<Color>,
    button_default_border_disabled: Option<Color>,
}

impl Default for ConfigProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl ConfigProvider {
    /// Starts a fresh `ConfigProvider` from default light tokens and no locale override.
    pub fn new() -> Self {
        Self {
            config: ThemeConfig::default(),
            locale: None,
            theme_overridden: false,
            wave_disabled: None,
            wave_inset: None,
            render_empty: None,
            button_default_bg_disabled: None,
            button_dashed_bg_disabled: None,
            button_default_border_disabled: None,
        }
    }

    /// Inherits seed, algorithms, density, wave/empty hooks, and registered extension derivers from `theme`.
    pub fn from_theme(theme: &AntTheme) -> Self {
        let mut algorithms = Vec::new();
        if theme.dark {
            algorithms.push(ThemeAlgorithm::Dark);
        }
        if theme.density == DensityProfile::Compact {
            algorithms.push(ThemeAlgorithm::Compact);
        }
        if algorithms.is_empty() {
            algorithms.push(ThemeAlgorithm::Default);
        }
        let density = match theme.density {
            DensityProfile::Standard | DensityProfile::Compact => None,
            other => Some(other),
        };
        Self {
            config: ThemeConfig {
                seed: theme.seed.clone(),
                algorithms,
                components: ComponentTokenOverrides::default(),
                component_size: theme.component_size,
                density,
                extensions: theme.extensions.registry().clone(),
            },
            locale: None,
            theme_overridden: true,
            wave_disabled: Some(theme.wave_disabled),
            wave_inset: Some(theme.wave_inset),
            render_empty: theme.render_empty.as_ref().map(|h| Some(h.clone())),
            button_default_bg_disabled: theme.components.button_default_bg_disabled,
            button_dashed_bg_disabled: theme.components.button_dashed_bg_disabled,
            button_default_border_disabled: theme.components.button_default_border_disabled,
        }
    }

    /// Inherits theme configuration and locale from an existing [`UiCtx`].
    pub fn from_ctx(cx: &UiCtx) -> Self {
        let mut out = Self::from_theme(cx.theme());
        out.locale = Some(cx.locale().clone());
        out.theme_overridden = false;
        out
    }

    pub fn primary(mut self, color: Color) -> Self { self.config.seed.color_primary = color; self.theme_overridden = true; self }
    pub fn success(mut self, color: Color) -> Self { self.config.seed.color_success = color; self.theme_overridden = true; self }
    pub fn warning(mut self, color: Color) -> Self { self.config.seed.color_warning = color; self.theme_overridden = true; self }
    pub fn error(mut self, color: Color) -> Self { self.config.seed.color_error = color; self.theme_overridden = true; self }

    pub fn info(mut self, color: Color) -> Self { self.config.seed.color_info = color; self.theme_overridden = true; self }
    pub fn link(mut self, color: Color) -> Self { self.config.seed.color_link = Some(color); self.theme_overridden = true; self }
    pub fn bg_base(mut self, color: Color) -> Self { self.config.seed.color_bg_base = Some(color); self.theme_overridden = true; self }
    pub fn text_base(mut self, color: Color) -> Self { self.config.seed.color_text_base = Some(color); self.theme_overridden = true; self }
    pub fn motion(mut self, motion: bool) -> Self { self.config.seed.motion = motion; self.theme_overridden = true; self }

    pub fn dark(mut self, dark: bool) -> Self {
        self.config.algorithms.retain(|&a| a != ThemeAlgorithm::Dark);
        if dark { self.config.algorithms.push(ThemeAlgorithm::Dark); }
        self.theme_overridden = true;
        self
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.config.algorithms.retain(|&a| a != ThemeAlgorithm::Compact);
        if compact {
            self.config.algorithms.push(ThemeAlgorithm::Compact);
        } else if self.config.density == Some(DensityProfile::Compact) {
            self.config.density = None;
        }
        self.theme_overridden = true;
        self
    }

    /// Selects a multi-tier [`DensityProfile`] (takes precedence over `ThemeAlgorithm::Compact`).
    pub fn density(mut self, density: DensityProfile) -> Self { self.config.density = Some(density); self.theme_overridden = true; self }

    /// Sets the locale pack (`AntLocale::en_us()`, `AntLocale::zh_cn()`, or custom pack).
    pub fn locale(mut self, locale: AntLocale) -> Self { self.locale = Some(locale); self }

    /// Registers a [`CustomToken`] deriver to be pre-computed when resolving the theme.
    pub fn register_token<T: CustomToken + 'static>(mut self) -> Self { self.config.extensions.register::<T>(); self.theme_overridden = true; self }

    /// Mutable variant of [`ConfigProvider::register_token`].
    pub fn register_token_mut<T: CustomToken + 'static>(&mut self) -> &mut Self { self.config.extensions.register::<T>(); self.theme_overridden = true; self }

    pub fn algorithms(mut self, algorithms: impl Into<Vec<ThemeAlgorithm>>) -> Self { self.config.algorithms = algorithms.into(); self.theme_overridden = true; self }
    pub fn border_radius(mut self, radius: f32) -> Self { self.config.seed.border_radius = radius; self.theme_overridden = true; self }
    pub fn font_size(mut self, font_size: f32) -> Self { self.config.seed.font_size = font_size; self.theme_overridden = true; self }
    pub fn control_height(mut self, height: f32) -> Self { self.config.seed.control_height = height; self.theme_overridden = true; self }
    pub fn wireframe(mut self, wireframe: bool) -> Self { self.config.seed.wireframe = wireframe; self.theme_overridden = true; self }
    pub fn component_size(mut self, size: ComponentSize) -> Self { self.config.component_size = size; self.theme_overridden = true; self }
    pub fn components(mut self, f: impl FnOnce(&mut ComponentTokenOverrides)) -> Self { f(&mut self.config.components); self.theme_overridden = true; self }

    /// Configures `<ConfigProvider wave={{ disabled }}>` (`config-provider/demo/wave.tsx`).
    pub fn wave_disabled(mut self, disabled: bool) -> Self {
        self.wave_disabled = Some(disabled);
        self.theme_overridden = true;
        self
    }

    /// Configures inset wave emphasis (`config-provider/demo/wave.tsx`).
    pub fn wave_inset(mut self, inset: bool) -> Self {
        self.wave_inset = Some(inset);
        self.theme_overridden = true;
        self
    }

    /// Configures `<ConfigProvider renderEmpty={...}>` (`empty/demo/config-provider.tsx`).
    pub fn render_empty(mut self, f: impl Fn(&str, &UiCtx) -> El + 'static) -> Self {
        self.render_empty = Some(Some(RenderEmptyHook(Rc::new(f))));
        self.theme_overridden = true;
        self
    }

    /// Resets any inherited `render_empty` override back to built-in `Empty`.
    pub fn clear_render_empty(mut self) -> Self {
        self.render_empty = Some(None);
        self.theme_overridden = true;
        self
    }

    /// Overrides disabled `Default` button background (`button/demo/custom-disabled-bg.tsx`).
    pub fn button_default_bg_disabled(mut self, bg: Color) -> Self {
        self.button_default_bg_disabled = Some(bg);
        self.theme_overridden = true;
        self
    }

    /// Overrides disabled `Dashed` button background (`button/demo/custom-disabled-bg.tsx`).
    pub fn button_dashed_bg_disabled(mut self, bg: Color) -> Self {
        self.button_dashed_bg_disabled = Some(bg);
        self.theme_overridden = true;
        self
    }

    /// Overrides disabled `Default`/`Dashed` button border color.
    pub fn button_default_border_disabled(mut self, border: Color) -> Self {
        self.button_default_border_disabled = Some(border);
        self.theme_overridden = true;
        self
    }

    /// Resolves the configured `AntTheme`.
    pub fn resolve(&self) -> AntTheme {
        let mut theme = AntTheme::from_config(&self.config);
        if let Some(d) = self.wave_disabled {
            theme.wave_disabled = d;
        }
        if let Some(ins) = self.wave_inset {
            theme.wave_inset = ins;
        }
        if let Some(ref hook_opt) = self.render_empty {
            theme.render_empty = hook_opt.clone();
        }
        if let Some(c) = self.button_default_bg_disabled {
            theme.components.button_default_bg_disabled = Some(c);
        }
        if let Some(c) = self.button_dashed_bg_disabled {
            theme.components.button_dashed_bg_disabled = Some(c);
        }
        if let Some(c) = self.button_default_border_disabled {
            theme.components.button_default_border_disabled = Some(c);
        }
        theme
    }

    /// Returns the configured locale override if one was set on this provider.
    pub fn configured_locale(&self) -> Option<&AntLocale> {
        self.locale.as_ref()
    }

    /// Resolves the configured [`AntLocale`], defaulting to [`AntLocale::en_us`].
    pub fn resolve_locale(&self) -> AntLocale {
        self.locale.clone().unwrap_or_default()
    }

    /// Resolves both theme tokens and locale pack as owned parts.
    pub fn into_ctx_parts(&self) -> (AntTheme, AntLocale) {
        (self.resolve(), self.resolve_locale())
    }

    /// Builds a root [`UiCtx`] from this provider, `store`, and `host`.
    pub fn resolve_ctx(&self, store: WidgetStore, host: Rc<dyn DesktopHost>) -> UiCtx {
        UiCtx::new(self.resolve(), self.resolve_locale(), store, host)
    }

    /// Derives a scoped [`UiCtx`] from `cx`, applying only the theme/locale overrides set here.
    pub fn apply_to_ctx(&self, cx: &UiCtx) -> UiCtx {
        let mut out = if self.theme_overridden {
            cx.with_theme(self.resolve().with_viewport(cx.theme().viewport_width))
        } else {
            cx.clone()
        };
        if let Some(locale) = &self.locale {
            out = out.with_locale(locale.clone());
        }
        out
    }

    /// Runs `build(&scoped_theme)` with the resolved theme.
    pub fn render<T>(&self, build: impl FnOnce(&AntTheme) -> T) -> T {
        let theme = self.resolve();
        build(&theme)
    }

    /// Runs `build(&scoped_cx)` with a derived [`UiCtx`] combining this provider and `cx`.
    pub fn render_ctx<T>(&self, cx: &UiCtx, build: impl FnOnce(&UiCtx) -> T) -> T {
        let scoped = self.apply_to_ctx(cx);
        build(&scoped)
    }
}

#[cfg(test)]
#[path = "token_tests.rs"]
mod tests;
