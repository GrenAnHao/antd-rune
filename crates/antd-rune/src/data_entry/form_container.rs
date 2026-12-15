//! Ant Design `Form` container cascading `FieldScope`, layout configuration,
//! scroll viewport binding, and `PartModifiers<FormPart>` (`Data Entry`).

use rune::{El, ScrollSpec, Tx, col, row};

use super::form::{
    FORM_INHERITED_CTX_KEY, FormInheritedCfg, FormItem, FormLabelAlign, FormLayout, RequiredMark,
};
use super::form_validation::{
    FormModel, FormScrollOptions, bind_form_viewport, scroll_form_to_field, submit_form_and_scroll,
};
use crate::context::{FieldScope, UiCtx};
use crate::primitives::PartModifiers;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

/// Semantic sub-parts of [`Form`] customizable via [`PartModifiers<FormPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FormPart {
    Root,
}

enum FormEntry {
    Element(El),
    Render(Box<dyn FnOnce(&UiCtx) -> El>),
    Item(FormItem),
}

/// Container grouping `FormItem`s under a shared `FormLayout`, cascading `FieldScope`,
/// layout options, scroll viewport tracking, and `PartModifiers<FormPart>`.
pub struct Form {
    key: Option<String>,
    layout: FormLayout,
    required_mark: RequiredMark,
    colon: bool,
    label_align: FormLabelAlign,
    label_wrap: bool,
    label_width: f32,
    disabled: bool,
    size: Option<ComponentSize>,
    gap: Option<f32>,
    max_width: Option<f32>,
    scroll_height: Option<f32>,
    scroll_to_first_error: bool,
    scroll_options: FormScrollOptions,
    entries: Vec<FormEntry>,
    parts: PartModifiers<FormPart>,
}

impl Form {
    pub fn new() -> Self {
        Self {
            key: None,
            layout: FormLayout::Vertical,
            required_mark: RequiredMark::Default,
            colon: true,
            label_align: FormLabelAlign::End,
            label_wrap: false,
            label_width: 110.0,
            disabled: false,
            size: None,
            gap: None,
            max_width: None,
            scroll_height: None,
            scroll_to_first_error: false,
            scroll_options: FormScrollOptions::default(),
            entries: Vec::new(),
            parts: PartModifiers::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }
    pub fn layout(mut self, layout: FormLayout) -> Self {
        self.layout = layout;
        self
    }
    pub fn required_mark(mut self, mark: RequiredMark) -> Self {
        self.required_mark = mark;
        self
    }
    pub fn colon(mut self, colon: bool) -> Self {
        self.colon = colon;
        self
    }
    pub fn label_align(mut self, align: FormLabelAlign) -> Self {
        self.label_align = align;
        self
    }
    pub fn label_wrap(mut self, wrap: bool) -> Self {
        self.label_wrap = wrap;
        self
    }
    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = width;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }
    pub fn max_width(mut self, w: f32) -> Self {
        self.max_width = Some(w);
        self
    }
    pub fn scroll_height(mut self, h: f32) -> Self {
        self.scroll_height = Some(h.max(80.0));
        self
    }
    pub fn scroll_to_first_error(mut self, enable: bool) -> Self {
        self.scroll_to_first_error = enable;
        self
    }
    pub fn scroll_options(mut self, opts: FormScrollOptions) -> Self {
        self.scroll_options = opts;
        self.scroll_to_first_error = true;
        self
    }

    pub fn item(mut self, item: El) -> Self {
        self.entries.push(FormEntry::Element(item));
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = El>) -> Self {
        self.entries.extend(items.into_iter().map(FormEntry::Element));
        self
    }

    /// Appends a lazily rendered child element receiving the form's cascaded `&UiCtx`.
    pub fn item_fn(mut self, f: impl FnOnce(&UiCtx) -> El + 'static) -> Self {
        self.entries.push(FormEntry::Render(Box::new(f)));
        self
    }

