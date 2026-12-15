//! Ant Design v6 `Steps` (`Default`, `Dot`, `Navigation`, `Panel`, `Inline`; `Filled` & `Outlined`) (`Navigation`).

#[path = "steps_item.rs"]
mod steps_item;
#[path = "steps_panel.rs"]
mod steps_panel;
#[path = "steps_parts.rs"]
mod steps_parts;
#[path = "steps_styles.rs"]
mod steps_styles;

use std::rc::Rc;

use rune::{Color, El, TextStyle, Tx, col, el, row};

use crate::context::UiCtx;
use crate::layout::Breakpoint;
use crate::primitives::{IconSource, PartModifiers, Slot};

use steps_item::{StepsBuildEnv, append_step_item};
pub use steps_styles::{
    DisplayStep, StepsPart, StepsStyleInfo, StepsStyles, compute_display_steps,
};
use steps_styles::{StepsCurrentState, apply_root_styles};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepStatus {
    #[default]
    Wait,
    Process,
    Finish,
    Error,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepsDirection {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepsStyle {
    #[default]
    Default,
    Dot,
    Navigation,
    Panel,
    Inline,
}

/// Visual icon/panel variant introduced in Ant Design v6.7.0 (`filled` | `outlined`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepsVariant {
    #[default]
    Filled,
    Outlined,
}

/// Title/description placement relative to step icon (`Horizontal` right vs `Vertical` below).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepsTitlePlacement {
    #[default]
    Horizontal,
    Vertical,
}

/// One step item in `Steps`.
#[derive(Clone)]
pub struct StepItem {
    pub title: String,
    pub sub_title: Option<String>,
    pub description: Option<String>,
    pub title_slot: Option<Slot>,
    pub sub_title_slot: Option<Slot>,
    pub description_slot: Option<Slot>,
    pub icon: Option<IconSource>,
    pub icon_spin: bool,
    pub status: Option<StepStatus>,
    pub disabled: bool,
}

impl StepItem {
    pub fn new(title: impl Into<Slot>) -> Self {
        let slot = title.into();
        let plain = slot.search_text().unwrap_or("").to_owned();
        let title_slot = (!matches!(slot, Slot::Text(_))).then_some(slot);
        Self {
            title: plain,
            sub_title: None,
            description: None,
            title_slot,
            sub_title_slot: None,
            description_slot: None,
            icon: None,
            icon_spin: false,
            status: None,
            disabled: false,
        }
    }

    pub fn sub_title(mut self, sub: impl Into<Slot>) -> Self {
        let slot = sub.into();
        self.sub_title = Some(slot.search_text().unwrap_or("").to_owned());
        self.sub_title_slot = (!matches!(slot, Slot::Text(_))).then_some(slot);
        self
    }

    pub fn description(mut self, desc: impl Into<Slot>) -> Self {
        let slot = desc.into();
        self.description = Some(slot.search_text().unwrap_or("").to_owned());
        self.description_slot = (!matches!(slot, Slot::Text(_))).then_some(slot);
        self
    }

    /// Ant Design v6 canonical alias for `description`.
    pub fn content(self, desc: impl Into<Slot>) -> Self {
        self.description(desc)
    }

    /// Custom icon replacing the default step number/check circle.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Spins the custom step icon (e.g. `LOADING` in official `icon.tsx`).
    pub fn icon_spin(mut self, spin: bool) -> Self {
        self.icon_spin = spin;
        self
    }

    pub fn status(mut self, status: StepStatus) -> Self {
        self.status = Some(status);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Multi-step workflow progress indicator (`Steps`).
pub struct Steps {
    key: String,
    current: usize,
    initial: usize,
    items: Vec<StepItem>,
    direction: StepsDirection,
    style: StepsStyle,
    variant: StepsVariant,
    title_placement: StepsTitlePlacement,
    status: Option<StepStatus>,
    percent: Option<f32>,
    small: bool,
    responsive: bool,
    ellipsis: bool,
    max_count: Option<usize>,
    offset: usize,
    title_color: Option<Color>,
    subtitle_color: Option<Color>,
    rail_color: Option<Color>,
    styles: StepsStyles,
    styles_fn: Option<Rc<dyn Fn(&StepsStyleInfo) -> StepsStyles>>,
    parts: PartModifiers<StepsPart>,
    clickable_uncontrolled: bool,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)>>,
}

impl Steps {
    pub fn new(key: impl Into<String>, current: usize, items: Vec<StepItem>) -> Self {
        Self {
            key: key.into(),
            current,
            initial: 0,
            items,
            direction: StepsDirection::Horizontal,
            style: StepsStyle::Default,
            variant: StepsVariant::Filled,
            title_placement: StepsTitlePlacement::Horizontal,
            status: None,
            percent: None,
            small: false,
            responsive: true,
            ellipsis: false,
            max_count: None,
            offset: 0,
            title_color: None,
            subtitle_color: None,
            rail_color: None,
            styles: StepsStyles::default(),
            styles_fn: None,
            parts: PartModifiers::default(),
            clickable_uncontrolled: false,
            on_change: None,
        }
    }

