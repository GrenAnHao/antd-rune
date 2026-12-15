//! Desktop-first multi-tier density profiles (`Standard`, `Compact`, `DesktopCompact`, `IdeDense`)
//! and proportional metric scaling for `AntTheme`.

use super::seed::SeedToken;

/// Multi-tier layout density profiles ranging from web standard (`32px`) to high-density
/// desktop/IDE layouts (`24px`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DensityProfile {
    /// Default Ant Design Web spacing (`controlHeight: 32px`, `fontSize: 14px`).
    #[default]
    Standard,
    /// Ant Design `compactAlgorithm` spacing (`controlHeight: 28px`, `fontSize: 13px`).
    Compact,
    /// Desktop-first compact spacing (`controlHeight: 26px`, `fontSize: 13px`).
    DesktopCompact,
    /// High-density IDE/workbench spacing (`controlHeight: 24px`, `fontSize: 12px`).
    IdeDense,
}

/// Resolved typography, radius, spacing, and control-height metrics derived from a
/// [`DensityProfile`] and [`SeedToken`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DensityMetrics {
    pub font_size: f32,
    pub font_size_sm: f32,
    pub font_size_lg: f32,
    pub font_size_xl: f32,
    pub line_height_base: f32,
    pub line_height_sm: f32,
    pub line_height_lg: f32,
    pub border_radius: f32,
    pub border_radius_xs: f32,
    pub border_radius_sm: f32,
    pub border_radius_lg: f32,
    pub padding_xxs: f32,
    pub padding_xs: f32,
    pub padding_sm: f32,
    pub padding: f32,
    pub padding_md: f32,
    pub padding_lg: f32,
    pub padding_xl: f32,
    pub control_height_xs: f32,
    pub control_height_sm: f32,
    pub control_height: f32,
    pub control_height_lg: f32,
    pub menu_item_height: f32,
    pub layout_header_height: f32,
}

impl DensityProfile {
    /// Canonical base `controlHeight` in pixels for this density tier (`32 / 28 / 26 / 24`).
    pub const fn base_control_height(self) -> f32 {
        match self {
            Self::Standard => 32.0,
            Self::Compact => 28.0,
            Self::DesktopCompact => 26.0,
            Self::IdeDense => 24.0,
        }
    }

    /// Returns `true` for any density tighter than [`DensityProfile::Standard`].
    pub const fn is_compact(self) -> bool {
        !matches!(self, Self::Standard)
    }

    /// Resolves the active density profile from an optional explicit profile and the legacy
    /// `ThemeAlgorithm::Compact` flag.
    ///
    /// An explicit `Some(profile)` always takes precedence; otherwise `compact_algorithm == true`
    /// maps to [`DensityProfile::Compact`] for full backwards compatibility.
    pub const fn resolve(explicit: Option<Self>, compact_algorithm: bool) -> Self {
        match explicit {
            Some(profile) => profile,
            None if compact_algorithm => Self::Compact,
            None => Self::Standard,
        }
    }

    /// Derives proportionally scaled metrics for this density tier from `seed`.
    pub fn resolve_metrics(self, seed: &SeedToken) -> DensityMetrics {
        let (font_delta, lh_pad, min_font) = match self {
            Self::Standard => (0.0, 8.0, 10.0),
            Self::Compact => (-1.0, 8.0, 12.0),
            Self::DesktopCompact => (-1.0, 7.0, 12.0),
            Self::IdeDense => (-2.0, 6.0, 11.0),
        };
        let font_size = if matches!(self, Self::Standard) {
            seed.font_size
        } else {
            (seed.font_size + font_delta).max(min_font)
        };
        let font_size_sm = (font_size - 2.0).max(10.0);
        let font_size_lg = font_size + 2.0;
        let font_size_xl = font_size + 6.0;

        let line_height_base = (font_size + lh_pad).round();
        let line_height_sm = (font_size_sm + lh_pad).round();
        let line_height_lg = (font_size_lg + lh_pad).round();

        let (border_radius, border_radius_xs, border_radius_sm, border_radius_lg) =
            resolve_radii(self, seed);

        let (padding_xxs, padding_xs, padding_sm, padding, padding_md, padding_lg, padding_xl) =
            resolve_spacings(self, seed.size_unit);

        let (control_height, min_ctrl) = match self {
            Self::Standard => (seed.control_height, 16.0),
            Self::Compact => ((seed.control_height * (28.0 / 32.0)).round(), 24.0),
            Self::DesktopCompact => ((seed.control_height * (26.0 / 32.0)).round(), 22.0),
            Self::IdeDense => ((seed.control_height * (24.0 / 32.0)).round(), 20.0),
        };
        let control_height = if matches!(self, Self::Standard) {
            control_height
        } else {
            control_height.max(min_ctrl)
        };
        let control_height_sm = (control_height * 0.75).round().max(16.0);
        let control_height_xs = (control_height * 0.5).round().max(12.0);
        let control_height_lg = (control_height * 1.25).round();

        let height_scale = (control_height / self.base_control_height()).max(0.5);
        let (base_menu_h, base_header_h) = match self {
            Self::Standard => (40.0, 64.0),
            Self::Compact => (32.0, 52.0),
            Self::DesktopCompact => (28.0, 44.0),
            Self::IdeDense => (24.0, 36.0),
        };
        let menu_item_height = (base_menu_h * height_scale).round().max(20.0);
        let layout_header_height = (base_header_h * height_scale).round().max(28.0);

        DensityMetrics {
            font_size,
            font_size_sm,
            font_size_lg,
            font_size_xl,
            line_height_base,
            line_height_sm,
            line_height_lg,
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
            control_height_xs,
            control_height_sm,
            control_height,
            control_height_lg,
            menu_item_height,
            layout_header_height,
        }
    }
}

