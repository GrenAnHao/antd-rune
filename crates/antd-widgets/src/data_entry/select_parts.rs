//! Shared types, sub-part contracts, filter/sort/tokenization helpers, and store state
//! for [`Select`](super::Select).

use std::cmp::Ordering;
use std::rc::Rc;

use rune::{El, StateAccess, Tx, TxHandler};

use crate::context::UiCtx;

#[derive(Clone, Debug, Default)]
pub(crate) struct SelectUiState {
    pub(crate) open: bool,
    pub(crate) selected: Option<Vec<String>>,
    pub(crate) active_idx: Option<usize>,
    pub(crate) query: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SelectMode {
    #[default]
    Single,
    Multiple,
    Tags,
}

/// Option entry for [`Select`](super::Select) with optional group, tooltip title, and
/// arbitrary searchable metadata fields (used by `option_filter_props` and `option_render`).
#[derive(Clone)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
    pub group: Option<String>,
    pub title: Option<String>,
    pub data: Vec<(String, String)>,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            group: None,
            title: None,
            data: Vec::new(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Attaches a custom metadata field (e.g. `"emoji"`, `"desc"`, `"code"`) accessible via
    /// [`Self::get_field`] in `option_render`, `label_render`, and `option_filter_props`.
    pub fn field(mut self, key: impl Into<String>, val: impl Into<String>) -> Self {
        let key = key.into();
        let val = val.into();
        if let Some((_, slot)) = self.data.iter_mut().find(|(k, _)| k == &key) {
            *slot = val;
        } else {
            self.data.push((key, val));
        }
        self
    }

    /// Looks up a built-in (`"value"`, `"label"`, `"title"`, `"group"`) or custom field.
    pub fn get_field(&self, field: &str) -> Option<&str> {
        match field {
            "value" => Some(self.value.as_str()),
            "label" => Some(self.label.as_str()),
            "title" => self.title.as_deref(),
            "group" => self.group.as_deref(),
            other => self
                .data
                .iter()
                .find(|(k, _)| k == other)
                .map(|(_, v)| v.as_str()),
        }
    }
}

/// Value + label pair emitted when `label_in_value(true)` is enabled on [`Select`](super::Select).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectLabeledValue {
    pub value: String,
    pub label: String,
}

impl SelectLabeledValue {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

/// Strategy for collapsing overflowing selection tags in `Multiple` / `Tags` mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MaxTagCount {
    Count(usize),
    Responsive,
}

impl From<usize> for MaxTagCount {
    fn from(count: usize) -> Self {
        Self::Count(count)
    }
}

/// Props passed to a custom [`Select`](super::Select) `tag_render` builder.
#[derive(Clone)]
pub struct SelectTagProps {
    pub label: String,
    pub value: String,
    pub disabled: bool,
    pub closable: bool,
    pub on_close: TxHandler,
}

/// Customizable sub-parts of [`Select`](super::Select) exposed via [`PartModifiers`](crate::primitives::PartModifiers).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SelectPart {
    Root,
    Trigger,
    Prefix,
    Suffix,
    ClearButton,
    Tag,
    Popup,
    SearchInput,
    OptionRow,
    GroupHeader,
    Empty,
}

