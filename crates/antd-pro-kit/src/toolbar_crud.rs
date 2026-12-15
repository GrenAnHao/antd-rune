//! Opinionated CRUD management toolbar preset ([`CrudToolbar`]) wrapping [`ProToolbar`].

use antd_primitives::context::UiCtx;
use antd_primitives::primitives::{IconSource, Slot};
use antd_tokens::theme::DensityProfile;
use antd_tokens::types::{ComponentSize, Variant};
use antd_widgets::data_entry::SelectOption;
use antd_widgets::general::Button;
use antd_widgets::icons;
use rune::{El, Tx, TxHandler};

use crate::locale::ProLocale;
use crate::toolbar::{ProBulkAction, ProToolbar, ProToolbarTag, ProToolbarViewOption};

/// Opinionated CRUD management toolbar preset built on [`ProToolbar`] with localized
/// primary Create action, filter/search controls, density/reload/reset utilities, and
/// bulk delete/export actions.
pub struct CrudToolbar {
    inner: ProToolbar,
    show_create: bool,
    create_text: Option<String>,
    create_icon: Option<IconSource>,
    create_handler: Option<TxHandler>,
    bulk_delete_handler: Option<TxHandler>,
    bulk_delete_text: Option<String>,
    bulk_export_handler: Option<TxHandler>,
    bulk_export_text: Option<String>,
    size: Option<ComponentSize>,
    toolbar_key: String,
}

impl CrudToolbar {
    /// Creates a [`CrudToolbar`] with search, density, reload, reset, and Create button enabled.
    pub fn new(key: impl Into<String>) -> Self {
        let k = key.into();
        let inner = ProToolbar::new(k.clone())
            .show_search(true)
            .show_density(true)
            .show_reload(true)
            .show_reset(true);
        Self {
            inner,
            show_create: true,
            create_text: None,
            create_icon: Some(IconSource::from(&icons::PLUS)),
            create_handler: None,
            bulk_delete_handler: None,
            bulk_delete_text: None,
            bulk_export_handler: None,
            bulk_export_text: None,
            size: None,
            toolbar_key: k,
        }
    }

