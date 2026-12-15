//! Ant Design 24-column responsive `Grid` (`Row`, `Col`, `Breakpoint`, `ScreenMap`) (`Layout`).

use rune::{El, GridTrack, col, el, row};

use super::flex::FlexAlign;
use crate::context::UiCtx;
use crate::primitives::PartModifiers;
use crate::theme::AntTheme;

/// Semantic sub-parts of [`Row`] / [`Col`] customisable via [`PartModifiers<GridPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GridPart {
    Row,
    Col,
}

/// Flex sizing mode for [`Col`] (`grid/demo/flex-stretch.tsx`, `flex="100px"`, `flex="auto"`, `flex={2}`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColFlex {
    Grow(f32),
    Auto,
    Px(f32),
    None,
}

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

/// One column in a 24-column responsive Ant Design `Row`.
pub struct Col {
    key: Option<String>,
    span: u8,
    offset: u8,
    push: u8,
    pull: u8,
    order: i32,
    xs: Option<u8>,
    sm: Option<u8>,
    md: Option<u8>,
    lg: Option<u8>,
    xl: Option<u8>,
    xxl: Option<u8>,
    flex: Option<ColFlex>,
    child: El,
}

impl Col {
    pub fn new(span: u8, child: El) -> Self {
        Self {
            key: None,
            span: span.min(24),
            offset: 0,
            push: 0,
            pull: 0,
            order: 0,
            xs: None,
            sm: None,
            md: None,
            lg: None,
            xl: None,
            xxl: None,
            flex: None,
            child,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn offset(mut self, offset: u8) -> Self {
        self.offset = offset.min(23);
        self
    }

    /// Shifts column right by `cols` grid tracks (matching Ant Design `Col.push`).
    pub fn push(mut self, cols: u8) -> Self {
        self.push = cols.min(24);
        self
    }

    /// Shifts column left by `cols` grid tracks (matching Ant Design `Col.pull`).
    pub fn pull(mut self, cols: u8) -> Self {
        self.pull = cols.min(24);
        self
    }

    /// Visual flex/grid sort order (smaller numbers render first, matching `Col.order`).
    pub fn order(mut self, order: i32) -> Self {
        self.order = order;
        self
    }

    pub fn xs(mut self, span: u8) -> Self { self.xs = Some(span.min(24)); self }
    pub fn sm(mut self, span: u8) -> Self { self.sm = Some(span.min(24)); self }
    pub fn md(mut self, span: u8) -> Self { self.md = Some(span.min(24)); self }
    pub fn lg(mut self, span: u8) -> Self { self.lg = Some(span.min(24)); self }
    pub fn xl(mut self, span: u8) -> Self { self.xl = Some(span.min(24)); self }
    pub fn xxl(mut self, span: u8) -> Self { self.xxl = Some(span.min(24)); self }

    /// Configures flex sizing for `Col` (`flex="100px"`, `flex="auto"`, `flex={2}`, `flex="none"`).
    pub fn flex(mut self, flex: ColFlex) -> Self {
        self.flex = Some(flex);
        self
    }

    pub fn flex_grow(mut self, ratio: f32) -> Self {
        self.flex = Some(ColFlex::Grow(ratio.max(0.0)));
        self
    }

    pub fn flex_px(mut self, px: f32) -> Self {
        self.flex = Some(ColFlex::Px(px.max(0.0)));
        self
    }

    /// Resolves effective column span (`0` hides the column) via mobile-first Ant Design cascade.
    pub fn resolve_span(&self, bp: Breakpoint) -> u8 {
        let mut s = self.span;
        if let Some(v) = self.xs { s = v; }
        if bp >= Breakpoint::Sm && let Some(v) = self.sm { s = v; }
        if bp >= Breakpoint::Md && let Some(v) = self.md { s = v; }
        if bp >= Breakpoint::Lg && let Some(v) = self.lg { s = v; }
        if bp >= Breakpoint::Xl && let Some(v) = self.xl { s = v; }
        if bp >= Breakpoint::Xxl && let Some(v) = self.xxl { s = v; }
        s.min(24)
    }
}

/// 24-column responsive CSS-Grid/Flex-backed row (`Row` + `Col`) with `(gx, gy)` gutters,
/// responsive gutter maps, `flex-stretch`, `wrap`, vertical `align`, `order`, and `push`/`pull`.
pub struct Row {
    key: Option<String>,
    gutter_x: f32,
    gutter_y: f32,
    responsive_gutter_x: Option<[f32; 6]>,
    wrap: bool,
    align: FlexAlign,
    cols: Vec<Col>,
    parts: PartModifiers<GridPart>,
}

impl Row {
    pub fn new() -> Self {
        Self {
            key: None,
            gutter_x: 0.0,
            gutter_y: 0.0,
            responsive_gutter_x: None,
            wrap: true,
            align: FlexAlign::Stretch,
            cols: Vec::new(),
            parts: PartModifiers::default(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn gutter(mut self, x: f32, y: f32) -> Self {
        self.gutter_x = x.max(0.0);
        self.gutter_y = y.max(0.0);
        self.responsive_gutter_x = None;
        self
    }

    /// Configures responsive horizontal gutter (`[xs, sm, md, lg, xl, xxl]`) plus vertical gutter `y`.
    pub fn gutter_responsive(mut self, xs_to_xxl: [f32; 6], y: f32) -> Self {
        self.responsive_gutter_x = Some(xs_to_xxl);
        self.gutter_y = y.max(0.0);
        self
    }

    /// Controls wrapping in flex-column rows (`wrap={false}` for `grid/demo/flex-stretch.tsx`).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Sets vertical alignment of columns inside each row track (`Start`, `Center`, `End`, `Stretch`).
    pub fn align(mut self, align: FlexAlign) -> Self {
        self.align = align;
        self
    }

    pub fn col(mut self, c: Col) -> Self {
        self.cols.push(c);
        self
    }

    pub fn cols(mut self, cols: impl IntoIterator<Item = Col>) -> Self {
        self.cols.extend(cols);
        self
    }

    /// Customises semantic sub-parts (`Row`, `Col`).
    pub fn parts(mut self, parts: PartModifiers<GridPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let bp = theme.breakpoint();
        let gx = self.responsive_gutter_x.map_or(self.gutter_x, |arr| {
            let idx = match bp {
                Breakpoint::Xs => 0,
                Breakpoint::Sm => 1,
                Breakpoint::Md => 2,
                Breakpoint::Lg => 3,
                Breakpoint::Xl => 4,
                Breakpoint::Xxl => 5,
            };
            arr[idx].max(0.0)
        });
        let gy = self.gutter_y;

        if self.cols.iter().any(|c| c.order != 0) {
            self.cols.sort_by_key(|c| c.order);
        }

        if self.cols.iter().any(|c| c.flex.is_some()) {
            let mut r = row().w_full().min_w(0.0).gaps(gy, gx);
            if self.wrap {
                r = r.flex_wrap();
            }
            r = match self.align {
                FlexAlign::Start => r.items_start(),
                FlexAlign::Center => r.items_center(),
                FlexAlign::End => r.items_end(),
                FlexAlign::Baseline => r.items_baseline(),
                FlexAlign::Stretch => r.items_stretch(),
            };
            if let Some(key) = self.key {
                r = r.key(key);
            }
            let children = self.cols.into_iter().filter_map(|c| {
                let span = c.resolve_span(bp);
                if span == 0 && c.flex.is_none() {
                    return None;
                }
                let mut cell = col().min_w(0.0);
                cell = match c.flex {
                    Some(ColFlex::Grow(ratio)) => cell.w(0.0).grow(ratio.max(0.01)),
                    Some(ColFlex::Auto) => cell.w(0.0).grow(1.0),
                    Some(ColFlex::Px(px)) => cell.w(px).shrink_by(0.0),
                    Some(ColFlex::None) => cell.w_fit().shrink_by(0.0),
                    None => cell.w(0.0).grow(span as f32),
                };
                if let Some(key) = c.key {
                    cell = cell.key(key);
                }
                Some(self.parts.apply_part(GridPart::Col, cell.child(c.child), theme))
            });
            let r = self.parts.apply_part(GridPart::Row, r.children(children), theme);
            return self.parts.apply_root(r, theme);
        }

        let tracks = vec![GridTrack::fr(1.0); 24];
        let mut g = el()
            .w_full()
            .min_w(0.0)
            .grid_columns(&tracks)
            .gaps(gy, 0.0);
        g = match self.align {
            FlexAlign::Start => g.items_start(),
            FlexAlign::Center => g.items_center(),
            FlexAlign::End => g.items_end(),
            FlexAlign::Baseline => g.items_baseline(),
            FlexAlign::Stretch => g.items_stretch(),
        };
        if let Some(key) = self.key {
            g = g.key(key);
        }

        let mut children = Vec::new();
        let mut cur_col = 0usize;
        let mut cur_row = 0usize;
        for c in self.cols {
            let span = c.resolve_span(bp);
            if span == 0 {
                continue;
            }
            let offset = if span >= 24 { 0 } else { c.offset.min(24 - span) };
            let need = offset as usize + span as usize;
            if cur_col + need > 24 {
                cur_row += 1;
                cur_col = 0;
            }
            let flow_col = cur_col + offset as usize;
            let visual_col = (flow_col as i32 + c.push as i32 - c.pull as i32)
                .clamp(0, (24 - span) as i32) as usize;
            let mut cell = col()
                .w_full()
                .min_w(0.0)
                .grid_place(visual_col, span as usize, cur_row, 1);
            if gx > 0.0 {
                cell = cell.px(gx * 0.5);
            }
            cell = cell.child(c.child);
            if let Some(key) = c.key {
                cell = cell.key(key);
            }
            children.push(self.parts.apply_part(GridPart::Col, cell, theme));
            cur_col = flow_col + span as usize;
        }
        let g = self.parts.apply_part(GridPart::Row, g.children(children), theme);
        self.parts.apply_root(g, theme)
    }
}

impl Default for Row {
    fn default() -> Self {
        Self::new()
    }
}
