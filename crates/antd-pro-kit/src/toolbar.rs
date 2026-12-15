//! Reusable enterprise [`ProToolbar`] and [`CrudToolbar`] composites built over
//! `SearchInput`, `Segmented`, `Select`, `CheckableTag`, `Dropdown`, `Button`, `Tag`, `Empty`,
//! `WidgetStore`, and lazy [`ProLocale`](crate::ProLocale).

use std::any::{Any, TypeId};
use std::marker::PhantomData;
use std::rc::Rc;

use antd_primitives::context::UiCtx;
use antd_primitives::primitives::{IconSource, Slot};
use antd_primitives::store::WidgetStore;
use antd_tokens::theme::DensityProfile;
use antd_tokens::types::{ComponentSize, Variant};
use antd_widgets::data_display::SegmentedOption;
use antd_widgets::data_entry::{SelectOption, read_uncontrolled_input};
use rune::{El, Tx, TxHandler};

use crate::toolbar_render::{ToolbarWidgetBinder, TypedToolbarBinder, render_pro_toolbar};

pub(crate) const RT_KEY: &str = "__pro_toolbar_rt";

pub(crate) type AnyTxCb = Rc<dyn Fn(&mut dyn Any, &mut Tx)>;
pub(crate) type AnyStrTxCb = Rc<dyn Fn(&mut dyn Any, &str, &mut Tx)>;
pub(crate) type AnyOptStrTxCb = Rc<dyn Fn(&mut dyn Any, Option<&str>, &mut Tx)>;
pub(crate) type AnyTagsCb = Rc<dyn Fn(&mut dyn Any, Vec<String>)>;
pub(crate) type AnyDensityTxCb = Rc<dyn Fn(&mut dyn Any, DensityProfile, &mut Tx)>;

/// Snapshot of uncontrolled [`ProToolbar`] state persisted in [`WidgetStore`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProToolbarSnapshot {
    pub search: String,
    pub view: Option<String>,
    pub filter: Option<String>,
    pub tags: Vec<String>,
    pub density: DensityProfile,
}

impl Default for ProToolbarSnapshot {
    fn default() -> Self {
        Self {
            search: String::new(),
            view: None,
            filter: None,
            tags: Vec::new(),
            density: DensityProfile::Standard,
        }
    }
}

/// View option displayed inside [`ProToolbar`]'s [`Segmented`] mode switcher.
#[derive(Clone)]
pub struct ProToolbarViewOption {
    pub value: String,
    pub label: Slot,
    pub icon: Option<IconSource>,
    pub tooltip: Option<String>,
    pub disabled: bool,
}

impl ProToolbarViewOption {
    pub fn new(value: impl Into<String>, label: impl Into<Slot>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            tooltip: None,
            disabled: false,
        }
    }

    pub fn icon_only(value: impl Into<String>, icon: impl Into<IconSource>) -> Self {
        Self {
            value: value.into(),
            label: Slot::text(""),
            icon: Some(icon.into()),
            tooltip: None,
            disabled: false,
        }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self { self.icon = Some(icon.into()); self }
    pub fn tooltip(mut self, tip: impl Into<String>) -> Self { self.tooltip = Some(tip.into()); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }

    pub(crate) fn into_segmented(self) -> SegmentedOption {
        let mut opt = SegmentedOption::new(self.value, self.label).disabled(self.disabled);
        if let Some(ic) = self.icon {
            opt = opt.icon(ic);
        }
        if let Some(tip) = self.tooltip {
            opt = opt.tooltip(tip);
        }
        opt
    }
}

/// Quick checkable filter tag inside [`ProToolbar`].
#[derive(Clone)]
pub struct ProToolbarTag {
    pub key: String,
    pub label: String,
    pub icon: Option<IconSource>,
    pub disabled: bool,
}

impl ProToolbarTag {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self { key: key.into(), label: label.into(), icon: None, disabled: false }
    }
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self { self.icon = Some(icon.into()); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
}

/// Action button rendered in the bulk-selection bar when `selected_count > 0`.
#[derive(Clone)]
pub struct ProBulkAction {
    pub key: String,
    pub label: String,
    pub icon: Option<IconSource>,
    pub danger: bool,
    pub disabled: bool,
    pub on_press: Option<TxHandler>,
}

