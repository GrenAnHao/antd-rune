//! Shared styles, semantic slot overrides, and `maxCount` collapsing for `Steps`.

use std::collections::BTreeSet;

use rune::{Color, El};

use super::{StepItem, StepStatus, StepsDirection, StepsStyle, StepsVariant};

/// Store-backed uncontrolled `Steps` active step index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct StepsCurrentState(pub usize);

/// Semantic part identifiers for `Steps` styling overrides via `PartModifiers<StepsPart>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepsPart {
    Root,
    Item,
    Icon,
    Title,
    SubTitle,
    Description,
    Rail,
    NavIndicator,
}

/// Normalized visible step produced by `compute_display_steps` (`maxCount` collapsing).
#[derive(Clone)]
pub struct DisplayStep {
    pub item: StepItem,
    /// `Some(index)` in the original `items` slice (0-based relative to `initial`), or `None` for collapsed ellipsis.
    pub origin_index: Option<usize>,
    /// Semantic reconciliation key suffix matching Ant Design `useDisplaySteps.ts`
    /// (`"step-{origin_index}"` or `"ellipsis-{prev_index}-{next_index}"`).
    pub key_suffix: String,
}

/// Snapshot of resolved `Steps` props passed to `Steps::styles_fn` (`info.props` in AntD v6).
#[derive(Clone, Debug)]
pub struct StepsStyleInfo {
    pub steps_style: StepsStyle,
    pub variant: StepsVariant,
    pub direction: StepsDirection,
    pub small: bool,
    pub current: usize,
}

/// Per-semantic-slot style overrides matching Ant Design v6 `StepsProps['styles']`.
#[derive(Clone, Debug, Default)]
pub struct StepsStyles {
    pub root_border_width: Option<f32>,
    pub root_border_color: Option<Color>,
    pub root_border_dashed: bool,
    pub root_border_radius: Option<f32>,
    pub root_padding: Option<f32>,
    pub root_bg: Option<Color>,
    pub item_icon_radius_pct: Option<f32>,
    pub item_title_color: Option<Color>,
    pub item_subtitle_color: Option<Color>,
    pub item_content_color: Option<Color>,
    pub item_content_italic: bool,
    pub item_rail_color: Option<Color>,
}

impl StepsStyles {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn root_border(mut self, width: f32, color: Color) -> Self {
        self.root_border_width = Some(width);
        self.root_border_color = Some(color);
        self
    }

    pub fn root_border_dashed(mut self, dashed: bool) -> Self {
        self.root_border_dashed = dashed;
        self
    }

    pub fn root_border_color(mut self, color: Color) -> Self {
        self.root_border_color = Some(color);
        self
    }

    pub fn root_border_radius(mut self, radius: f32) -> Self {
        self.root_border_radius = Some(radius);
        self
    }

    pub fn root_padding(mut self, padding: f32) -> Self {
        self.root_padding = Some(padding);
        self
    }

    pub fn root_bg(mut self, color: Color) -> Self {
        self.root_bg = Some(color);
        self
    }

    /// Fractional icon corner radius relative to diameter (`0.30` = `'30%'`, default `0.5` = circle).
    pub fn item_icon_radius_pct(mut self, pct: f32) -> Self {
        self.item_icon_radius_pct = Some(pct);
        self
    }

    pub fn item_title_color(mut self, color: Color) -> Self {
        self.item_title_color = Some(color);
        self
    }

    pub fn item_subtitle_color(mut self, color: Color) -> Self {
        self.item_subtitle_color = Some(color);
        self
    }

    pub fn item_content_color(mut self, color: Color) -> Self {
        self.item_content_color = Some(color);
        self
    }

    pub fn item_content_italic(mut self, italic: bool) -> Self {
        self.item_content_italic = italic;
        self
    }

    pub fn item_rail_color(mut self, color: Color) -> Self {
        self.item_rail_color = Some(color);
        self
    }