fn resolve_radii(profile: DensityProfile, seed: &SeedToken) -> (f32, f32, f32, f32) {
    if seed.wireframe {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let r = seed.border_radius.max(0.0);
    if r <= 0.0 {
        return (0.0, 0.0, 0.0, 0.0);
    }
    match profile {
        DensityProfile::Standard | DensityProfile::Compact => {
            let scale = r / 6.0;
            (r, (2.0 * scale).round(), (4.0 * scale).round(), (8.0 * scale).round())
        }
        DensityProfile::DesktopCompact => {
            let base = (r * (5.0 / 6.0)).round().max(2.0_f32.min(r));
            let xs = (base * 0.4).round().max(1.0);
            let sm = (base * 0.6).round().max(1.0);
            let lg = (base * 1.2).round();
            (base, xs, sm, lg)
        }
        DensityProfile::IdeDense => {
            let base = (r * (4.0 / 6.0)).round().max(2.0_f32.min(r));
            let xs = (base * 0.5).round().max(1.0);
            let sm = (base * 0.75).round().max(1.0);
            let lg = (base * 1.5).round();
            (base, xs, sm, lg)
        }
    }
}

fn resolve_spacings(
    profile: DensityProfile,
    size_unit: f32,
) -> (f32, f32, f32, f32, f32, f32, f32) {
    let u = size_unit.max(1.0);
    if matches!(profile, DensityProfile::Standard) {
        return (u, u * 2.0, u * 3.0, u * 4.0, u * 4.0, u * 6.0, u * 8.0);
    }
    let scale = u / 4.0;
    let steps = match profile {
        DensityProfile::Standard => unreachable!(),
        DensityProfile::Compact => (2.0, 4.0, 8.0, 12.0, 12.0, 16.0, 24.0),
        DensityProfile::DesktopCompact => (2.0, 4.0, 6.0, 10.0, 10.0, 14.0, 20.0),
        DensityProfile::IdeDense => (2.0, 3.0, 4.0, 8.0, 8.0, 12.0, 16.0),
    };
    (
        (steps.0 * scale).round().max(1.0),
        (steps.1 * scale).round().max(2.0),
        (steps.2 * scale).round().max(2.0),
        (steps.3 * scale).round().max(4.0),
        (steps.4 * scale).round().max(4.0),
        (steps.5 * scale).round().max(6.0),
        (steps.6 * scale).round().max(8.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_root::configure_cx;
    use crate::theme::{AntTheme, ConfigProvider, SeedToken, ThemeAlgorithm, ThemeConfig};
    use crate::types::{hex, to_hex};
    use rune::{App, AppSpec, Cx, El, Env, row, text};

    #[test]
    fn all_four_density_profiles_scale_heights_spacings_typography_and_radii() {
        let standard = ConfigProvider::new().density(DensityProfile::Standard).resolve();
        let compact = ConfigProvider::new().density(DensityProfile::Compact).resolve();
        let desktop = ConfigProvider::new().density(DensityProfile::DesktopCompact).resolve();
        let ide = ConfigProvider::new().density(DensityProfile::IdeDense).resolve();

        assert_eq!(standard.density, DensityProfile::Standard);
        assert!(!standard.compact);
        assert_eq!(compact.density, DensityProfile::Compact);
        assert!(compact.compact);
        assert_eq!(desktop.density, DensityProfile::DesktopCompact);
        assert!(desktop.compact);
        assert_eq!(ide.density, DensityProfile::IdeDense);
        assert!(ide.compact);

        // Control height hierarchy: 32 -> 28 -> 26 -> 24
        assert_eq!(standard.control_height, 32.0);
        assert_eq!(compact.control_height, 28.0);
        assert_eq!(desktop.control_height, 26.0);
        assert_eq!(ide.control_height, 24.0);
        assert!((24.0..=26.0).contains(&ide.control_height));

        // Proportional sub/super control heights
        assert_eq!(
            (standard.control_height_xs, standard.control_height_sm, standard.control_height_lg),
            (16.0, 24.0, 40.0)
        );
        assert_eq!(
            (compact.control_height_xs, compact.control_height_sm, compact.control_height_lg),
            (14.0, 21.0, 35.0)
        );
        assert_eq!(
            (desktop.control_height_xs, desktop.control_height_sm, desktop.control_height_lg),
            (13.0, 20.0, 33.0)
        );
        assert_eq!(
            (ide.control_height_xs, ide.control_height_sm, ide.control_height_lg),
            (12.0, 18.0, 30.0)
        );

        // Monotonic spacing & margin scaling
        assert!(standard.padding > compact.padding);
        assert!(compact.padding > desktop.padding);
        assert!(desktop.padding > ide.padding);
        assert_eq!(ide.padding, 8.0);
        assert_eq!(ide.margin, 8.0);
        assert_eq!(ide.padding_sm, 4.0);
        assert_eq!(ide.margin_sm, 4.0);
        assert_eq!(ide.padding_lg, 12.0);
        assert_eq!(ide.margin_lg, 12.0);

        // Component heights contract across tiers
        assert_eq!(standard.components.menu_item_height, 40.0);
        assert_eq!(compact.components.menu_item_height, 32.0);
        assert_eq!(desktop.components.menu_item_height, 28.0);
        assert_eq!(ide.components.menu_item_height, 24.0);
        assert!(standard.components.layout_header_height > compact.components.layout_header_height);
        assert!(compact.components.layout_header_height > desktop.components.layout_header_height);
        assert!(desktop.components.layout_header_height > ide.components.layout_header_height);

        // Typography & radii stay balanced
        assert_eq!((standard.font_size, standard.font_size_sm), (14.0, 12.0));
        assert_eq!((compact.font_size, compact.font_size_sm), (13.0, 11.0));
        assert_eq!((desktop.font_size, desktop.font_size_sm), (13.0, 11.0));
        assert_eq!((ide.font_size, ide.font_size_sm), (12.0, 10.0));
        assert!(ide.line_height_base < compact.line_height_base);
        assert!(ide.line_height_base > ide.font_size);
        assert_eq!(
            (ide.border_radius_xs, ide.border_radius_sm, ide.border_radius, ide.border_radius_lg),
            (2.0, 3.0, 4.0, 6.0)
        );
    }

    #[test]
    fn compact_algorithm_backwards_compatibility_and_explicit_precedence() {
        let via_alg = AntTheme::from_config(&ThemeConfig {
            algorithms: vec![ThemeAlgorithm::Compact],
            ..ThemeConfig::default()
        });
        assert_eq!(via_alg.density, DensityProfile::Compact);
        assert_eq!(via_alg.control_height, 28.0);

        let via_cp = ConfigProvider::new().compact(true).resolve();
        assert_eq!(via_cp.density, DensityProfile::Compact);
        assert_eq!(via_cp.control_height, 28.0);

        // Explicit higher density wins regardless of call order
        let a = ConfigProvider::new()
            .compact(true)
            .density(DensityProfile::IdeDense)
            .resolve();
        let b = ConfigProvider::new()
            .density(DensityProfile::IdeDense)
            .compact(true)
            .resolve();
        assert_eq!(a.density, DensityProfile::IdeDense);
        assert_eq!(a.control_height, 24.0);
        assert_eq!(b.density, DensityProfile::IdeDense);
        assert_eq!(b.control_height, 24.0);

        // Toggling compact off after from_theme(&compact) reverts to Standard
        let reverted = ConfigProvider::from_theme(&AntTheme::compact())
            .compact(false)
            .resolve();
        assert_eq!(reverted.density, DensityProfile::Standard);
        assert_eq!(reverted.control_height, 32.0);
        assert!(!reverted.compact);

        // from_theme preserves IdeDense
        let preserved = ConfigProvider::from_theme(&AntTheme::ide_dense()).resolve();
        assert_eq!(preserved.density, DensityProfile::IdeDense);
        assert_eq!(preserved.control_height, 24.0);
    }

    #[test]
    fn dark_mode_composes_cleanly_with_ide_dense_and_wireframe() {
        let dark_ide = ConfigProvider::new()
            .dark(true)
            .density(DensityProfile::IdeDense)
            .primary(hex(0x722ED1))
            .resolve();

        assert!(dark_ide.dark);
        assert!(dark_ide.compact);
        assert_eq!(dark_ide.density, DensityProfile::IdeDense);
        assert_eq!(to_hex(dark_ide.color_bg_base), "#000000");
        assert_eq!(to_hex(dark_ide.color_bg_container), "#141414");
        assert_eq!(to_hex(dark_ide.color_bg_elevated), "#1F1F1F");
        assert_eq!(dark_ide.control_height, 24.0);
        assert_eq!(dark_ide.padding, 8.0);
        assert_eq!(dark_ide.components.menu_item_height, 24.0);

        // Wireframe + IdeDense zeroes all radii while keeping dense heights
        let wf = ConfigProvider::new()
            .wireframe(true)
            .density(DensityProfile::IdeDense)
            .resolve();
        assert_eq!(
            (wf.border_radius_xs, wf.border_radius_sm, wf.border_radius, wf.border_radius_lg),
            (0.0, 0.0, 0.0, 0.0)
        );
        assert_eq!(wf.control_height, 24.0);

        // Custom SeedToken scales proportionally
        let custom_seed = AntTheme::from_config(&ThemeConfig {
            seed: SeedToken {
                control_height: 40.0,
                size_unit: 8.0,
                ..SeedToken::default()
            },
            density: Some(DensityProfile::IdeDense),
            ..ThemeConfig::default()
        });
        assert_eq!(custom_seed.control_height, 30.0);
        assert_eq!(custom_seed.padding, 16.0);
    }

    #[test]
    fn font_tabular_sets_tnum_feature_and_density_matched_line_height() {
        let standard = AntTheme::light();
        let ide = AntTheme::ide_dense();

        let ts_std = standard.font_tabular(14.0);
        assert_eq!(ts_std.size, 14.0);
        assert_eq!(ts_std.weight, 400.0);
        assert_eq!(ts_std.line_height, 22.0);
        assert_eq!(ts_std.line_px(), 22.0);
        assert_eq!(ts_std.features, "'tnum' 1");

        let ts_ide = ide.font_tabular(12.0);
        assert_eq!(ts_ide.size, 12.0);
        assert_eq!(ts_ide.weight, 400.0);
        assert_eq!(ts_ide.line_height, 18.0);
        assert_eq!(ts_ide.line_px(), 18.0);
        assert_eq!(ts_ide.features, "'tnum' 1");

        // Degenerate sizes safely fall back to theme.font_size
        let ts_fallback = ide.font_tabular(-4.0);
        assert_eq!(ts_fallback.size, ide.font_size);
        assert_eq!(ts_fallback.features, "'tnum' 1");

        // Headless layout check with Rune text shaping
        fn view_tabular(_: &(), cx: &mut Cx<()>) -> El {
            let theme = AntTheme::ide_dense();
            configure_cx(cx, &theme);
            let style = theme.font_tabular(14.0);
            row()
                .child(text("111.1").key("num-ones").font(style))
                .child(text("888.8").key("num-eights").font(style))
        }
        let app = App::new(AppSpec::new("tabular-test", (400.0, 120.0), || (), view_tabular));
        let mut rt = app.headless_runtime((400.0, 120.0), Env::new(false, 1.0));
        rt.frame(0.0);
        let width_of = |key: &str| {
            rt.elements()
                .into_iter()
                .find(|e| !e.exiting && e.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("expected `{key}`"))
                .rect[2]
        };
        let w1 = width_of("num-ones");
        let w8 = width_of("num-eights");
        assert!(w1 > 0.0 && w8 > 0.0);
        assert!(
            (w1 - w8).abs() < 0.5,
            "tabular numerals should keep equal advance width: 111.1={w1:.2}, 888.8={w8:.2}",
        );
    }
}
