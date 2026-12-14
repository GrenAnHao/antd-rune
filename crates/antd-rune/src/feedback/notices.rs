//! Ant Design global `MessageState` and `NotificationState` with automatic duration expiry
//! (`Tx::wake_at` + `AppSpec::poll`), 6-placement notifications, loading toast, key updates,
//! countdown progress bars, and smooth GPU slide/fade transitions.

use rune::{Color, Cursor, Transition, Tx, col, el, row, text};

use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NoticeKind {
    Success,
    Info,
    Warning,
    Error,
    Loading,
}

#[derive(Clone, Debug)]
pub struct MessageEntry {
    pub id: u64,
    pub key: Option<String>,
    pub kind: NoticeKind,
    pub content: String,
    pub duration: f64,
    pub expires_at: Option<f64>,
}

/// App-owned queue for Ant Design global `message` toasts (`top-center`, auto-dismissing after 3.0s).
#[derive(Clone, Debug)]
pub struct MessageState {
    next_id: u64,
    pub max_count: usize,
    pub items: Vec<MessageEntry>,
}

impl Default for MessageState {
    fn default() -> Self {
        Self {
            next_id: 0,
            max_count: 5,
            items: Vec::new(),
        }
    }
}

impl MessageState {
    pub const DEFAULT_DURATION_SECS: f64 = 3.0;

    pub fn with_max_count(mut self, max_count: usize) -> Self {
        self.max_count = max_count.max(1);
        self.trim_to_max();
        self
    }

    pub fn set_max_count(&mut self, max_count: usize) {
        self.max_count = max_count.max(1);
        self.trim_to_max();
    }

    fn trim_to_max(&mut self) {
        let cap = self.max_count.max(1);
        while self.items.len() > cap {
            self.items.remove(0);
        }
    }

    pub fn push(&mut self, kind: NoticeKind, content: impl Into<String>) {
        self.push_with_duration(kind, content, Self::DEFAULT_DURATION_SECS, None);
    }

    pub fn push_timed(&mut self, kind: NoticeKind, content: impl Into<String>, tx: &mut Tx) {
        self.push_timed_with_duration(kind, content, Self::DEFAULT_DURATION_SECS, tx);
    }

    pub fn push_timed_with_duration(
        &mut self,
        kind: NoticeKind,
        content: impl Into<String>,
        duration_secs: f64,
        tx: &mut Tx,
    ) {
        let dur = duration_secs.max(0.0);
        let expires = if dur > 0.0 {
            let deadline = tx.clock() + dur;
            tx.wake_at(deadline);
            Some(deadline)
        } else {
            None
        };
        self.push_with_duration(kind, content, dur, expires);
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
            key: None,
            kind,
            content: content.into(),
            duration: duration_secs.max(0.0),
            expires_at,
        });
        self.trim_to_max();
    }

    /// Inserts or updates a keyed toast in-place (official `message.open({ key, ... })`).
    pub fn push_or_update(
        &mut self,
        key: impl Into<String>,
        kind: NoticeKind,
        content: impl Into<String>,
        duration_secs: f64,
        tx: &mut Tx,
    ) {
        let key = key.into();
        let dur = duration_secs.max(0.0);
        let expires = if dur > 0.0 {
            let deadline = tx.clock() + dur;
            tx.wake_at(deadline);
            Some(deadline)
        } else {
            None
        };
        if let Some(existing) = self.items.iter_mut().find(|m| m.key.as_deref() == Some(key.as_str())) {
            existing.kind = kind;
            existing.content = content.into();
            existing.duration = dur;
            existing.expires_at = expires;
            return;
        }
        self.next_id += 1;
        self.items.push(MessageEntry {
            id: self.next_id,
            key: Some(key),
            kind,
            content: content.into(),
            duration: dur,
            expires_at: expires,
        });
        self.trim_to_max();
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

    pub fn loading(&mut self, content: impl Into<String>) {
        self.push(NoticeKind::Loading, content);
    }

    pub fn dismiss(&mut self, id: u64) {
        self.items.retain(|m| m.id != id);
    }

    pub fn dismiss_by_key(&mut self, key: &str) {
        self.items.retain(|m| m.key.as_deref() != Some(key));
    }

    pub fn destroy_all(&mut self) {
        self.items.clear();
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
            let icon_el = build_notice_icon(item.kind, 16.0, theme);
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
                .child(icon_el)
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

/// Official Ant Design 6-corner notification placement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NotificationPlacement {
    Top,
    TopLeft,
    #[default]
    TopRight,
    Bottom,
    BottomLeft,
    BottomRight,
}

impl NotificationPlacement {
    const ALL: [Self; 6] = [
        Self::Top,
        Self::TopLeft,
        Self::TopRight,
        Self::Bottom,
        Self::BottomLeft,
        Self::BottomRight,
    ];

    fn stack_key(self) -> &'static str {
        match self {
            Self::TopRight => "antd-notification-stack",
            Self::Top => "antd-notification-stack-top",
            Self::TopLeft => "antd-notification-stack-topLeft",
            Self::Bottom => "antd-notification-stack-bottom",
            Self::BottomLeft => "antd-notification-stack-bottomLeft",
            Self::BottomRight => "antd-notification-stack-bottomRight",
        }
    }
}

