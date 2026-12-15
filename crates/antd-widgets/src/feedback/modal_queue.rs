//! Imperative multi-instance confirmation queue (`ModalConfirmQueue`) backing
//! `Modal.confirm` / `info` / `success` / `warning` / `error` stacking, `update`, `destroy`,
//! and `Modal.destroyAll` (`modal/demo/hooks.tsx`, `modal/demo/manual.tsx`, `modal/demo/confirm-router.tsx`).

use std::fmt;

use rune::{Tx, text};

use crate::context::UiCtx;
use crate::primitives::{IconSource, Slot};

use super::modal::{Modal, ModalConfirmKind, ModalMaskStyle};

/// Mutable state for one queued imperative modal instance inside [`ModalConfirmQueue`].
#[derive(Clone)]
pub struct ModalConfirmInstance {
    pub id: u64,
    pub key: Option<String>,
    pub kind: ModalConfirmKind,
    pub title: Slot,
    pub content: Slot,
    pub ok_text: Option<String>,
    pub cancel_text: Option<String>,
    pub ok_danger: bool,
    pub ok_disabled: bool,
    pub cancel_disabled: bool,
    pub confirm_loading: bool,
    pub closable: bool,
    pub centered: bool,
    pub width: f32,
    pub mask_style: ModalMaskStyle,
    pub mask_closable: bool,
    pub custom_icon: Option<IconSource>,
    pub focus_return_key: Option<String>,
    pub on_ok: Option<rune::TxHandler>,
    pub on_cancel: Option<rune::TxHandler>,
}

impl fmt::Debug for ModalConfirmInstance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ModalConfirmInstance")
            .field("id", &self.id)
            .field("key", &self.key)
            .field("kind", &self.kind)
            .field("title", &self.title)
            .field("centered", &self.centered)
            .field("width", &self.width)
            .finish()
    }
}

impl ModalConfirmInstance {
    /// Creates a new queue instance preset (`Confirm`, `Info`, `Success`, `Warning`, or `Error`).
    pub fn new(kind: ModalConfirmKind, title: impl Into<Slot>, content: impl Into<Slot>) -> Self {
        Self {
            id: 0,
            key: None,
            kind,
            title: title.into(),
            content: content.into(),
            ok_text: None,
            cancel_text: None,
            ok_danger: kind == ModalConfirmKind::Error,
            ok_disabled: false,
            cancel_disabled: false,
            confirm_loading: false,
            closable: false,
            centered: false,
            width: 416.0,
            mask_style: ModalMaskStyle::Dimmed,
            mask_closable: false,
            custom_icon: None,
            focus_return_key: None,
            on_ok: None,
            on_cancel: None,
        }
    }

    pub fn with_key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn with_width(mut self, width: f32) -> Self { self.width = width.max(280.0); self }
    pub fn with_centered(mut self, centered: bool) -> Self { self.centered = centered; self }
    pub fn with_closable(mut self, closable: bool) -> Self { self.closable = closable; self }
    pub fn with_mask_style(mut self, style: ModalMaskStyle) -> Self { self.mask_style = style; self }
    pub fn with_mask_closable(mut self, closable: bool) -> Self { self.mask_closable = closable; self }
    pub fn with_ok_text(mut self, text: impl Into<String>) -> Self { self.ok_text = Some(text.into()); self }
    pub fn with_cancel_text(mut self, text: impl Into<String>) -> Self { self.cancel_text = Some(text.into()); self }
    pub fn with_ok_danger(mut self, danger: bool) -> Self { self.ok_danger = danger; self }
    pub fn with_icon(mut self, icon: impl Into<IconSource>) -> Self { self.custom_icon = Some(icon.into()); self }
    pub fn with_focus_return(mut self, key: impl Into<String>) -> Self { self.focus_return_key = Some(key.into()); self }

    pub fn with_on_ok<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_ok = Some(rune::TxHandler::new(f));
        self
    }

    pub fn with_on_cancel<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_cancel = Some(rune::TxHandler::new(f));
        self
    }
}

/// Imperative stack of concurrent confirmation/method dialogs supporting `update`, `destroy`,
/// and `destroy_all`.
#[derive(Clone, Debug, Default)]
pub struct ModalConfirmQueue {
    next_id: u64,
    pub items: Vec<ModalConfirmInstance>,
}