    pub fn direction(mut self, dir: StepsDirection) -> Self {
        self.direction = dir;
        self
    }

    /// Ant Design v6 canonical alias for `direction`.
    pub fn orientation(mut self, dir: StepsDirection) -> Self {
        self.direction = dir;
        self
    }

    pub fn steps_style(mut self, style: StepsStyle) -> Self {
        self.style = style;
        self
    }

    /// Ant Design v6.7.0 style variant (`Filled` default | `Outlined`).
    pub fn variant(mut self, variant: StepsVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn title_placement(mut self, placement: StepsTitlePlacement) -> Self {
        self.title_placement = placement;
        self
    }

    /// Overrides the status of the active `current` step (e.g. `StepStatus::Error`).
    pub fn status(mut self, status: StepStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Displays progress percentage (`0..=100`) on the current `Process` step (non-inline).
    pub fn percent(mut self, percent: f32) -> Self {
        self.percent = Some(percent.clamp(0.0, 100.0));
        self
    }

    /// Starting index offset for step numbers (default `0` → displays `1, 2, 3...`).
    pub fn initial(mut self, initial: usize) -> Self {
        self.initial = initial;
        self
    }

    pub fn small(mut self, small: bool) -> Self {
        self.small = small;
        self
    }

    /// Automatically switches to vertical layout below `576px` (`Breakpoint::Xs`, default `true`).
    pub fn responsive(mut self, responsive: bool) -> Self {
        self.responsive = responsive;
        self
    }

    /// Truncates long titles, subtitles, and descriptions with ellipsis (`steps.ellipsis`).
    pub fn ellipsis(mut self, ellipsis: bool) -> Self {
        self.ellipsis = ellipsis;
        self
    }

    /// Maximum visible step items (`>= 3`); collapsed ranges show disabled ellipsis steps.
    pub fn max_count(mut self, max_count: usize) -> Self {
        self.max_count = Some(max_count);
        self
    }

    /// Leading empty flex cells for `StepsStyle::Inline` (`steps.offset`).
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = offset;
        self
    }

    pub fn title_color(mut self, color: Color) -> Self {
        self.title_color = Some(color);
        self
    }

    pub fn subtitle_color(mut self, color: Color) -> Self {
        self.subtitle_color = Some(color);
        self
    }

    pub fn rail_color(mut self, color: Color) -> Self {
        self.rail_color = Some(color);
        self
    }

    /// Semantic slot style overrides (`StepsProps['styles']`, AntD v6.0.0).
    pub fn styles(mut self, styles: StepsStyles) -> Self {
        self.styles = self.styles.merge(styles);
        self
    }

    /// Dynamic semantic slot style resolver (`(info) => StepsStyles`, AntD v6.0.0).
    pub fn styles_fn(mut self, f: impl Fn(&StepsStyleInfo) -> StepsStyles + 'static) -> Self {
        self.styles_fn = Some(Rc::new(f));
        self
    }

    /// Attaches semantic part style/attribute overrides via [`PartModifiers<StepsPart>`].
    pub fn parts(mut self, parts: PartModifiers<StepsPart>) -> Self {
        self.parts = parts;
        self
    }

    /// Enables uncontrolled step switching when clicked without passing `on_change`.
    pub fn clickable(mut self, clickable: bool) -> Self {
        self.clickable_uncontrolled = clickable;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, idx, tx| {
            f(s.downcast::<S>(), idx, tx);
        }));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let controlled = self.on_change.is_some();
        let current = if controlled || !self.clickable_uncontrolled {
            self.current
        } else {
            cx.store()
                .get::<StepsCurrentState>(cx.scope(), &self.key)
                .map_or(self.current, |s| s.0)
        };

        let mapped_cur = current.saturating_sub(self.initial);
        let (display_steps, active_pos) =
            compute_display_steps(&self.items, current, self.initial, self.max_count);
        let active_idx = active_pos.unwrap_or(usize::MAX);
        let count = display_steps.len();