    pub fn merge(self, other: Self) -> Self {
        Self {
            root_border_width: other.root_border_width.or(self.root_border_width),
            root_border_color: other.root_border_color.or(self.root_border_color),
            root_border_dashed: self.root_border_dashed || other.root_border_dashed,
            root_border_radius: other.root_border_radius.or(self.root_border_radius),
            root_padding: other.root_padding.or(self.root_padding),
            root_bg: other.root_bg.or(self.root_bg),
            item_icon_radius_pct: other.item_icon_radius_pct.or(self.item_icon_radius_pct),
            item_title_color: other.item_title_color.or(self.item_title_color),
            item_subtitle_color: other.item_subtitle_color.or(self.item_subtitle_color),
            item_content_color: other.item_content_color.or(self.item_content_color),
            item_content_italic: self.item_content_italic || other.item_content_italic,
            item_rail_color: other.item_rail_color.or(self.item_rail_color),
        }
    }
}

pub(super) fn apply_root_styles(mut root: El, styles: &StepsStyles) -> El {
    if styles.root_border_width.is_some() || styles.root_border_color.is_some() {
        let bw = styles.root_border_width.unwrap_or(1.0);
        let bc = styles.root_border_color.unwrap_or(Color::TRANSPARENT);
        root = root.border(bw, bc).border_layout();
        if styles.root_border_dashed {
            root = root.border_dash(4.0, 3.0);
        }
    }
    if let Some(r) = styles.root_border_radius {
        root = root.radius(r);
    }
    if let Some(p) = styles.root_padding {
        root = root.padding(p);
    }
    if let Some(bg) = styles.root_bg {
        root = root.fill(bg);
    }
    root
}

/// Exact port of `.ref/ant-design/components/steps/useDisplaySteps.ts`.
pub fn compute_display_steps(
    items: &[StepItem],
    current: usize,
    initial: usize,
    max_count: Option<usize>,
) -> (Vec<DisplayStep>, Option<usize>) {
    let total = items.len();
    let mapped_cur = current.saturating_sub(initial);
    if total == 0 {
        return (Vec::new(), None);
    }

    let Some(mc) = max_count.filter(|&m| m >= 3 && total > m) else {
        let out = items
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, item)| DisplayStep {
                item,
                origin_index: Some(i),
                key_suffix: format!("step-{i}"),
            })
            .collect();
        return (out, (mapped_cur < total).then_some(mapped_cur));
    };

    let safe_cur = mapped_cur.min(total - 1);
    let target = mc.min(total);
    let mut picked = BTreeSet::new();
    picked.insert(0);
    picked.insert(safe_cur);
    picked.insert(total - 1);

    let mut distance = 1usize;
    while picked.len() < target && distance < total {
        let candidates = [
            safe_cur.checked_sub(distance),
            safe_cur.checked_add(distance),
            Some(distance),
            (total - 1).checked_sub(distance),
        ];
        for cand in candidates.into_iter().flatten() {
            if picked.len() >= target {
                break;
            }
            if cand < total {
                picked.insert(cand);
            }
        }
        distance += 1;
    }

    let sorted: Vec<usize> = picked.into_iter().collect();
    let mut out = Vec::with_capacity(sorted.len() + 2);
    for (pos, &idx) in sorted.iter().enumerate() {
        if pos > 0 {
            let prev_idx = sorted[pos - 1];
            if idx - prev_idx > 1 {
                let has_error = items[prev_idx + 1..idx]
                    .iter()
                    .any(|it| it.status == Some(StepStatus::Error));
                let ell_status = if has_error {
                    StepStatus::Error
                } else if idx.saturating_sub(1) < mapped_cur {
                    StepStatus::Finish
                } else {
                    StepStatus::Wait
                };
                out.push(DisplayStep {
                    item: StepItem::new("")
                        .icon(&crate::icons::ELLIPSIS)
                        .status(ell_status)
                        .disabled(true),
                    origin_index: None,
                    key_suffix: format!("ellipsis-{prev_idx}-{idx}"),
                });
            }
        }
        out.push(DisplayStep {
            item: items[idx].clone(),
            origin_index: Some(idx),
            key_suffix: format!("step-{idx}"),
        });
    }

    let active_pos = out.iter().position(|d| d.origin_index == Some(mapped_cur));
    (out, active_pos)
}