impl ProBulkAction {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            danger: false,
            disabled: false,
            on_press: None,
        }
    }
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self { self.icon = Some(icon.into()); self }
    pub fn danger(mut self, danger: bool) -> Self { self.danger = danger; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_press = Some(TxHandler::new(f));
        self
    }
    pub fn on_press_handler(mut self, handler: TxHandler) -> Self {
        self.on_press = Some(handler);
        self
    }
}

pub struct ProToolbar {
    pub(crate) key: String,
    pub(crate) title: Option<Slot>,
    pub(crate) sub_title: Option<String>,
    pub(crate) total_count: Option<usize>,
    pub(crate) show_search: bool,
    pub(crate) search_value: Option<String>,
    pub(crate) default_search: String,
    pub(crate) search_placeholder: Option<String>,
    pub(crate) search_width: Option<f32>,
    pub(crate) search_enter_button: bool,
    pub(crate) view_options: Vec<ProToolbarViewOption>,
    pub(crate) active_view: Option<String>,
    pub(crate) default_view: Option<String>,
    pub(crate) filter_options: Vec<SelectOption>,
    pub(crate) filter_value: Option<Option<String>>,
    pub(crate) default_filter: Option<String>,
    pub(crate) filter_placeholder: Option<String>,
    pub(crate) filter_width: Option<f32>,
    pub(crate) filter_tags: Vec<ProToolbarTag>,
    pub(crate) selected_tags: Option<Vec<String>>,
    pub(crate) default_tags: Vec<String>,
    pub(crate) show_density: bool,
    pub(crate) density: Option<DensityProfile>,
    pub(crate) default_density: DensityProfile,
    pub(crate) show_columns: bool,
    pub(crate) columns_label: Option<String>,
    pub(crate) show_reload: bool,
    pub(crate) reload_label: Option<String>,
    pub(crate) loading: bool,
    pub(crate) show_reset: bool,
    pub(crate) reset_label: Option<String>,
    pub(crate) selected_count: usize,
    pub(crate) bulk_actions: Vec<ProBulkAction>,
    pub(crate) actions: Vec<El>,
    pub(crate) extra: Option<Slot>,
    pub(crate) empty: bool,
    pub(crate) empty_text: Option<String>,
    pub(crate) size: Option<ComponentSize>,
    pub(crate) variant: Variant,
    pub(crate) bordered: bool,
    pub(crate) compact_buttons: bool,
    pub(crate) binder: Option<Rc<dyn ToolbarWidgetBinder>>,
    pub(crate) on_search: Option<AnyStrTxCb>,
    pub(crate) on_search_change: Option<AnyStrTxCb>,
    pub(crate) on_view_change: Option<AnyStrTxCb>,
    pub(crate) on_filter_change: Option<AnyOptStrTxCb>,
    pub(crate) on_tags_change: Option<AnyTagsCb>,
    pub(crate) on_density_change: Option<AnyDensityTxCb>,
    pub(crate) on_columns_press: Option<AnyTxCb>,
    pub(crate) on_reload: Option<AnyTxCb>,
    pub(crate) on_reset: Option<AnyTxCb>,
    pub(crate) on_clear_selection: Option<AnyTxCb>,
}

