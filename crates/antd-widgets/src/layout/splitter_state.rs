//! State, fraction computation, collapse logic, and `WidgetStore` helpers for `Splitter`.

use std::collections::HashMap;
use std::rc::Rc;

use rune::{StateAccess, Tx};
use rune_headless::Lens;

use super::splitter::{ShowCollapsibleIcon, SplitterLayout, SplitterPanel};
use crate::context::UiCtx;
use crate::store::WidgetStore;

pub(crate) type ResizeHandler = Rc<dyn Fn(StateAccess<'_>, Vec<f32>, &mut Tx)>;
pub(crate) type DoubleClickHandler = Rc<dyn Fn(StateAccess<'_>, usize, &mut Tx)>;

#[derive(Clone, Copy, Debug)]
pub(crate) struct SplitterRect(pub(crate) [f32; 4]);

#[derive(Clone, Debug)]
pub(crate) struct SplitterMultiState {
    pub(crate) sizes: Vec<f32>,
    pub(crate) collapsed_saved: HashMap<usize, f32>,
    pub(crate) dragging_bar: Option<usize>,
    pub(crate) drag_start_sizes: Option<Vec<f32>>,
    pub(crate) lazy_preview: Option<(usize, f32)>,
}

impl SplitterMultiState {
    pub(crate) fn with_sizes(sizes: Vec<f32>) -> Self {
        Self {
            sizes,
            collapsed_saved: HashMap::new(),
            dragging_bar: None,
            drag_start_sizes: None,
            lazy_preview: None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct BarCapability {
    pub(crate) resizable: bool,
    pub(crate) start_collapsible: bool,
    pub(crate) end_collapsible: bool,
    pub(crate) show_start_icon: ShowCollapsibleIcon,
    pub(crate) show_end_icon: ShowCollapsibleIcon,
}

pub(crate) struct SplitterRenderSpec {
    pub(crate) key: String,
    pub(crate) legacy_two_pane: bool,
    pub(crate) layout: SplitterLayout,
    pub(crate) lazy: bool,
    pub(crate) collapsible_motion: bool,
    pub(crate) destroy_on_hidden: bool,
    pub(crate) bar_size: f32,
    pub(crate) trigger_size: f32,
    pub(crate) draggable_size: f32,
    pub(crate) ratio_lens: Option<Lens<f32>>,
    pub(crate) on_resize: Option<ResizeHandler>,
    pub(crate) on_dragger_double_click: Option<DoubleClickHandler>,
    pub(crate) panels: Vec<SplitterPanel>,
}

pub(crate) fn clear_state(cx: &UiCtx, key: &str) {
    cx.store().remove::<SplitterMultiState>(cx.scope(), key);
}

pub(crate) fn default_fractions(panels: &[SplitterPanel]) -> Vec<f32> {
    if panels.is_empty() {
        return Vec::new();
    }
    let mut fixed_sum = 0.0f32;
    let mut auto_count = 0usize;
    for p in panels {
        if let Some(s) = p.default_size.or(p.size) {
            fixed_sum += s.clamp(0.0, 1.0);
        } else {
            auto_count += 1;
        }
    }
    let auto_share = if auto_count > 0 {
        ((1.0 - fixed_sum).max(0.0)) / (auto_count as f32)
    } else {
        0.0
    };
    let mut raw: Vec<f32> = panels
        .iter()
        .map(|p| p.default_size.or(p.size).unwrap_or(auto_share).max(0.0))
        .collect();
    let total: f32 = raw.iter().sum();
    if total > 1e-4 {
        for v in &mut raw {
            *v /= total;
        }
    } else {
        let eq = 1.0 / (panels.len() as f32);
        raw.fill(eq);
    }
    raw
}

pub(crate) fn controlled_fractions(panels: &[SplitterPanel]) -> Option<Vec<f32>> {
    if panels.iter().all(|p| p.size.is_none()) {
        return None;
    }
    let mut fixed_sum = 0.0f32;
    let mut auto_count = 0usize;
    for p in panels {
        if let Some(s) = p.size {
            fixed_sum += s.clamp(0.0, 1.0);
        } else {
            auto_count += 1;
        }
    }
    let auto_share = if auto_count > 0 {
        ((1.0 - fixed_sum).max(0.0)) / (auto_count as f32)
    } else {
        0.0
    };
    let mut raw: Vec<f32> = panels
        .iter()
        .map(|p| p.size.unwrap_or(auto_share).clamp(0.0, 1.0))
        .collect();
    let total: f32 = raw.iter().sum();
    if total > 1e-4 && (total - 1.0).abs() > 1e-3 {
        for v in &mut raw {
            *v /= total;
        }
    }
    Some(raw)
}

fn merge_show_icon(
    prev_on: bool,
    prev_mode: ShowCollapsibleIcon,
    next_on: bool,
    next_mode: ShowCollapsibleIcon,
) -> ShowCollapsibleIcon {
    if prev_on && next_on {
        if prev_mode == ShowCollapsibleIcon::Always || next_mode == ShowCollapsibleIcon::Always {
            return ShowCollapsibleIcon::Always;
        }
        if prev_mode == ShowCollapsibleIcon::Auto || next_mode == ShowCollapsibleIcon::Auto {
            return ShowCollapsibleIcon::Auto;
        }
        return ShowCollapsibleIcon::Never;
    }
    if prev_on {
        prev_mode
    } else if next_on {
        next_mode
    } else {
        ShowCollapsibleIcon::Never
    }
}

pub(crate) fn bar_capabilities(panels: &[SplitterPanel], sizes: &[f32]) -> Vec<BarCapability> {
    let mut out = Vec::with_capacity(panels.len().saturating_sub(1));
    for i in 0..panels.len().saturating_sub(1) {
        let pa = &panels[i];
        let pb = &panels[i + 1];
        let sa = sizes[i];
        let sb = sizes[i + 1];
        let resizable = pa.resizable
            && pb.resizable
            && (sa > 1e-4 || pa.min <= 0.0)
            && (sb > 1e-4 || pb.min <= 0.0);

        let prev_end_col = pa.collapsible.end && sa > 1e-4;
        let next_start_exp = pb.collapsible.start && sb <= 1e-4 && sa > 1e-4;
        let start_collapsible = prev_end_col || next_start_exp;

        let next_start_col = pb.collapsible.start && sb > 1e-4;
        let prev_end_exp = pa.collapsible.end && sa <= 1e-4 && sb > 1e-4;
        let end_collapsible = next_start_col || prev_end_exp;

        let show_start_icon = merge_show_icon(
            prev_end_col,
            pa.collapsible.show_icon,
            next_start_exp,
            pb.collapsible.show_icon,
        );
        let show_end_icon = merge_show_icon(
            next_start_col,
            pb.collapsible.show_icon,
            prev_end_exp,
            pa.collapsible.show_icon,
        );

        out.push(BarCapability {
            resizable,
            start_collapsible,
            end_collapsible,
            show_start_icon,
            show_end_icon,
        });
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_collapse(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    bar_idx: usize,
    is_start: bool,
    mins: &[f32],
    maxs: &[f32],
    fallback_sizes: &[f32],
) -> Vec<f32> {
    store
        .update(
            scope,
            key,
            || SplitterMultiState::with_sizes(fallback_sizes.to_vec()),
            |entry| {
                if entry.sizes.len() != fallback_sizes.len() {
                    entry.sizes = fallback_sizes.to_vec();
                }
                let mut sizes = fallback_sizes.to_vec();
                let cur_idx = if is_start { bar_idx } else { bar_idx + 1 };
                let tgt_idx = if is_start { bar_idx + 1 } else { bar_idx };
                let cur_sz = sizes[cur_idx];
                let tgt_sz = sizes[tgt_idx];

                if cur_sz > 1e-4 && tgt_sz > 1e-4 {
                    sizes[cur_idx] = 0.0;
                    sizes[tgt_idx] = tgt_sz + cur_sz;
                    entry.collapsed_saved.insert(bar_idx, cur_sz);
                } else {
                    let total = cur_sz + tgt_sz;
                    let cur_min = mins[cur_idx];
                    let cur_max = maxs[cur_idx].min(total);
                    let tgt_min = mins[tgt_idx];
                    let tgt_max = maxs[tgt_idx].min(total);

                    let lim_start = cur_min.max(total - tgt_max);
                    let lim_end = cur_max.min(total - tgt_min);
                    let half_off = if tgt_min > 1e-4 {
                        tgt_min
                    } else {
                        ((lim_end - lim_start) * 0.5).max(0.0)
                    };

                    let cached = entry.collapsed_saved.get(&bar_idx).copied();
                    if let Some(tgt_cached) = cached {
                        let cur_cached = total - tgt_cached;
                        if tgt_cached > 1e-4
                            && tgt_cached <= tgt_max + 1e-4
                            && tgt_cached >= tgt_min - 1e-4
                            && cur_cached <= cur_max + 1e-4
                            && cur_cached >= cur_min - 1e-4
                        {
                            sizes[tgt_idx] = tgt_cached;
                            sizes[cur_idx] = cur_cached;
                        } else {
                            sizes[cur_idx] = (sizes[cur_idx] - half_off).clamp(0.0, total);
                            sizes[tgt_idx] = (sizes[tgt_idx] + half_off).clamp(0.0, total);
                        }
                    } else {
                        sizes[cur_idx] = (sizes[cur_idx] - half_off).clamp(0.0, total);
                        sizes[tgt_idx] = (sizes[tgt_idx] + half_off).clamp(0.0, total);
                    }
                }
                entry.sizes = sizes;
            },
        )
        .sizes
}