#[derive(Clone, Debug)]
pub struct NotificationEntry {
    pub id: u64,
    pub key: Option<String>,
    pub kind: NoticeKind,
    pub placement: NotificationPlacement,
    pub title: String,
    pub description: String,
    pub duration: f64,
    pub expires_at: Option<f64>,
    pub show_progress: bool,
    pub show_icon: bool,
    pub closable: bool,
}

/// App-owned queue for Ant Design `notification` cards (6 placements, 4.5s auto-dismiss).
#[derive(Clone, Debug)]
pub struct NotificationState {
    next_id: u64,
    last_now: f64,
    pub max_count: usize,
    pub default_placement: NotificationPlacement,
    pub items: Vec<NotificationEntry>,
}

impl Default for NotificationState {
    fn default() -> Self {
        Self {
            next_id: 0,
            last_now: 0.0,
            max_count: 4,
            default_placement: NotificationPlacement::TopRight,
            items: Vec::new(),
        }
    }
}

impl NotificationState {
    pub const DEFAULT_DURATION_SECS: f64 = 4.5;

    pub fn with_placement(mut self, placement: NotificationPlacement) -> Self {
        self.default_placement = placement;
        self
    }

    pub fn set_default_placement(&mut self, placement: NotificationPlacement) {
        self.default_placement = placement;
    }

    pub fn set_max_count(&mut self, max_count: usize) {
        self.max_count = max_count.max(1);
        self.trim_to_max();
    }