impl ProToolbar {
    /// Creates a [`ProToolbar`] with an explicit stable key.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: None,
            sub_title: None,
            total_count: None,
            show_search: true,
            search_value: None,
            default_search: String::new(),
            search_placeholder: None,
            search_width: None,
            search_enter_button: false,
            view_options: Vec::new(),
            active_view: None,
            default_view: None,
            filter_options: Vec::new(),
            filter_value: None,
            default_filter: None,
            filter_placeholder: None,
            filter_width: None,
            filter_tags: Vec::new(),
            selected_tags: None,
            default_tags: Vec::new(),
            show_density: false,
            density: None,
            default_density: DensityProfile::Standard,
            show_columns: false,
            columns_label: None,
            show_reload: false,
            reload_label: None,
            loading: false,
            show_reset: false,
            reset_label: None,
            selected_count: 0,
            bulk_actions: Vec::new(),
            actions: Vec::new(),
            extra: None,
            empty: false,
            empty_text: None,
            size: None,
            variant: Variant::Outlined,
            bordered: false,
            compact_buttons: false,
            binder: None,
            on_search: None,
            on_search_change: None,
            on_view_change: None,
            on_filter_change: None,
            on_tags_change: None,
            on_density_change: None,
            on_columns_press: None,
            on_reload: None,
            on_reset: None,
            on_clear_selection: None,
        }
    }

    pub(crate) fn ensure_binder<S: 'static>(&mut self) {
        if let Some(existing) = &self.binder {
            assert_eq!(
                existing.state_type_id(),
                TypeId::of::<S>(),
                "ProToolbar callbacks must use a consistent application state type S"
            );
        } else {
            self.binder = Some(Rc::new(TypedToolbarBinder::<S>(PhantomData)));
        }
    }

    /// Binds uncontrolled toolbar controls to application state `S`.
    pub fn bind_state<S: 'static>(mut self) -> Self {
        self.ensure_binder::<S>();
        self
    }

    pub fn title(mut self, title: impl Into<Slot>) -> Self { self.title = Some(title.into()); self }
    pub fn sub_title(mut self, sub: impl Into<String>) -> Self { self.sub_title = Some(sub.into()); self }
    pub fn total_count(mut self, total: usize) -> Self { self.total_count = Some(total); self }
    pub fn show_search(mut self, show: bool) -> Self { self.show_search = show; self }
    pub fn search_value(mut self, value: impl Into<String>) -> Self { self.search_value = Some(value.into()); self }
    pub fn default_search(mut self, value: impl Into<String>) -> Self { self.default_search = value.into(); self }
    pub fn search_placeholder(mut self, ph: impl Into<String>) -> Self { self.search_placeholder = Some(ph.into()); self }
    pub fn search_width(mut self, w: f32) -> Self { self.search_width = Some(w.max(120.0)); self }
    pub fn search_enter_button(mut self, enabled: bool) -> Self { self.search_enter_button = enabled; self }
    pub fn view_options(mut self, opts: Vec<ProToolbarViewOption>) -> Self { self.view_options = opts; self }
    pub fn active_view(mut self, view: impl Into<String>) -> Self { self.active_view = Some(view.into()); self }
    pub fn default_view(mut self, view: impl Into<String>) -> Self { self.default_view = Some(view.into()); self }
    pub fn filter_options(mut self, opts: Vec<SelectOption>) -> Self { self.filter_options = opts; self }
    pub fn filter_value(mut self, val: Option<&str>) -> Self { self.filter_value = Some(val.map(str::to_owned)); self }
    pub fn default_filter(mut self, val: Option<&str>) -> Self { self.default_filter = val.map(str::to_owned); self }
    pub fn filter_placeholder(mut self, ph: impl Into<String>) -> Self { self.filter_placeholder = Some(ph.into()); self }
    pub fn filter_width(mut self, w: f32) -> Self { self.filter_width = Some(w.max(100.0)); self }
    pub fn filter_tags(mut self, tags: Vec<ProToolbarTag>) -> Self { self.filter_tags = tags; self }
    pub fn selected_tags(mut self, tags: Vec<String>) -> Self { self.selected_tags = Some(tags); self }
    pub fn default_tags(mut self, tags: Vec<String>) -> Self { self.default_tags = tags; self }
    pub fn show_density(mut self, show: bool) -> Self { self.show_density = show; self }
    pub fn density(mut self, profile: DensityProfile) -> Self { self.density = Some(profile); self }
    pub fn default_density(mut self, profile: DensityProfile) -> Self { self.default_density = profile; self }
    pub fn show_columns(mut self, show: bool) -> Self { self.show_columns = show; self }
    pub fn columns_label(mut self, lbl: impl Into<String>) -> Self { self.columns_label = Some(lbl.into()); self }
    pub fn show_reload(mut self, show: bool) -> Self { self.show_reload = show; self }
    pub fn reload_label(mut self, lbl: impl Into<String>) -> Self { self.reload_label = Some(lbl.into()); self }
    pub fn loading(mut self, loading: bool) -> Self { self.loading = loading; self }
    pub fn show_reset(mut self, show: bool) -> Self { self.show_reset = show; self }
    pub fn reset_label(mut self, lbl: impl Into<String>) -> Self { self.reset_label = Some(lbl.into()); self }
    pub fn selected_count(mut self, count: usize) -> Self { self.selected_count = count; self }
    pub fn bulk_action(mut self, action: ProBulkAction) -> Self { self.bulk_actions.push(action); self }
    pub fn bulk_actions(mut self, actions: Vec<ProBulkAction>) -> Self { self.bulk_actions.extend(actions); self }
    pub fn action(mut self, action: El) -> Self { self.actions.push(action); self }
    pub fn actions(mut self, actions: Vec<El>) -> Self { self.actions.extend(actions); self }
    pub fn extra(mut self, extra: impl Into<Slot>) -> Self { self.extra = Some(extra.into()); self }
    pub fn empty(mut self, empty: bool) -> Self { self.empty = empty; self }
    pub fn empty_text(mut self, txt: impl Into<String>) -> Self { self.empty_text = Some(txt.into()); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn bordered(mut self, bordered: bool) -> Self { self.bordered = bordered; self }
    pub fn compact_buttons(mut self, compact: bool) -> Self { self.compact_buttons = compact; self }

    pub fn on_search<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.ensure_binder::<S>();
        self.on_search = Some(Rc::new(move |any, q, tx| {
            f(any.downcast_mut::<S>().expect("ProToolbar state type mismatch"), q, tx);
        }));
        self
    }

    pub fn on_search_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.ensure_binder::<S>();
        self.on_search_change = Some(Rc::new(move |any, q, tx| {
            f(any.downcast_mut::<S>().expect("ProToolbar state type mismatch"), q, tx);
        }));
        self
    }

    pub fn on_view_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.ensure_binder::<S>();
        self.on_view_change = Some(Rc::new(move |any, v, tx| {
            f(any.downcast_mut::<S>().expect("ProToolbar state type mismatch"), v, tx);
        }));
        self
    }

    pub fn on_filter_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<&str>, &mut Tx) + 'static,
    ) -> Self {
        self.ensure_binder::<S>();
        self.on_filter_change = Some(Rc::new(move |any, v, tx| {
            f(any.downcast_mut::<S>().expect("ProToolbar state type mismatch"), v, tx);
        }));
        self
    }

    pub fn on_tags_change<S: 'static>(mut self, f: impl Fn(&mut S, Vec<String>) + 'static) -> Self {
        self.ensure_binder::<S>();
        self.on_tags_change = Some(Rc::new(move |any, tags| {
            f(any.downcast_mut::<S>().expect("ProToolbar state type mismatch"), tags);
        }));
        self
    }

    pub fn on_density_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, DensityProfile, &mut Tx) + 'static,
    ) -> Self {
        self.ensure_binder::<S>();
        self.on_density_change = Some(Rc::new(move |any, d, tx| {
            f(any.downcast_mut::<S>().expect("ProToolbar state type mismatch"), d, tx);
        }));
        self
    }

    pub fn on_columns_press<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.ensure_binder::<S>();
        self.on_columns_press = Some(Rc::new(move |any, tx| {
            f(any.downcast_mut::<S>().expect("ProToolbar state type mismatch"), tx);
        }));
        self
    }

    pub fn on_reload<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.ensure_binder::<S>();
        self.on_reload = Some(Rc::new(move |any, tx| {
            f(any.downcast_mut::<S>().expect("ProToolbar state type mismatch"), tx);
        }));
        self
    }

    pub fn on_reset<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.ensure_binder::<S>();
        self.on_reset = Some(Rc::new(move |any, tx| {
            f(any.downcast_mut::<S>().expect("ProToolbar state type mismatch"), tx);
        }));
        self
    }

    pub fn on_clear_selection<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.ensure_binder::<S>();
        self.on_clear_selection = Some(Rc::new(move |any, tx| {
            f(any.downcast_mut::<S>().expect("ProToolbar state type mismatch"), tx);
        }));
        self
    }

    /// Reads the current uncontrolled [`ProToolbarSnapshot`] from `store`.
    pub fn read_state(
        store: &WidgetStore,
        scope: &str,
        toolbar_key: &str,
    ) -> ProToolbarSnapshot {
        let nested = if scope.is_empty() {
            toolbar_key.to_owned()
        } else {
            format!("{}/{toolbar_key}", scope.trim_matches('/'))
        };
        let mut snap = store
            .get::<ProToolbarSnapshot>(&nested, RT_KEY)
            .unwrap_or_default();
        let search_txt = read_uncontrolled_input(store, &nested, &format!("{toolbar_key}/search"));
        if !search_txt.is_empty() {
            snap.search = search_txt;
        }
        snap
    }

    /// Builds the toolbar against the unified [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        render_pro_toolbar(self, cx)
    }
}