    pub fn bind_state<S: 'static>(mut self) -> Self { self.inner = self.inner.bind_state::<S>(); self }
    pub fn title(mut self, title: impl Into<Slot>) -> Self { self.inner = self.inner.title(title); self }
    pub fn sub_title(mut self, sub: impl Into<String>) -> Self { self.inner = self.inner.sub_title(sub); self }
    pub fn total_count(mut self, total: usize) -> Self { self.inner = self.inner.total_count(total); self }
    pub fn show_create(mut self, show: bool) -> Self { self.show_create = show; self }
    pub fn create_text(mut self, txt: impl Into<String>) -> Self { self.create_text = Some(txt.into()); self }
    pub fn create_icon(mut self, icon: impl Into<IconSource>) -> Self { self.create_icon = Some(icon.into()); self }
    pub fn on_create<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.inner.ensure_binder::<S>();
        self.create_handler = Some(TxHandler::new(f));
        self
    }

    pub fn show_search(mut self, show: bool) -> Self { self.inner = self.inner.show_search(show); self }
    pub fn search_value(mut self, v: impl Into<String>) -> Self { self.inner = self.inner.search_value(v); self }
    pub fn default_search(mut self, v: impl Into<String>) -> Self { self.inner = self.inner.default_search(v); self }
    pub fn search_placeholder(mut self, ph: impl Into<String>) -> Self { self.inner = self.inner.search_placeholder(ph); self }
    pub fn on_search<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self { self.inner = self.inner.on_search(f); self }
    pub fn on_search_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self { self.inner = self.inner.on_search_change(f); self }

    pub fn view_options(mut self, opts: Vec<ProToolbarViewOption>) -> Self { self.inner = self.inner.view_options(opts); self }
    pub fn active_view(mut self, v: impl Into<String>) -> Self { self.inner = self.inner.active_view(v); self }
    pub fn on_view_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self { self.inner = self.inner.on_view_change(f); self }

    pub fn filter_options(mut self, opts: Vec<SelectOption>) -> Self { self.inner = self.inner.filter_options(opts); self }
    pub fn filter_value(mut self, v: Option<&str>) -> Self { self.inner = self.inner.filter_value(v); self }
    pub fn filter_placeholder(mut self, ph: impl Into<String>) -> Self { self.inner = self.inner.filter_placeholder(ph); self }
    pub fn on_filter_change<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>, &mut Tx) + 'static) -> Self { self.inner = self.inner.on_filter_change(f); self }

    pub fn filter_tags(mut self, tags: Vec<ProToolbarTag>) -> Self { self.inner = self.inner.filter_tags(tags); self }
    pub fn selected_tags(mut self, tags: Vec<String>) -> Self { self.inner = self.inner.selected_tags(tags); self }
    pub fn on_tags_change<S: 'static>(mut self, f: impl Fn(&mut S, Vec<String>) + 'static) -> Self { self.inner = self.inner.on_tags_change(f); self }

    pub fn show_density(mut self, show: bool) -> Self { self.inner = self.inner.show_density(show); self }
    pub fn density(mut self, d: DensityProfile) -> Self { self.inner = self.inner.density(d); self }
    pub fn on_density_change<S: 'static>(mut self, f: impl Fn(&mut S, DensityProfile, &mut Tx) + 'static) -> Self { self.inner = self.inner.on_density_change(f); self }

    pub fn show_columns(mut self, show: bool) -> Self { self.inner = self.inner.show_columns(show); self }
    pub fn on_columns_press<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self { self.inner = self.inner.on_columns_press(f); self }

    pub fn show_reload(mut self, show: bool) -> Self { self.inner = self.inner.show_reload(show); self }
    pub fn loading(mut self, loading: bool) -> Self { self.inner = self.inner.loading(loading); self }
    pub fn on_reload<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self { self.inner = self.inner.on_reload(f); self }

    pub fn show_reset(mut self, show: bool) -> Self { self.inner = self.inner.show_reset(show); self }
    pub fn on_reset<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self { self.inner = self.inner.on_reset(f); self }

    pub fn selected_count(mut self, count: usize) -> Self { self.inner = self.inner.selected_count(count); self }
    pub fn on_clear_selection<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self { self.inner = self.inner.on_clear_selection(f); self }

    pub fn bulk_delete_text(mut self, txt: impl Into<String>) -> Self { self.bulk_delete_text = Some(txt.into()); self }
    pub fn on_bulk_delete<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.inner.ensure_binder::<S>();
        self.bulk_delete_handler = Some(TxHandler::new(f));
        self
    }

    pub fn bulk_export_text(mut self, txt: impl Into<String>) -> Self { self.bulk_export_text = Some(txt.into()); self }
    pub fn on_bulk_export<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.inner.ensure_binder::<S>();
        self.bulk_export_handler = Some(TxHandler::new(f));
        self
    }

    pub fn bulk_action(mut self, action: ProBulkAction) -> Self { self.inner = self.inner.bulk_action(action); self }
    pub fn action(mut self, action: El) -> Self { self.inner = self.inner.action(action); self }
    pub fn extra(mut self, extra: impl Into<Slot>) -> Self { self.inner = self.inner.extra(extra); self }
    pub fn empty(mut self, empty: bool) -> Self { self.inner = self.inner.empty(empty); self }
    pub fn empty_text(mut self, txt: impl Into<String>) -> Self { self.inner = self.inner.empty_text(txt); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self.inner = self.inner.size(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.inner = self.inner.variant(variant); self }
    pub fn bordered(mut self, bordered: bool) -> Self { self.inner = self.inner.bordered(bordered); self }
    pub fn compact_buttons(mut self, compact: bool) -> Self { self.inner = self.inner.compact_buttons(compact); self }

    /// Builds the CRUD toolbar against the unified [`UiCtx`].
    pub fn build(mut self, cx: &UiCtx) -> El {
        let loc = cx.locale_ext::<ProLocale>();
        let size = self.size.unwrap_or(cx.theme().component_size);

        if self.show_create {
            let lbl = self
                .create_text
                .unwrap_or_else(|| loc.crud.create_action.clone());
            let mut create_btn = Button::new(lbl)
                .key(format!("{}/create", self.toolbar_key))
                .primary()
                .size(size);
            if let Some(ic) = self.create_icon {
                create_btn = create_btn.icon(ic);
            }
            if let Some(h) = self.create_handler {
                create_btn = create_btn.on_press_handler(h);
            }
            let built_btn = create_btn.build(&cx.with_scope(&self.toolbar_key));
            self.inner.actions.insert(0, built_btn);
        }

        if let Some(h) = self.bulk_export_handler {
            let lbl = self
                .bulk_export_text
                .unwrap_or_else(|| loc.toolbar.bulk_export.clone());
            self.inner = self.inner.bulk_action(
                ProBulkAction::new("export", lbl)
                    .icon(&icons::DOWNLOAD)
                    .on_press_handler(h),
            );
        }

        if let Some(h) = self.bulk_delete_handler {
            let lbl = self
                .bulk_delete_text
                .unwrap_or_else(|| loc.toolbar.bulk_delete.clone());
            self.inner = self.inner.bulk_action(
                ProBulkAction::new("delete", lbl)
                    .icon(&icons::DELETE)
                    .danger(true)
                    .on_press_handler(h),
            );
        }

        self.inner.build(cx)
    }
}
