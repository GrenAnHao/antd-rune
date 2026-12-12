//! Ant Design global `MessageState` and `NotificationState` with automatic duration expiry
//! (`Tx::wake_at` + `AppSpec::poll`) and smooth GPU slide/fade transitions.

use rune::{Color, Cursor, Transition, Tx, col, el, row, text};

use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeKind {
    Success,
    Info,
    Warning,
    Error,
}

#[derive(Clone, Debug)]
pub struct MessageEntry {
    pub id: u64,
    pub kind: NoticeKind,
    pub content: String,
    pub duration: f64,
    pub expires_at: Option<f64>,
}

/// App-owned queue for Ant Design global `message` toasts (`top-center`, auto-dismissing after 3.0s).
#[derive(Clone, Debug, Default)]
pub struct MessageState {
    next_id: u64,
    pub items: Vec<MessageEntry>,
}

impl MessageState {
    pub const DEFAULT_DURATION_SECS: f64 = 3.0;

    pub fn push(&mut self, kind: NoticeKind, content: impl Into<String>) {
        self.push_with_duration(kind, content, Self::DEFAULT_DURATION_SECS, None);
    }

    pub fn push_timed(&mut self, kind: NoticeKind, content: impl Into<String>, tx: &mut Tx) {
        let deadline = tx.clock() + Self::DEFAULT_DURATION_SECS;
        tx.wake_at(deadline);
        self.push_with_duration(kind, content, Self::DEFAULT_DURATION_SECS, Some(deadline));
    }

    pub fn push_with_duration(
        &mut self,
        kind: NoticeKind,
        content: impl Into<String>,
        duration_secs: f64,
        expires_at: Option<f64>,
    ) {
        self.next_id += 1;
        self.items.push(MessageEntry {
            id: self.next_id,
            kind,
            content: content.into(),
            duration: duration_secs.max(0.0),
            expires_at,
        });
        if self.items.len() > 5 {
            self.items.remove(0);
        }
    }

    pub fn success(&mut self, content: impl Into<String>) {
        self.push(NoticeKind::Success, content);
    }

    pub fn info(&mut self, content: impl Into<String>) {
        self.push(NoticeKind::Info, content);
    }

    pub fn warning(&mut self, content: impl Into<String>) {
        self.push(NoticeKind::Warning, content);
    }

    pub fn error(&mut self, content: impl Into<String>) {
        self.push(NoticeKind::Error, content);
    }

    pub fn dismiss(&mut self, id: u64) {
        self.items.retain(|m| m.id != id);
    }

    /// Advances expiry timers from `AppSpec::poll`. Latches deadlines for newly pushed entries,
    /// removes expired toasts, and schedules the next `tx.wake_at` deadline.
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        if self.items.is_empty() {
            return false;
        }
        let mut next_deadline: Option<f64> = None;
        for item in &mut self.items {
            if item.duration > 0.0 {
                let due = *item.expires_at.get_or_insert(now + item.duration);
                if due > now {
                    next_deadline = Some(next_deadline.map_or(due, |d| d.min(due)));
                }
            }
        }
        let before = self.items.len();
        self.items
            .retain(|m| m.duration <= 0.0 || m.expires_at.is_none_or(|due| due > now));
        if let Some(due) = next_deadline {
            tx.wake_at(due);
        }
        self.items.len() != before
    }

    /// Renders active messages into `OverlayLayer::messages`.
    pub fn render<S: 'static>(
        &self,
        theme: &AntTheme,
        layer: &mut OverlayLayer,
        on_dismiss: fn(&mut S, u64),
    ) {
        if self.items.is_empty() {
            return;
        }
        let mut stack = col()
            .key("antd-message-stack")
            .items_center()
            .gap(8.0)
            .pin(Some(0.0), Some(16.0), Some(0.0), None);

        let motion = if theme.motion {
            Transition::offset(0.0, -16.0).combined(Transition::opacity())
        } else {
            Transition::none()
        };

        for item in &self.items {
            let (glyph, color) = notice_icon(item.kind, theme);
            let id = item.id;
            let mut pill = row()
                .key(format!("antd-msg-{id}"))
                .role("status")
                .px(12.0)
                .py(9.0)
                .gap(8.0)
                .center_y()
                .radius(theme.border_radius_lg)
                .fill(theme.color_bg_elevated)
                .transition(motion)
                .cursor(Cursor::Pointer)
                .keyboard_focus_only()
                .on_press(move |s: &mut S| on_dismiss(s, id))
                .child(AntIcon::new(glyph).size(16.0).color(color).build(theme))
                .child(text(item.content.clone()).font(theme.font_base()).color(theme.color_text));
            if theme.dark {
                pill = pill.border(1.0, theme.color_border_secondary);
            }
            pill = theme.apply_shadow(pill, &theme.box_shadow);
            stack = stack.child(pill);
        }
        layer.push_message(stack);
    }
}

#[derive(Clone, Debug)]
pub struct NotificationEntry {
    pub id: u64,
    pub kind: NoticeKind,
    pub title: String,
    pub description: String,
    pub duration: f64,
    pub expires_at: Option<f64>,
}