        let is_dot = matches!(self.style, StepsStyle::Dot | StepsStyle::Inline);
        let is_inline = self.style == StepsStyle::Inline;
        let is_nav = self.style == StepsStyle::Navigation;
        let is_panel = self.style == StepsStyle::Panel;
        let auto_vertical = self.responsive
            && theme.breakpoint() == Breakpoint::Xs
            && !is_inline
            && !is_panel;
        let horizontal = is_panel || (self.direction == StepsDirection::Horizontal && !auto_vertical);
        let eff_dir = if horizontal { StepsDirection::Horizontal } else { StepsDirection::Vertical };
        let style_info = StepsStyleInfo { steps_style: self.style, variant: self.variant, direction: eff_dir, small: self.small, current };
        let eff_styles = if let Some(ref f) = self.styles_fn { self.styles.clone().merge(f(&style_info)) } else { self.styles.clone() };
        let title_ov = eff_styles.item_title_color.or(self.title_color);
        let sub_ov = eff_styles.item_subtitle_color.or(self.subtitle_color);
        let rail_ov = eff_styles.item_rail_color.or(self.rail_color);

        let statuses: Vec<StepStatus> = display_steps
            .iter()
            .map(|ds| {
                ds.item.status.unwrap_or_else(|| match ds.origin_index {
                    Some(orig) if orig < mapped_cur => StepStatus::Finish,
                    Some(orig) if orig == mapped_cur => self.status.unwrap_or(StepStatus::Process),
                    _ => StepStatus::Wait,
                })
            })
            .collect();

        if is_panel {
            let panel = steps_panel::build_panel_steps(
                &self.key,
                display_steps,
                &statuses,
                active_idx,
                self.initial,
                self.small,
                self.variant,
                title_ov,
                sub_ov,
                self.clickable_uncontrolled,
                controlled,
                self.on_change,
                &self.parts,
                cx,
            );
            let panel_root = self.parts.apply_part(StepsPart::Root, apply_root_styles(panel, &eff_styles), theme);
            return self.parts.apply_root(panel_root, theme);
        }

        let eff_percent = if is_inline { None } else { self.percent };
        let vert_label = if !horizontal || is_nav {
            false
        } else if is_dot {
            true
        } else {
            self.title_placement == StepsTitlePlacement::Vertical
        };

        let icon_sz: f32 = if is_inline {
            6.0
        } else if is_dot {
            10.0
        } else if self.small {
            24.0
        } else {
            32.0
        };
        let outer_icon_sz = if eff_percent.is_some() && !is_dot {
            icon_sz + 8.0
        } else {
            icon_sz
        };
        let rail_thick = if is_dot && !is_inline { 2.0 } else { 1.0 };

        let title_base = if is_inline {
            theme.font_sm()
        } else if self.small {
            theme.font_base()
        } else {
            theme.font_lg()
        };
        let title_font = TextStyle::new(title_base.size, 400.0).lh(title_base.line_height);
        let sub_font = if is_inline || self.small {
            theme.font_sm()
        } else {
            theme.font_base()
        };
        let desc_base = theme.font_base();
        let desc_font = if eff_styles.item_content_italic {
            TextStyle::new(desc_base.size, 400.0).lh(desc_base.line_height).italic()
        } else {
            desc_base
        };
        let heading_h = if is_inline {
            6.0
        } else if is_dot {
            if horizontal { 10.0 } else { title_font.line_height }
        } else {
            outer_icon_sz.max(title_font.line_height)
        };

        let mut container = if horizontal {
            let mut r = row().w_full().items_start().gap(0.0);
            if is_inline {
                for i in 0..self.offset {
                    r = r.child(el().key(format!("{}/offset-{i}", self.key)).grow(1.0).shrink().w(0.0));
                }
            } else if is_nav {
                r = r.items_center();
                if eff_styles.root_border_width.is_none() && eff_styles.root_border_color.is_none() {
                    r = r.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);
                }
            }
            r
        } else {
            col().w_full().gap(0.0)
        }
        .key(self.key.clone())
        .instant_changes();
        container = apply_root_styles(container, &eff_styles);

        let env = StepsBuildEnv {
            key: &self.key,
            initial: self.initial,
            active_idx,
            count,
            small: self.small,
            ellipsis: self.ellipsis,
            has_max_count: self.max_count.is_some(),
            horizontal,
            is_dot,
            is_inline,
            is_nav,
            vert_label,
            icon_sz,
            outer_icon_sz,
            heading_h,
            rail_thick,
            eff_percent,
            variant: self.variant,
            controlled,
            clickable_uncontrolled: self.clickable_uncontrolled,
            on_change: &self.on_change,
            title_ov,
            sub_ov,
            rail_ov,
            eff_styles: &eff_styles,
            parts: &self.parts,
            title_font,
            sub_font,
            desc_font,
            statuses: &statuses,
        };

        for (idx, ds) in display_steps.into_iter().enumerate() {
            container = append_step_item(container, idx, ds, &env, cx);
        }

        let container = self.parts.apply_part(StepsPart::Root, container, theme);
        self.parts.apply_root(container, theme)
    }
}
