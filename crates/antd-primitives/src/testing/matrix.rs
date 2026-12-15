//! 8-way `(Light/Dark) x (Standard/IdeDense) x (en-US/zh-CN)` test matrix runner.

use rune::El;

use crate::context::UiCtx;
use antd_tokens::locale::AntLocale;
use antd_tokens::theme::{DensityProfile, ThemeAlgorithm, ThemeConfig};

use super::RuneTestHarness;

/// Built-in locales covered by the 8-way variant matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatrixLocale {
    EnUs,
    ZhCn,
}

impl MatrixLocale {
    /// BCP-47 tag string for diagnostic reporting.
    pub fn tag(self) -> &'static str {
        match self {
            Self::EnUs => "en-US",
            Self::ZhCn => "zh-CN",
        }
    }

    /// Construct the corresponding built-in [`AntLocale`].
    pub fn to_ant_locale(self) -> AntLocale {
        match self {
            Self::EnUs => AntLocale::en_us(),
            Self::ZhCn => AntLocale::zh_cn(),
        }
    }
}

/// One combination in the 8-way `(Light/Dark) x (Standard/IdeDense) x (en-US/zh-CN)` matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatrixVariant {
    pub dark: bool,
    pub density: DensityProfile,
    pub locale: MatrixLocale,
}

impl MatrixVariant {
    /// Canonical list of all 8 matrix combinations.
    pub fn all_eight() -> [Self; 8] {
        [
            Self {
                dark: false,
                density: DensityProfile::Standard,
                locale: MatrixLocale::EnUs,
            },
            Self {
                dark: false,
                density: DensityProfile::Standard,
                locale: MatrixLocale::ZhCn,
            },
            Self {
                dark: false,
                density: DensityProfile::IdeDense,
                locale: MatrixLocale::EnUs,
            },
            Self {
                dark: false,
                density: DensityProfile::IdeDense,
                locale: MatrixLocale::ZhCn,
            },
            Self {
                dark: true,
                density: DensityProfile::Standard,
                locale: MatrixLocale::EnUs,
            },
            Self {
                dark: true,
                density: DensityProfile::Standard,
                locale: MatrixLocale::ZhCn,
            },
            Self {
                dark: true,
                density: DensityProfile::IdeDense,
                locale: MatrixLocale::EnUs,
            },
            Self {
                dark: true,
                density: DensityProfile::IdeDense,
                locale: MatrixLocale::ZhCn,
            },
        ]
    }

    /// Human-readable variant label, e.g. `dark-ide_dense-zh-CN`.
    pub fn id(&self) -> String {
        let mode = if self.dark { "dark" } else { "light" };
        let density = match self.density {
            DensityProfile::Standard => "standard",
            DensityProfile::Compact => "compact",
            DensityProfile::DesktopCompact => "desktop_compact",
            DensityProfile::IdeDense => "ide_dense",
        };
        format!("{mode}-{density}-{}", self.locale.tag())
    }

    /// Build a [`ThemeConfig`] matching `self.dark` and `self.density`.
    pub fn to_theme_config(&self) -> ThemeConfig {
        let mut cfg = ThemeConfig::default();
        if self.dark {
            cfg.algorithms.push(ThemeAlgorithm::Dark);
        }
        cfg.density = Some(self.density);
        cfg
    }

    /// Build the matching [`AntLocale`].
    pub fn to_locale(&self) -> AntLocale {
        self.locale.to_ant_locale()
    }
}

/// Configuration for [`run_matrix_with`].
#[derive(Clone, Copy, Debug)]
pub struct MatrixConfig {
    pub viewport: (f32, f32),
    /// Check `runtime.overflow_warnings()` before and after each variant callback.
    pub check_overflows: bool,
}

impl Default for MatrixConfig {
    fn default() -> Self {
        Self {
            viewport: (1280.0, 800.0),
            check_overflows: true,
        }
    }
}

/// Summary returned after all 8 matrix variants complete cleanly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatrixReport {
    pub variants: Vec<MatrixVariant>,
}

fn check_variant_invariants<S: 'static>(
    harness: &RuneTestHarness<S>,
    variant: MatrixVariant,
    check_overflows: bool,
    phase: &str,
) {
    let vid = variant.id();
    let dups = harness.duplicate_keys();
    assert!(
        dups.is_empty(),
        "[matrix:{vid}:{phase}] Duplicate keys detected: {dups:?}"
    );
    if let Some(warnings) = harness.runtime().key_warnings() {
        assert!(
            warnings.is_empty(),
            "[matrix:{vid}:{phase}] Rune key warnings detected: {warnings:?}"
        );
    }

    let resolved_theme = harness.theme();
    assert_eq!(
        resolved_theme.dark, variant.dark,
        "[matrix:{vid}:{phase}] Theme dark mismatch"
    );
    assert_eq!(
        resolved_theme.density, variant.density,
        "[matrix:{vid}:{phase}] Theme density mismatch"
    );

    if check_overflows {
        let overflows = harness.overflow_warnings();
        assert!(
            overflows.is_empty(),
            "[matrix:{vid}:{phase}] Layout overflow warnings detected: {overflows:?}"
        );
    }
}