    fn trim_to_max(&mut self) {
        let cap = self.max_count.max(1);
        while self.items.len() > cap {
            self.items.remove(0);
        }
    }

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
        let placement = self.default_placement;
        self.open_placed(kind, placement, title, description, Self::DEFAULT_DURATION_SECS, tx);
    }

    pub fn open_placed(
        &mut self,
        kind: NoticeKind,
        placement: NotificationPlacement,
        title: impl Into<String>,
        description: impl Into<String>,
        duration_secs: f64,
        tx: &mut Tx,
    ) {
        self.open_full(None, kind, placement, title, description, duration_secs, false, true, true, tx);
    }

    pub fn open_with_progress(
        &mut self,
        kind: NoticeKind,
        placement: NotificationPlacement,
        title: impl Into<String>,
        description: impl Into<String>,
        duration_secs: f64,
        tx: &mut Tx,
    ) {
        self.open_full(None, kind, placement, title, description, duration_secs, true, true, true, tx);
    }

    pub fn open_or_update(
        &mut self,
        key: impl Into<String>,
        kind: NoticeKind,
        placement: NotificationPlacement,
        title: impl Into<String>,
        description: impl Into<String>,
        duration_secs: f64,
        tx: &mut Tx,
    ) {
        self.open_full(
            Some(key.into()),
            kind,
            placement,
            title,
            description,
            duration_secs,
            false,
            true,
            true,
            tx,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn open_full(
        &mut self,
        key: Option<String>,
        kind: NoticeKind,
        placement: NotificationPlacement,
        title: impl Into<String>,
        description: impl Into<String>,
        duration_secs: f64,
        show_progress: bool,
        show_icon: bool,
        closable: bool,
        tx: &mut Tx,
    ) {
        let dur = duration_secs.max(0.0);
        let now = tx.clock();
        self.last_now = now;
        let expires = if dur > 0.0 {
            let deadline = now + dur;
            tx.wake_at(deadline);
            Some(deadline)
        } else {
            None
        };
        if let Some(ref k) = key {
            if let Some(existing) = self.items.iter_mut().find(|n| n.key.as_deref() == Some(k.as_str())) {
                existing.kind = kind;
                existing.placement = placement;
                existing.title = title.into();
                existing.description = description.into();
                existing.duration = dur;
                existing.expires_at = expires;
                existing.show_progress = show_progress;
                existing.show_icon = show_icon;
                existing.closable = closable;
                return;
            }
        }
        self.next_id += 1;
        self.items.push(NotificationEntry {
            id: self.next_id,
            key,
            kind,
            placement,
            title: title.into(),
            description: description.into(),
            duration: dur,
            expires_at: expires,
            show_progress,
            show_icon,
            closable,
        });
        self.trim_to_max();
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
            key: None,
            kind,
            placement: self.default_placement,
            title: title.into(),
            description: description.into(),
            duration: duration_secs.max(0.0),
            expires_at,
            show_progress: false,
            show_icon: true,
            closable: true,
        });
        self.trim_to_max();
    }

    pub fn dismiss(&mut self, id: u64) {
        self.items.retain(|n| n.id != id);
    }

    pub fn dismiss_by_key(&mut self, key: &str) {
        self.items.retain(|n| n.key.as_deref() != Some(key));
    }

    pub fn destroy_all(&mut self) {
        self.items.clear();
    }

    /// Advances notification expiry timers from `AppSpec::poll`.
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        if self.items.is_empty() {
            return false;
        }
        self.last_now = now;
        let mut next_deadline: Option<f64> = None;
        let mut has_progress = false;
        for item in &mut self.items {
            if item.duration > 0.0 {
                let due = *item.expires_at.get_or_insert(now + item.duration);
                if due > now {
                    next_deadline = Some(next_deadline.map_or(due, |d| d.min(due)));
                    if item.show_progress {
                        has_progress = true;
                    }
                }
            }
        }
        let before = self.items.len();
        self.items
            .retain(|n| n.duration <= 0.0 || n.expires_at.is_none_or(|due| due > now));
        if let Some(due) = next_deadline {
            let wake = if has_progress { (now + 0.08).min(due) } else { due };
            tx.wake_at(wake);
        }
        self.items.len() != before || (has_progress && !self.items.is_empty())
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
        let card_w = 384.0_f32.min((theme.viewport_width - 32.0).max(240.0));
        let sel_tint = theme.primary.base.alpha(0.22);

        for placement in NotificationPlacement::ALL {
            let group: Vec<&NotificationEntry> = self.items.iter().filter(|n| n.placement == placement).collect();
            if group.is_empty() {
                continue;
            }
            let motion = if theme.motion {
                let (dx, dy) = match placement {
                    NotificationPlacement::TopLeft | NotificationPlacement::BottomLeft => (-32.0, 0.0),
                    NotificationPlacement::TopRight | NotificationPlacement::BottomRight => (32.0, 0.0),
                    NotificationPlacement::Top => (0.0, -24.0),
                    NotificationPlacement::Bottom => (0.0, 24.0),
                };
                Transition::offset(dx, dy).combined(Transition::opacity())
            } else {
                Transition::none()
            };

            let mut stack = col().key(placement.stack_key()).gap(16.0);
            stack = match placement {
                NotificationPlacement::TopRight => stack.w(card_w).pin(None, Some(24.0), Some(24.0), None),
                NotificationPlacement::TopLeft => stack.w(card_w).pin(Some(24.0), Some(24.0), None, None),
                NotificationPlacement::Top => stack.items_center().pin(Some(0.0), Some(24.0), Some(0.0), None),
                NotificationPlacement::BottomRight => stack.w(card_w).pin(None, None, Some(24.0), Some(24.0)),
                NotificationPlacement::BottomLeft => stack.w(card_w).pin(Some(24.0), None, None, Some(24.0)),
                NotificationPlacement::Bottom => stack.items_center().pin(Some(0.0), None, Some(0.0), Some(24.0)),
            };

            for item in group {
                let id = item.id;
                let mut header_row = row().w_full().gap(12.0).items_start();
                if item.show_icon {
                    header_row = header_row.child(build_notice_icon(item.kind, 24.0, theme));
                }
                let mut text_col = col().grow(1.0).min_w(0.0).selection_group(true).gap(8.0).child(
                    text(item.title.clone())
                        .font(theme.font_lg_strong())
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint)
                        .wrap(),
                );
                if !item.description.is_empty() {
                    text_col = text_col.child(
                        text(item.description.clone())
                            .font(theme.font_base())
                            .color(theme.color_text_secondary)
                            .selectable(true)
                            .selection_color(sel_tint)
                            .wrap(),
                    );
                }
                header_row = header_row.child(text_col);
                if item.closable {
                    header_row = header_row.child(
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
                }

                let mut card = col()
                    .key(format!("antd-notif-{id}"))
                    .role("alert")
                    .w(card_w)
                    .px(24.0)
                    .py(20.0)
                    .gap(12.0)
                    .radius(theme.border_radius_lg)
                    .fill(theme.color_bg_elevated)
                    .transition(motion)
                    .child(header_row);

                if item.show_progress && item.duration > 0.0 {
                    let frac = match item.expires_at {
                        Some(due) => ((due - self.last_now) / item.duration).clamp(0.0, 1.0) as f32,
                        None => 1.0,
                    };
                    let bar_c = notice_color(item.kind, theme);
                    let track = el()
                        .key(format!("antd-notif-prog-{id}"))
                        .w_full()
                        .h(3.0)
                        .radius(1.5)
                        .fill(theme.color_fill_secondary)
                        .clip_soft(0.0)
                        .child(el().w_frac(frac).h(3.0).radius(1.5).fill(bar_c));
                    card = card.child(track);
                }

                if theme.dark {
                    card = card.border(1.0, theme.color_border_secondary);
                }
                card = theme.apply_shadow(card, &theme.box_shadow);
                stack = stack.child(card);
            }
            layer.push_notification(stack);
        }
    }
}

