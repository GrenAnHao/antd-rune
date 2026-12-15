//! Shared types, `WidgetStore` state, semantic parts, and 1:1 math helpers for `Slider`.

use std::rc::Rc;

use rune::{Color, Tx};

use crate::primitives::PartModifiers;

pub(crate) const HANDLE_SZ: f32 = 14.0;
pub(crate) const HANDLE_R: f32 = HANDLE_SZ * 0.5;
pub(crate) const DOT_SZ: f32 = 8.0;
pub(crate) const DOT_INSET: f32 = HANDLE_R - DOT_SZ * 0.5;

/// Stabilized semantic sub-parts for `Slider`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SliderPart {
    Root,
    Rail,
    Track,
    Tracks,
    Handle,
    Tooltip,
    Marks,
}

#[derive(Clone, Copy)]
pub(crate) struct SliderRect(pub(crate) [f32; 4]);

#[derive(Clone, Default)]
pub(crate) struct SliderUiState {
    pub(crate) values: Option<Vec<f32>>,
    pub(crate) active: usize,
    pub(crate) drag_snapshot: Option<Vec<f32>>,
    pub(crate) drag_base: Option<Vec<f32>>,
    pub(crate) drag_added: bool,
}

pub(crate) struct SliderMark {
    pub(crate) value: f32,
    pub(crate) label: String,
    pub(crate) color: Option<Color>,
    pub(crate) strong: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TooltipMode {
    Hover,
    Always,
    Hidden,
}

#[derive(Clone)]
pub(crate) enum TipFormat {
    Default,
    Hidden,
    Custom(Rc<dyn Fn(f32) -> String>),
}

pub(crate) type MultiEmit = Rc<dyn Fn(rune::StateAccess<'_>, Vec<f32>, &mut Tx)>;

pub(crate) struct SliderRenderSpec {
    pub(crate) key: String,
    pub(crate) min: f32,
    pub(crate) max: f32,
    pub(crate) step: f32,
    pub(crate) width: Option<f32>,
    pub(crate) height: Option<f32>,
    pub(crate) disabled: bool,
    pub(crate) disabled_handles: Vec<bool>,
    pub(crate) included: bool,
    pub(crate) reverse: bool,
    pub(crate) vertical: bool,
    pub(crate) dots: bool,
    pub(crate) marks_only: bool,
    pub(crate) draggable_track: bool,
    pub(crate) editable: bool,
    pub(crate) min_count: usize,
    pub(crate) max_count: Option<usize>,
    pub(crate) single_handle_key: bool,
    pub(crate) tooltip_mode: TooltipMode,
    pub(crate) tip_format: TipFormat,
    pub(crate) marks: Vec<SliderMark>,
    pub(crate) parts: PartModifiers<SliderPart>,
}

impl SliderRenderSpec {
    pub(crate) fn is_handle_disabled(&self, idx: usize) -> bool {
        self.disabled || self.disabled_handles.get(idx).copied().unwrap_or(false)
    }

    pub(crate) fn tooltip_visible(&self) -> bool {
        self.tooltip_mode != TooltipMode::Hidden && !matches!(self.tip_format, TipFormat::Hidden)
    }
}

pub(crate) fn format_slider_value(v: f32, step: f32, fmt: &TipFormat) -> String {
    if let TipFormat::Custom(f) = fmt {
        return f(v);
    }
    if step >= 1.0 || (v - v.round()).abs() < 1e-3 {
        format!("{:.0}", v.round())
    } else if step >= 0.1 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

pub(crate) fn value_to_axis(v: f32, min_v: f32, max_v: f32, reverse: bool, vertical: bool) -> f32 {
    let norm = ((v - min_v) / (max_v - min_v).max(1e-6)).clamp(0.0, 1.0);
    if vertical {
        if reverse { norm } else { 1.0 - norm }
    } else if reverse {
        1.0 - norm
    } else {
        norm
    }
}

pub(crate) fn snap_value(
    raw: f32,
    min_v: f32,
    max_v: f32,
    step: f32,
    marks_only: bool,
    mark_vals: &[f32],
) -> f32 {
    if marks_only && !mark_vals.is_empty() {
        return mark_vals
            .iter()
            .copied()
            .min_by(|a, b| (a - raw).abs().total_cmp(&(b - raw).abs()))
            .unwrap_or(min_v)
            .clamp(min_v, max_v);
    }
    (((raw - min_v) / step).round() * step + min_v).clamp(min_v, max_v)
}

pub(crate) fn pixel_to_value(
    local_pos: f32,
    usable: f32,
    min_v: f32,
    max_v: f32,
    step: f32,
    marks_only: bool,
    mark_vals: &[f32],
    reverse: bool,
    vertical: bool,
) -> f32 {
    let axis = ((local_pos - HANDLE_R) / usable.max(1.0)).clamp(0.0, 1.0);
    let norm = if vertical {
        if reverse { axis } else { 1.0 - axis }
    } else if reverse {
        1.0 - axis
    } else {
        axis
    };
    let raw = min_v + norm * (max_v - min_v).max(1e-6);
    snap_value(raw, min_v, max_v, step, marks_only, mark_vals)
}

pub(crate) fn step_in_marks(
    cur: f32,
    delta: isize,
    min_v: f32,
    max_v: f32,
    step: f32,
    marks_only: bool,
    marks: &[f32],
) -> f32 {
    if marks_only && !marks.is_empty() {
        let mut sorted = marks.to_vec();
        sorted.sort_by(f32::total_cmp);
        sorted.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        let idx = sorted
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| (*a - cur).abs().total_cmp(&(*b - cur).abs()))
            .map_or(0, |(i, _)| i);
        let next = (idx as isize + delta).clamp(0, sorted.len().saturating_sub(1) as isize) as usize;
        return sorted[next].clamp(min_v, max_v);
    }
    (cur + (delta as f32) * step).clamp(min_v, max_v)
}

pub(crate) fn insert_sorted_with_active(base: &[f32], val: f32) -> (Vec<f32>, usize) {
    let mut out = base.to_vec();
    let pos = out.iter().position(|&x| val < x).unwrap_or(out.len());
    out.insert(pos, val);
    (out, pos)
}