    /// Appends a [`FormItem`] that inherits `layout`, `required_mark`, `colon`, `label_align`,
    /// `label_wrap`, `label_width`, `disabled`, and `size` from this [`Form`].
    pub fn add_item(mut self, item: FormItem) -> Self {
        self.entries.push(FormEntry::Item(item));
        self
    }

    pub fn add_items(mut self, items: impl IntoIterator<Item = FormItem>) -> Self {
        self.entries.extend(items.into_iter().map(FormEntry::Item));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<FormPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }
    pub fn map_part(mut self, part: FormPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Binds an external vertical scroll container to `form_key` for smooth `scrollToFirstError`
    /// and `Form::scroll_to_field` tracking.
    pub fn bind_viewport(cx: &UiCtx, form_key: impl Into<String>, el: El) -> El {
        let fk = form_key.into();
        bind_form_viewport(cx.store(), cx.scope(), &fk, el)
    }

    /// Smoothly glides the viewport bound to `form_key` so `field_name` comes into view.
    pub fn scroll_to_field(
        cx: &UiCtx,
        form_key: &str,
        field_name: &str,
        opts: FormScrollOptions,
        tx: &mut Tx,
    ) {
        scroll_form_to_field(cx.store(), cx.scope(), form_key, field_name, opts, tx);
    }

    /// Validates `model`, and on failure scrolls smoothly to the first failing field when invalid.
    pub fn submit_and_scroll(
        cx: &UiCtx,
        form_key: &str,
        model: &mut FormModel,
        opts: FormScrollOptions,
        tx: &mut Tx,
    ) -> Result<(), Vec<(String, String)>> {
        submit_form_and_scroll(model, cx.store(), cx.scope(), form_key, cx.locale(), opts, tx)
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let form_cx = cx.with_field_context(FieldScope {
            status: None,
            disabled: self.disabled,
            size: self.size,
        });

        let prev_cfg = store.get::<FormInheritedCfg>(scope, FORM_INHERITED_CTX_KEY);
        let next_cfg = FormInheritedCfg {
            form_key: self.key.clone(),
            layout: self.layout,
            required_mark: self.required_mark,
            colon: self.colon,
            label_align: self.label_align,
            label_wrap: self.label_wrap,
            label_width: self.label_width,
            disabled: self.disabled,
            size: self.size,
        };
        store.set(scope, FORM_INHERITED_CTX_KEY, next_cfg);

        let children: Vec<El> = self
            .entries
            .into_iter()
            .map(|entry| match entry {
                FormEntry::Element(el) => el,
                FormEntry::Render(f) => f(&form_cx),
                FormEntry::Item(item) => item.build(&form_cx),
            })
            .collect();

        if let Some(prev) = prev_cfg {
            store.set(scope, FORM_INHERITED_CTX_KEY, prev);
        } else {
            store.remove::<FormInheritedCfg>(scope, FORM_INHERITED_CTX_KEY);
        }

        let gap = self.gap.unwrap_or(if self.layout == FormLayout::Inline {
            theme.margin
        } else {
            0.0
        });
        let mut container = match self.layout {
            FormLayout::Inline => row().w_full().flex_wrap().gap(gap).items_start(),
            _ => col().w_full().gap(gap),
        };
        if let Some(mw) = self.max_width {
            container = container.max_w(mw);
        }
        if self.disabled {
            container = container.disabled(true);
        }
        if let Some(sh) = self.scroll_height {
            let vp_key = self
                .key
                .as_ref()
                .map_or_else(|| "form/scroll".to_owned(), |k| format!("{k}/scroll"));
            container = container
                .key(vp_key)
                .h(sh)
                .scroll(ScrollSpec { stick_bottom: false });
            if let Some(ref fk) = self.key {
                container = bind_form_viewport(store, scope, fk, container);
            }
        } else if let Some(ref key) = self.key {
            container = container.key(key.clone());
        }
        container = container.children(children);
        let container = self.parts.apply_part(FormPart::Root, container, theme);
        let container = self.parts.apply_root(container, theme);
        let _ = self.scroll_to_first_error;
        container
    }
}

impl Default for Form {
    fn default() -> Self {
        Self::new()
    }
}
