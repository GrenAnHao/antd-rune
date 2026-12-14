//! Ant Design `Alert` feedback banner (`Success`, `Info`, `Warning`, `Error`, `Outlined`/`Filled`,
//! `description`, `banner`, custom `icon`, `action`, `closable` with uncontrolled fallback).

use std::cell::RefCell;
use std::collections::HashSet;

use rune::{Cursor, El, col, el, row, text};

use crate::icons::AntIcon;
use crate::theme::AntTheme;

thread_local! {
    static ALERT_CLOSED: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

/// Clears uncontrolled `Alert` closed-state cache (useful for isolated tests).
pub fn clear_alert_cache() {
    ALERT_CLOSED.with(|s| s.borrow_mut().clear());
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertType {
    Success,
    #[default]
    Info,
    Warning,
    Error,
}

/// Official Ant Design v6.4.0 `Alert` visual variant (`Outlined` with border vs borderless `Filled`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertVariant {
    #[default]
    Outlined,
    Filled,
}

/// Ant Design `Alert` feedback banner (`Success`, `Info`, `Warning`, `Error`).
pub struct Alert {
    key: Option<String>,
    alert_type: AlertType,
    explicit_type: bool,
    variant: AlertVariant,
    message: String,
    description: Option<String>,
    show_icon: Option<bool>,
    custom_icon: Option<El>,
    banner: bool,
    closable: bool,
    close_icon: Option<El>,
    close_text: Option<String>,
    action: Option<El>,
    on_close: Option<rune::TxHandler>,
}

impl Alert {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            key: None,
            alert_type: AlertType::Info,
            explicit_type: false,
            variant: AlertVariant::Outlined,
            message: message.into(),
            description: None,
            show_icon: None,
            custom_icon: None,
            banner: false,
            closable: false,
            close_icon: None,
            close_text: None,
            action: None,
            on_close: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn title(mut self, title: impl Into<String>) -> Self { self.message = title.into(); self }
    pub fn alert_type(mut self, ty: AlertType) -> Self { self.alert_type = ty; self.explicit_type = true; self }
    pub fn info(self) -> Self { self.alert_type(AlertType::Info) }
    pub fn success(self) -> Self { self.alert_type(AlertType::Success) }
    pub fn warning(self) -> Self { self.alert_type(AlertType::Warning) }
    pub fn error(self) -> Self { self.alert_type(AlertType::Error) }
    pub fn variant(mut self, variant: AlertVariant) -> Self { self.variant = variant; self }
    pub fn filled(mut self) -> Self { self.variant = AlertVariant::Filled; self }
    pub fn description(mut self, desc: impl Into<String>) -> Self { self.description = Some(desc.into()); self }
    pub fn show_icon(mut self, show: bool) -> Self { self.show_icon = Some(show); self }
    pub fn icon(mut self, icon: El) -> Self { self.custom_icon = Some(icon); self.show_icon = Some(true); self }
    pub fn closable(mut self, closable: bool) -> Self { self.closable = closable; self }
    pub fn close_icon(mut self, icon: El) -> Self { self.close_icon = Some(icon); self.closable = true; self }
    pub fn close_text(mut self, label: impl Into<String>) -> Self { self.close_text = Some(label.into()); self.closable = true; self }
    pub fn action(mut self, action: El) -> Self { self.action = Some(action); self }

    pub fn banner(mut self, banner: bool) -> Self {
        self.banner = banner;
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut rune::Tx) + 'static) -> Self {
        self.closable = true;
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        // Uncontrolled closable fallback when no `on_close` handler was wired.
        if self.closable && self.on_close.is_none() {
            if let Some(ref k) = self.key {
                if ALERT_CLOSED.with(|s| s.borrow().contains(k)) {
                    return el().key(format!("{k}-closed")).w(0.0).h(0.0);
                }
            }
        }

        // Official Ant Design: banner defaults type to Warning and showIcon to true unless overridden.
        let effective_type = if self.banner && !self.explicit_type {
            AlertType::Warning
        } else {
            self.alert_type
        };
        let show_icon = self.show_icon.unwrap_or(self.banner);
        let has_desc = self.description.is_some();
        let (ramp, glyph) = match (effective_type, has_desc) {
            (AlertType::Success, false) => (theme.success, &crate::icons::CHECK_CIRCLE_FILLED),
            (AlertType::Info, false) => (theme.info, &crate::icons::INFO_CIRCLE_FILLED),
            (AlertType::Warning, false) => (theme.warning, &crate::icons::EXCLAMATION_CIRCLE_FILLED),
            (AlertType::Error, false) => (theme.error, &crate::icons::CLOSE_CIRCLE_FILLED),
            (AlertType::Success, true) => (theme.success, &crate::icons::CHECK_CIRCLE),
            (AlertType::Info, true) => (theme.info, &crate::icons::INFO_CIRCLE),
            (AlertType::Warning, true) => (theme.warning, &crate::icons::EXCLAMATION_CIRCLE),
            (AlertType::Error, true) => (theme.error, &crate::icons::CLOSE_CIRCLE),
        };
        let sel_tint = theme.primary.base.alpha(0.22);

        let mut body = col()
            .grow(1.0)
            .min_w(0.0)
            .selection_group(true)
            .gap(8.0)
            .child(
                text(self.message)
                    .font(if has_desc { theme.font_lg() } else { theme.font_base() })
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            );
        if let Some(desc) = self.description {
            body = body.child(
                text(desc)
                    .font(theme.font_base())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            );
        }

        let mut box_row = row()
            .role("alert")
            .w_full()
            .px(if has_desc { 24.0 } else { 12.0 })
            .py(if has_desc { 20.0 } else { 8.0 })
            .gap(if has_desc { 12.0 } else { 8.0 })
            .fill(ramp.bg)
            .radius(if self.banner { 0.0 } else { theme.border_radius_lg });
        box_row = if has_desc { box_row.items_start() } else { box_row.center_y() };
        if let Some(key) = &self.key {
            box_row = box_row.key(key.clone());
        }
        if !self.banner && self.variant == AlertVariant::Outlined {
            box_row = box_row.border(1.0, ramp.border);
        }
        if show_icon {
            let ic = self.custom_icon.unwrap_or_else(|| {
                AntIcon::new(glyph)
                    .size(if has_desc { 24.0 } else { 16.0 })
                    .color(ramp.base)
                    .build(theme)
            });
            box_row = box_row.child(ic);
        }
        box_row = box_row.child(body);
        if let Some(act) = self.action {
            box_row = box_row.child(act);
        }
        if self.closable || self.on_close.is_some() {
            let close_key = format!("{}-close", self.key.as_deref().unwrap_or("alert"));
            let close_child = if let Some(ci) = self.close_icon {
                ci
            } else if let Some(ct) = self.close_text {
                text(ct)
                    .font(theme.font_sm())
                    .color(theme.color_text_tertiary)
                    .group_color(theme.color_text)
            } else {
                AntIcon::new(&crate::icons::CLOSE)
                    .size(12.0)
                    .color(theme.color_text_tertiary)
                    .group_color(theme.color_text)
                    .build(theme)
            };
            let mut close_btn = el()
                .key(close_key)
                .role("button")
                .label("Close alert")
                .w_fit()
                .min_w(22.0)
                .h(22.0)
                .px(4.0)
                .center()
                .radius(theme.border_radius_sm)
                .hover_group_pointer()
                .hover_fill(theme.color_bg_text_hover)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .child(close_child);
            if let Some(ch) = self.on_close {
                close_btn = close_btn.on_press(ch);
            } else if let Some(k) = self.key {
                close_btn = close_btn.on_press(rune::TxHandler::any(move |_| {
                    ALERT_CLOSED.with(|s| {
                        s.borrow_mut().insert(k.clone());
                    });
                }));
            }
            box_row = box_row.child(close_btn);
        }
        box_row
    }
}