/// App-owned queue for Ant Design `notification` cards (`top-right`, auto-dismissing after 4.5s).
#[derive(Clone, Debug, Default)]
pub struct NotificationState {
    next_id: u64,
    pub items: Vec<NotificationEntry>,
}

impl NotificationState {
    pub const DEFAULT_DURATION_SECS: f64 = 4.5;

    pub fn open(&mut self, kind: NoticeKind, title: impl Into<String>, description: impl Into<String>) {
        self.open_with_duration(kind, title, description, Self::DEFAULT_DURATION_SECS, None);
    }

    pub fn open_timed(
        &mut self,
        kind: NoticeKind,
        title: impl Into<String>,
        description: impl Into<String>,
        tx: &mut Tx,
    ) {
        let deadline = tx.clock() + Self::DEFAULT_DURATION_SECS;
        tx.wake_at(deadline);
        self.open_with_duration(kind, title, description, Self::DEFAULT_DURATION_SECS, Some(deadline));
    }

    pub fn open_with_duration(
        &mut self,
        kind: NoticeKind,
        title: impl Into<String>,
        description: impl Into<String>,
        duration_secs: f64,
        expires_at: Option<f64>,
    ) {
        self.next_id += 1;
        self.items.push(NotificationEntry {
            id: self.next_id,
            kind,
            title: title.into(),
            description: description.into(),
            duration: duration_secs.max(0.0),
            expires_at,
        });
        if self.items.len() > 4 {
            self.items.remove(0);
        }
    }

    pub fn dismiss(&mut self, id: u64) {
        self.items.retain(|n| n.id != id);
    }

    /// Advances notification expiry timers from `AppSpec::poll`.
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        if self.items.is_empty() {
            return false;
        }
        let mut next_deadline: Option<f64> = None;
        for item in &mut self.items {
            if item.duration > 0.0 {
                let due = *item.expires_at.get_or_insert(now + item.duration);
                if due > now {
                    next_deadline = Some(next_deadline.map_or(due, |d| d.min(due)));
                }
            }
        }
        let before = self.items.len();
        self.items
            .retain(|n| n.duration <= 0.0 || n.expires_at.is_none_or(|due| due > now));
        if let Some(due) = next_deadline {
            tx.wake_at(due);
        }
        self.items.len() != before
    }

    pub fn render<S: 'static>(
        &self,
        theme: &AntTheme,
        layer: &mut OverlayLayer,
        on_dismiss: fn(&mut S, u64),
    ) {
        if self.items.is_empty() {
            return;
        }
        let mut stack = col()
            .key("antd-notification-stack")
            .w(384.0)
            .gap(16.0)
            .pin(None, Some(24.0), Some(24.0), None);

        let sel_tint = theme.primary.base.alpha(0.22);
        let motion = if theme.motion {
            Transition::offset(32.0, 0.0).combined(Transition::opacity())
        } else {
            Transition::none()
        };

        for item in &self.items {
            let (glyph, color) = notice_icon(item.kind, theme);
            let id = item.id;
            let mut card = row()
                .key(format!("antd-notif-{id}"))
                .role("status")
                .w_full()
                .px(24.0)
                .py(20.0)
                .gap(12.0)
                .items_start()
                .radius(theme.border_radius_lg)
                .fill(theme.color_bg_elevated)
                .transition(motion)
                .child(AntIcon::new(glyph).size(24.0).color(color).build(theme))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .selection_group(true)
                        .gap(8.0)
                        .child(
                            text(item.title.clone())
                                .font(theme.font_lg_strong())
                                .color(theme.color_text)
                                .selectable(true)
                                .selection_color(sel_tint)
                                .wrap(),
                        )
                        .child(
                            text(item.description.clone())
                                .font(theme.font_base())
                                .color(theme.color_text_secondary)
                                .selectable(true)
                                .selection_color(sel_tint)
                                .wrap(),
                        ),
                )
                .child(
                    el().key(format!("antd-notif-close-{id}"))
                        .role("button")
                        .label("Close notification")
                        .w(22.0)
                        .h(22.0)
                        .center()
                        .radius(theme.border_radius_sm)
                        .hover_group_pointer()
                        .hover_fill(theme.color_bg_text_hover)
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .on_press(move |s: &mut S| on_dismiss(s, id))
                        .child(
                            AntIcon::new(&crate::icons::CLOSE)
                                .size(12.0)
                                .color(theme.color_text_tertiary)
                                .group_color(theme.color_text)
                                .build(theme),
                        ),
                );
            if theme.dark {
                card = card.border(1.0, theme.color_border_secondary);
            }
            card = theme.apply_shadow(card, &theme.box_shadow);
            stack = stack.child(card);
        }
        layer.push_notification(stack);
    }
}

fn notice_icon(kind: NoticeKind, theme: &AntTheme) -> (&'static rune::Icon, Color) {
    match kind {
        NoticeKind::Success => (&crate::icons::CHECK_CIRCLE_FILLED, theme.success.base),
        NoticeKind::Info => (&crate::icons::INFO_CIRCLE_FILLED, theme.info.base),
        NoticeKind::Warning => (&crate::icons::EXCLAMATION_CIRCLE_FILLED, theme.warning.base),
        NoticeKind::Error => (&crate::icons::CLOSE_CIRCLE_FILLED, theme.error.base),
    }
}