/// Traverse all 8 `(Light/Dark) x (Standard/IdeDense) x (en-US/zh-CN)` combinations,
/// constructing a fresh [`RuneTestHarness<S>`], checking render invariants before and after
/// `verify`, and returning a [`MatrixReport`].
pub fn run_matrix<S, Init, View, Verify>(
    viewport: (f32, f32),
    mut init_state: Init,
    view: View,
    verify: Verify,
) -> MatrixReport
where
    S: 'static,
    Init: FnMut() -> S,
    View: Fn(&S, &UiCtx) -> El + Clone + 'static,
    Verify: FnMut(&mut RuneTestHarness<S>, MatrixVariant),
{
    run_matrix_with(
        MatrixConfig {
            viewport,
            check_overflows: true,
        },
        move |_| init_state(),
        view,
        verify,
    )
}

/// Configurable version of [`run_matrix`] allowing per-variant state initialization
/// and optional overflow-warning suppression.
pub fn run_matrix_with<S, Init, View, Verify>(
    config: MatrixConfig,
    mut init_state: Init,
    view: View,
    mut verify: Verify,
) -> MatrixReport
where
    S: 'static,
    Init: FnMut(MatrixVariant) -> S,
    View: Fn(&S, &UiCtx) -> El + Clone + 'static,
    Verify: FnMut(&mut RuneTestHarness<S>, MatrixVariant),
{
    let variants = MatrixVariant::all_eight();
    let mut completed = Vec::with_capacity(variants.len());

    for variant in variants {
        let state = init_state(variant);
        let view_clone = view.clone();
        let mut harness = RuneTestHarness::with_config(
            state,
            view_clone,
            config.viewport,
            variant.to_theme_config(),
            variant.to_locale(),
        );
        harness.enable_key_warnings();
        harness.pump_rendered_frames(1, 1.0 / 60.0);

        check_variant_invariants(&harness, variant, config.check_overflows, "initial");
        verify(&mut harness, variant);
        check_variant_invariants(&harness, variant, config.check_overflows, "post-verify");

        completed.push(variant);
    }

    MatrixReport {
        variants: completed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{col, row, text};

    #[derive(Clone, Default)]
    struct MatrixProbeState {
        clicks: usize,
    }

    #[test]
    fn run_matrix_traverses_all_eight_combinations_with_distinct_tokens_and_locales() {
        let mut seen_ids = Vec::new();
        let mut seen_heights = std::collections::HashMap::new();

        let report = run_matrix(
            (800.0, 600.0),
            MatrixProbeState::default,
            |state, ui| {
                let theme = ui.theme();
                let ok_text = ui.locale().modal.ok_text.clone();
                let control_h = theme.control_height;
                col()
                    .key("matrix-root")
                    .padding(16.0)
                    .gap(8.0)
                    .child(
                        row()
                            .key("probe-btn")
                            .size(160.0, control_h)
                            .padding(4.0)
                            .fill(theme.color_bg_container)
                            .keyboard_focus_only()
                            .on_press(|s: &mut MatrixProbeState| s.clicks += 1)
                            .child(text(format!("{ok_text}: {}", state.clicks)).key("probe-lbl")),
                    )
            },
            |harness, variant| {
                seen_ids.push(variant.id());
                let rect = harness.presented("probe-btn").expect("probe-btn presented").0;
                seen_heights.insert(variant.density, rect[3]);

                // Locale reflects en-US vs zh-CN properly.
                let label_text = harness
                    .elements()
                    .into_iter()
                    .find(|e| e.key.as_deref() == Some("probe-lbl"))
                    .and_then(|e| e.text)
                    .unwrap_or_default();
                match variant.locale {
                    MatrixLocale::EnUs => assert!(label_text.starts_with(&AntLocale::en_us().modal.ok_text)),
                    MatrixLocale::ZhCn => assert!(label_text.starts_with(&AntLocale::zh_cn().modal.ok_text)),
                }

                harness.click_key("probe-btn");
                assert_eq!(harness.state().clicks, 1);
                harness.assert_no_sticky_mouse_focus();
            },
        );

        assert_eq!(report.variants.len(), 8);
        assert_eq!(seen_ids.len(), 8);
        let std_h = seen_heights[&DensityProfile::Standard];
        let ide_h = seen_heights[&DensityProfile::IdeDense];
        assert!(
            ide_h < std_h,
            "Expected IdeDense control height ({ide_h}) < Standard ({std_h})"
        );
    }
}