pub type SelectOptionRender = Rc<dyn Fn(&UiCtx, &SelectOption) -> El>;
pub type SelectLabelRender = Rc<dyn Fn(&UiCtx, Option<&SelectOption>, &str) -> El>;
pub type SelectTagRender = Rc<dyn Fn(&UiCtx, SelectTagProps) -> El>;
pub type SelectPopupRender = Rc<dyn Fn(&UiCtx, El) -> El>;
pub type SelectMaxTagPlaceholder = Rc<dyn Fn(&UiCtx, &[SelectOption]) -> El>;
pub type SelectFilterFn = Rc<dyn Fn(&str, &SelectOption) -> bool>;
pub type SelectFilterSortFn = Rc<dyn Fn(&SelectOption, &SelectOption) -> Ordering>;
pub type SelectTokenizerFn = Rc<dyn Fn(&str) -> Vec<String>>;
pub type SelectLabeledHandler = Rc<dyn Fn(StateAccess<'_>, SelectLabeledValue, &mut Tx)>;
pub type SelectValuesHandler = Rc<dyn Fn(StateAccess<'_>, Vec<String>, &mut Tx)>;

#[derive(Clone)]
pub(crate) enum SelectPopupRow {
    Group(String),
    Option { idx: usize, opt: SelectOption },
}

pub(crate) fn step_enabled(enabled: &[usize], cur: Option<usize>, delta: isize) -> Option<usize> {
    if enabled.is_empty() {
        return None;
    }
    let pos = cur.and_then(|c| enabled.iter().position(|&i| i == c));
    let next_pos = match pos {
        Some(p) => (p as isize + delta).rem_euclid(enabled.len() as isize) as usize,
        None if delta >= 0 => 0,
        None => enabled.len() - 1,
    };
    Some(enabled[next_pos])
}

fn option_matches_fields(needle: &str, opt: &SelectOption, props: &[String]) -> bool {
    if needle.is_empty() {
        return true;
    }
    let lower = needle.to_ascii_lowercase();
    if props.is_empty() {
        return opt.label.to_ascii_lowercase().contains(&lower)
            || opt.value.to_ascii_lowercase().contains(&lower);
    }
    props.iter().any(|prop| {
        opt.get_field(prop)
            .is_some_and(|text| text.to_ascii_lowercase().contains(&lower))
    })
}

pub(crate) fn filter_and_sort_options(
    options: &[SelectOption],
    cur_selected: &[String],
    raw_search: &str,
    mode: SelectMode,
    hide_selected: bool,
    filter_enabled: bool,
    filter_fn: Option<&SelectFilterFn>,
    filter_props: &[String],
    filter_sort: Option<&SelectFilterSortFn>,
) -> Vec<SelectOption> {
    let mut filtered: Vec<SelectOption> = options
        .iter()
        .filter(|o| {
            if hide_selected && cur_selected.iter().any(|s| s == &o.value) {
                return false;
            }
            if !filter_enabled || raw_search.is_empty() {
                return true;
            }
            if let Some(custom) = filter_fn {
                custom(raw_search, o)
            } else {
                option_matches_fields(raw_search, o, filter_props)
            }
        })
        .cloned()
        .collect();

    if let Some(sorter) = filter_sort {
        filtered.sort_by(|a, b| sorter(a, b));
    }

    if mode == SelectMode::Tags
        && !raw_search.is_empty()
        && !filtered
            .iter()
            .any(|o| o.value.eq_ignore_ascii_case(raw_search) || o.label.eq_ignore_ascii_case(raw_search))
    {
        filtered.insert(0, SelectOption::new(raw_search, raw_search));
    }

    filtered
}

pub(crate) fn build_popup_rows(filtered: Vec<SelectOption>) -> Vec<SelectPopupRow> {
    let mut rows = Vec::with_capacity(filtered.len());
    let mut last_group: Option<String> = None;
    for (idx, opt) in filtered.into_iter().enumerate() {
        if let Some(grp) = &opt.group
            && last_group.as_deref() != Some(grp.as_str())
        {
            last_group = Some(grp.clone());
            rows.push(SelectPopupRow::Group(grp.clone()));
        }
        rows.push(SelectPopupRow::Option { idx, opt });
    }
    rows
}

/// Splits typed/pasted text into clean unique tokens using custom `tokenizer` or `separators`.
pub(crate) fn split_tokens(
    raw: &str,
    separators: &[String],
    tokenizer: Option<&SelectTokenizerFn>,
) -> Vec<String> {
    let raw_tokens = if let Some(tok) = tokenizer {
        tok(raw)
    } else if separators.is_empty() {
        vec![raw.trim().to_owned()]
    } else {
        let mut parts = vec![raw.to_owned()];
        for sep in separators {
            if sep.is_empty() {
                continue;
            }
            let mut next = Vec::new();
            for piece in parts {
                for chunk in piece.split(sep.as_str()) {
                    next.push(chunk.to_owned());
                }
            }
            parts = next;
        }
        parts
    };
    let mut out = Vec::new();
    for item in raw_tokens {
        let trimmed = item.trim();
        if !trimmed.is_empty() && !out.iter().any(|existing: &String| existing == trimmed) {
            out.push(trimmed.to_owned());
        }
    }
    out
}

pub(crate) fn contains_any_separator(text: &str, separators: &[String]) -> bool {
    separators
        .iter()
        .any(|sep| !sep.is_empty() && text.contains(sep.as_str()))
}

pub(crate) fn compute_responsive_visible_count(
    avail_w: f32,
    tag_labels: &[String],
    font_size: f32,
) -> usize {
    if tag_labels.is_empty() {
        return 0;
    }
    let est_widths: Vec<f32> = tag_labels
        .iter()
        .map(|lbl| (lbl.chars().count().max(1) as f32) * (font_size * 0.56) + 28.0)
        .collect();
    let total: f32 = est_widths.iter().sum::<f32>() + (est_widths.len().saturating_sub(1) as f32) * 4.0;
    if total <= avail_w {
        return tag_labels.len();
    }
    let budget = (avail_w - 52.0).max(0.0);
    let mut used = 0.0_f32;
    let mut visible = 0usize;
    for (i, &w) in est_widths.iter().enumerate() {
        let gap = if i > 0 { 4.0 } else { 0.0 };
        if used + gap + w <= budget {
            used += gap + w;
            visible += 1;
        } else {
            break;
        }
    }
    visible
}