impl ModalConfirmQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Pushes a preconfigured [`ModalConfirmInstance`] onto the stack (or updates matching `key`).
    pub fn open(&mut self, mut entry: ModalConfirmInstance) -> u64 {
        if let Some(ref k) = entry.key
            && let Some(existing) = self.items.iter_mut().find(|item| item.key.as_deref() == Some(k.as_str()))
        {
            let kept_id = existing.id;
            entry.id = kept_id;
            *existing = entry;
            return kept_id;
        }
        self.next_id += 1;
        entry.id = self.next_id;
        let id = entry.id;
        self.items.push(entry);
        id
    }

    pub fn confirm(&mut self, title: impl Into<Slot>, content: impl Into<Slot>) -> u64 {
        self.open(ModalConfirmInstance::new(ModalConfirmKind::Confirm, title, content))
    }

    pub fn info(&mut self, title: impl Into<Slot>, content: impl Into<Slot>) -> u64 {
        self.open(ModalConfirmInstance::new(ModalConfirmKind::Info, title, content))
    }

    pub fn success(&mut self, title: impl Into<Slot>, content: impl Into<Slot>) -> u64 {
        self.open(ModalConfirmInstance::new(ModalConfirmKind::Success, title, content))
    }

    pub fn warning(&mut self, title: impl Into<Slot>, content: impl Into<Slot>) -> u64 {
        self.open(ModalConfirmInstance::new(ModalConfirmKind::Warning, title, content))
    }

    pub fn error(&mut self, title: impl Into<Slot>, content: impl Into<Slot>) -> u64 {
        self.open(ModalConfirmInstance::new(ModalConfirmKind::Error, title, content))
    }

    /// Mutates a live confirmation dialog in place by `id` (`modal/demo/manual.tsx`).
    pub fn update(&mut self, id: u64, f: impl FnOnce(&mut ModalConfirmInstance)) {
        if let Some(entry) = self.items.iter_mut().find(|item| item.id == id) {
            f(entry);
        }
    }

    /// Destroys a single stacked dialog by `id`.
    pub fn destroy(&mut self, id: u64) {
        self.items.retain(|item| item.id != id);
    }

    /// Destroys a single stacked dialog by optional caller `key`.
    pub fn destroy_by_key(&mut self, key: &str) {
        self.items.retain(|item| item.key.as_deref() != Some(key));
    }

    /// Closes all active queued confirmation dialogs (`Modal.destroyAll()`).
    pub fn destroy_all(&mut self) {
        self.items.clear();
    }

    /// Renders all active queued dialogs into `cx.push_modal(...)` in FIFO stack order.
    pub fn render<S: 'static>(
        &self,
        get_queue: fn(&mut S) -> &mut ModalConfirmQueue,
        cx: &UiCtx,
    ) {
        let theme = cx.theme();
        let sel_tint = theme.primary.base.alpha(0.22);
        for (idx, item) in self.items.iter().enumerate() {
            let dlg_key = item
                .key
                .clone()
                .unwrap_or_else(|| format!("antd-modal-q-{}", item.id));
            let body = match &item.content {
                Slot::Text(s) => text(s.clone())
                    .font(theme.font_base())
                    .color(theme.color_text_secondary)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
                Slot::Custom { render, .. } => render(cx),
            };
            // Keep backdrop only on the bottommost instance (unless None) so stacked masks never over-darken.
            let eff_mask = if idx == 0 {
                item.mask_style
            } else {
                ModalMaskStyle::None
            };

            let item_id = item.id;
            let user_ok = item.on_ok.clone();
            let user_cancel = item.on_cancel.clone();

            let mut modal = Modal::method(item.kind, dlg_key, true, item.title.clone(), body)
                .width(item.width)
                .centered(item.centered)
                .closable(item.closable)
                .mask_style(eff_mask)
                .mask_closable(item.mask_closable)
                .ok_danger(item.ok_danger)
                .ok_disabled(item.ok_disabled)
                .cancel_disabled(item.cancel_disabled)
                .confirm_loading(item.confirm_loading)
                .on_ok_handler(rune::TxHandler::from_erased(move |mut s, tx| {
                    if let Some(h) = &user_ok {
                        h.call(s.reborrow(), tx);
                    }
                    get_queue(s.downcast::<S>()).destroy(item_id);
                }))
                .on_cancel_handler(rune::TxHandler::from_erased(move |mut s, tx| {
                    if let Some(h) = &user_cancel {
                        h.call(s.reborrow(), tx);
                    }
                    get_queue(s.downcast::<S>()).destroy(item_id);
                }));

            if let Some(ok_t) = &item.ok_text {
                modal = modal.ok_text(ok_t.clone());
            }
            if let Some(cancel_t) = &item.cancel_text {
                modal = modal.cancel_text(cancel_t.clone());
            }
            if let Some(icon) = &item.custom_icon {
                modal = modal.icon_source(icon.clone());
            }
            if let Some(ret) = &item.focus_return_key {
                modal = modal.focus_return(ret.clone());
            }
            let _ = modal.build(cx);
        }
    }
}
