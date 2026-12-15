//! Official Ant Design v5/v6 responsive breakpoints (`Breakpoint`, `ScreenMap`, `active_breakpoints`).

use crate::theme::AntTheme;

/// Returns active breakpoint tag flags `("xs".."xxl", active)` for `grid/demo/useBreakpoint.tsx`.
pub fn active_breakpoints(theme: &AntTheme) -> Vec<(&'static str, bool)> {
    let s = theme.screens();
    vec![
        ("xs", s.xs),
        ("sm", s.sm),
        ("md", s.md),
        ("lg", s.lg),
        ("xl", s.xl),
        ("xxl", s.xxl),
    ]
}

/// Official Ant Design v5/v6 responsive breakpoints (`screenXS/SM/MD/LG/XL/XXL`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Breakpoint {
    /// `< 576px` (extra small / mobile portrait)
    Xs,
    /// `>= 576px` (small / mobile landscape)
    Sm,
    /// `>= 768px` (medium / tablet)
    Md,
    /// `>= 992px` (large / compact desktop)
    Lg,
    /// `>= 1200px` (extra large / desktop)
    Xl,
    /// `>= 1600px` (ultra-wide desktop)
    Xxl,
}

impl Breakpoint {
    pub const SM_PX: f32 = 576.0;
    pub const MD_PX: f32 = 768.0;
    pub const LG_PX: f32 = 992.0;
    pub const XL_PX: f32 = 1200.0;
    pub const XXL_PX: f32 = 1600.0;
    pub const XXXL_PX: f32 = 1920.0;

    /// Classifies a logical viewport width in points into its active Ant Design breakpoint.
    pub fn from_width(width: f32) -> Self {
        if width >= Self::XXL_PX {
            Self::Xxl
        } else if width >= Self::XL_PX {
            Self::Xl
        } else if width >= Self::LG_PX {
            Self::Lg
        } else if width >= Self::MD_PX {
            Self::Md
        } else if width >= Self::SM_PX {
            Self::Sm
        } else {
            Self::Xs
        }
    }

    pub const fn min_width(self) -> f32 {
        match self {
            Self::Xs => 0.0,
            Self::Sm => Self::SM_PX,
            Self::Md => Self::MD_PX,
            Self::Lg => Self::LG_PX,
            Self::Xl => Self::XL_PX,
            Self::Xxl => Self::XXL_PX,
        }
    }
}

/// Active responsive screen flags matching Ant Design `Grid.useBreakpoint()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenMap {
    pub width: f32,
    pub breakpoint: Breakpoint,
    pub xs: bool,
    pub sm: bool,
    pub md: bool,
    pub lg: bool,
    pub xl: bool,
    pub xxl: bool,
}

impl ScreenMap {
    pub fn from_width(width: f32) -> Self {
        let width = if width.is_finite() && width > 0.0 { width } else { 1280.0 };
        let breakpoint = Breakpoint::from_width(width);
        Self {
            width,
            breakpoint,
            xs: width < Breakpoint::SM_PX,
            sm: width >= Breakpoint::SM_PX,
            md: width >= Breakpoint::MD_PX,
            lg: width >= Breakpoint::LG_PX,
            xl: width >= Breakpoint::XL_PX,
            xxl: width >= Breakpoint::XXL_PX,
        }
    }

    /// Official Ant Design docs mobile threshold (`< 768px`, matching `.dumi/hooks/useIsMobile.ts`).
    pub const fn is_mobile(self) -> bool {
        !self.md
    }

    /// Ant Design v6.3 `xxxl` (`>= 1920px`) screen helper.
    pub const fn xxxl(self) -> bool {
        self.width >= Breakpoint::XXXL_PX
    }

    pub fn at_least(self, bp: Breakpoint) -> bool {
        self.breakpoint >= bp
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_map_tracks_antd_breakpoints_and_mobile_threshold() {
        let mobile = ScreenMap::from_width(480.0);
        assert_eq!(mobile.breakpoint, Breakpoint::Xs);
        assert!(mobile.is_mobile());
        assert!(mobile.xs);
        assert!(!mobile.sm);
        assert!(!mobile.md);

        let tablet = ScreenMap::from_width(768.0);
        assert_eq!(tablet.breakpoint, Breakpoint::Md);
        assert!(!tablet.is_mobile());
        assert!(tablet.sm && tablet.md && !tablet.lg);

        let ultra = ScreenMap::from_width(1920.0);
        assert_eq!(ultra.breakpoint, Breakpoint::Xxl);
        assert!(ultra.xxl && ultra.xxxl());

        let theme = AntTheme::light().with_viewport(992.0);
        assert_eq!(theme.breakpoint(), Breakpoint::Lg);
        assert_eq!(
            active_breakpoints(&theme),
            vec![("xs", false), ("sm", true), ("md", true), ("lg", true), ("xl", false), ("xxl", false)],
        );
    }
}