fn notice_color(kind: NoticeKind, theme: &AntTheme) -> Color {
    match kind {
        NoticeKind::Success => theme.success.base,
        NoticeKind::Info | NoticeKind::Loading => theme.info.base,
        NoticeKind::Warning => theme.warning.base,
        NoticeKind::Error => theme.error.base,
    }
}

fn build_notice_icon(kind: NoticeKind, size: f32, theme: &AntTheme) -> rune::El {
    match kind {
        NoticeKind::Success => AntIcon::new(&crate::icons::CHECK_CIRCLE_FILLED)
            .size(size)
            .color(theme.success.base)
            .build(theme),
        NoticeKind::Info => AntIcon::new(&crate::icons::INFO_CIRCLE_FILLED)
            .size(size)
            .color(theme.info.base)
            .build(theme),
        NoticeKind::Warning => AntIcon::new(&crate::icons::EXCLAMATION_CIRCLE_FILLED)
            .size(size)
            .color(theme.warning.base)
            .build(theme),
        NoticeKind::Error => AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
            .size(size)
            .color(theme.error.base)
            .build(theme),
        NoticeKind::Loading => AntIcon::new(&crate::icons::LOADING)
            .size(size)
            .color(theme.primary.base)
            .spin(theme.motion)
            .build(theme),
    }
}
