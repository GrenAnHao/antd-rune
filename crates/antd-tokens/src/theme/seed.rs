//! Ant Design v5/v6 SeedToken and component-level token overrides.

use rune::Color;

use crate::types::{ComponentSize, hex};

/// Top-level design seeds matching Ant Design v5/v6 `SeedToken`.
#[derive(Clone, Debug, PartialEq)]
pub struct SeedToken {
    pub color_primary: Color,
    pub color_success: Color,
    pub color_warning: Color,
    pub color_error: Color,
    pub color_info: Color,
    pub color_link: Option<Color>,
    pub color_text_base: Option<Color>,
    pub color_bg_base: Option<Color>,
    pub font_size: f32,
    pub border_radius: f32,
    pub size_unit: f32,
    pub size_step: f32,
    pub control_height: f32,
    pub wireframe: bool,
    pub motion: bool,
}

impl Default for SeedToken {
    fn default() -> Self {
        Self {
            color_primary: hex(0x1677FF),
            color_success: hex(0x52C41A),
            color_warning: hex(0xFAAD14),
            color_error: hex(0xFF4D4F),
            color_info: hex(0x1677FF),
            color_link: None,
            color_text_base: None,
            color_bg_base: None,
            font_size: 14.0,
            border_radius: 6.0,
            size_unit: 4.0,
            size_step: 4.0,
            control_height: 32.0,
            wireframe: false,
            motion: true,
        }
    }
}

/// Optional per-component token overrides (`theme.components.*`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComponentTokenOverrides {
    pub button_primary_color: Option<Color>,
    pub button_font_weight: Option<f32>,
    pub input_bg: Option<Color>,
    pub table_header_bg: Option<Color>,
    pub table_row_hover_bg: Option<Color>,
    pub card_padding_lg: Option<f32>,
    pub modal_header_bg: Option<Color>,
    pub menu_dark_bg: Option<Color>,
    pub menu_item_height: Option<f32>,
    pub tabs_ink_bar_color: Option<Color>,
    pub layout_sider_bg: Option<Color>,
    pub layout_header_bg: Option<Color>,
    pub layout_header_height: Option<f32>,
}

/// Full theme configuration input consumed by `ConfigProvider` or `AntTheme::from_config`.
#[derive(Clone, Debug, PartialEq)]
pub struct ThemeConfig {
    pub seed: SeedToken,
    pub algorithms: Vec<super::ThemeAlgorithm>,
    pub components: ComponentTokenOverrides,
    pub component_size: ComponentSize,
    pub density: Option<super::DensityProfile>,
    pub extensions: super::ThemeExtensionRegistry,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            seed: SeedToken::default(),
            algorithms: vec![super::ThemeAlgorithm::Default],
            components: ComponentTokenOverrides::default(),
            component_size: ComponentSize::Middle,
            density: None,
            extensions: super::ThemeExtensionRegistry::default(),
        }
    }
}

impl ThemeConfig {
    /// Registers a [`CustomToken`](super::CustomToken) deriver on this theme configuration.
    pub fn register_token<T: super::CustomToken + 'static>(mut self) -> Self {
        self.extensions.register::<T>();
        self
    }

    /// Mutable variant of [`ThemeConfig::register_token`].
    pub fn register_token_mut<T: super::CustomToken + 'static>(&mut self) -> &mut Self {
        self.extensions.register::<T>();
        self
    }

    /// Sets an explicit [`DensityProfile`](super::DensityProfile) on this theme configuration.
    pub fn with_density(mut self, density: super::DensityProfile) -> Self {
        self.density = Some(density);
        self
    }
}
