//! Ant Design global `MessageState` (`top-center`, automatic duration expiry via `Tx::wake_at` +
//! `AppSpec::poll`, `max_count`, collapsible `stack` mode, in-place `push_or_update` by `key`,
//! custom `IconSource` / `MessageStyle`, `MessagePart`, and smooth GPU transitions).

use std::fmt;

use rune::{Color, Cursor, Transition, Tx, col, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers, Slot};
use crate::theme::{AntTheme, AntThemeExt};

/// Semantic sub-parts of [`MessageState`] rendering customizable via [`PartModifiers<MessagePart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MessagePart {
    Stack,
    Pill,
    Icon,
    Content,
    StackBadge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NoticeKind {
    Success,
    Info,
    Warning,
    Error,
    Loading,
}

/// Optional per-message custom styling (`message/demo/custom-style.tsx`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MessageStyle {
    pub bg: Option<Color>,
    pub text_color: Option<Color>,
    pub border: Option<(f32, Color)>,
    pub top_offset: Option<f32>,
}

/// Collapsible stack configuration for [`MessageState`] (`message/demo/stack.tsx`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MessageStackConfig {
    pub enabled: bool,
    pub threshold: usize,
}

impl Default for MessageStackConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            threshold: 3,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct MessageStackExpanded(bool);

#[derive(Clone)]
pub struct MessageEntry {
    pub id: u64,
    pub key: Option<String>,
    pub kind: NoticeKind,
    pub content: String,
    pub content_slot: Option<Slot>,
    pub duration: f64,
    pub expires_at: Option<f64>,
    pub custom_icon: Option<IconSource>,
    pub style: MessageStyle,
}

impl fmt::Debug for MessageEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MessageEntry")
            .field("id", &self.id)
            .field("key", &self.key)
            .field("kind", &self.kind)
            .field("content", &self.content)
            .field("duration", &self.duration)
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// App-owned queue for Ant Design global `message` toasts (`top-center`, auto-dismissing after 3.0s).
#[derive(Clone, Debug)]
pub struct MessageState {
    next_id: u64,
    pub max_count: usize,
    pub stack: MessageStackConfig,
    pub items: Vec<MessageEntry>,
}

impl Default for MessageState {
    fn default() -> Self {
        Self {
            next_id: 0,
            max_count: 5,
            stack: MessageStackConfig::default(),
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

    /// Configures collapsible stack compression (`message/demo/stack.tsx`).
    pub fn with_stack(mut self, enabled: bool, threshold: usize) -> Self {
        self.stack = MessageStackConfig {
            enabled,
            threshold: threshold.max(1),
        };
        self
    }

    pub fn set_stack(&mut self, enabled: bool, threshold: usize) {
        self.stack = MessageStackConfig {
            enabled,
            threshold: threshold.max(1),
        };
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
            content_slot: None,
            duration: duration_secs.max(0.0),
            expires_at,
            custom_icon: None,
            style: MessageStyle::default(),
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
        self.open_custom(
            Some(key.into()),
            kind,
            content,
            duration_secs,
            None,
            MessageStyle::default(),
            None,
            tx,
        );
    }

    /// Opens or updates a message with custom [`IconSource`], [`MessageStyle`], and optional [`Slot`].
    #[allow(clippy::too_many_arguments)]
    pub fn open_custom(
        &mut self,
        key: Option<String>,
        kind: NoticeKind,
        content: impl Into<String>,
        duration_secs: f64,
        custom_icon: Option<IconSource>,
        style: MessageStyle,
        content_slot: Option<Slot>,
        tx: &mut Tx,
    ) -> u64 {
        let dur = duration_secs.max(0.0);
        let expires = if dur > 0.0 {
            let deadline = tx.clock() + dur;
            tx.wake_at(deadline);
            Some(deadline)
        } else {
            None
        };
        let content_str = content.into();
        if let Some(ref k) = key
            && let Some(existing) = self.items.iter_mut().find(|m| m.key.as_deref() == Some(k.as_str()))
        {
            existing.kind = kind;
            existing.content = content_str;
            existing.content_slot = content_slot;
            existing.duration = dur;
            existing.expires_at = expires;
            existing.custom_icon = custom_icon;
            existing.style = style;
            return existing.id;
        }
        self.next_id += 1;
        let id = self.next_id;
        self.items.push(MessageEntry {
            id,
            key,
            kind,
            content: content_str,
            content_slot,
            duration: dur,
            expires_at: expires,
            custom_icon,
            style,
        });
        self.trim_to_max();
        id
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

    /// Renders active messages into `UiCtx` message overlay tier.
    pub fn render<S: 'static>(&self, cx: &UiCtx, on_dismiss: fn(&mut S, u64)) {
        self.render_with_parts(cx, on_dismiss, &PartModifiers::new());
    }

    /// Renders active messages with custom [`PartModifiers<MessagePart>`] styling.
    pub fn render_with_parts<S: 'static>(
        &self,
        cx: &UiCtx,
        on_dismiss: fn(&mut S, u64),
        parts: &PartModifiers<MessagePart>,
    ) {
        if self.items.is_empty() {
            return;
        }
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let top_pad = self
            .items
            .iter()
            .filter_map(|m| m.style.top_offset)
            .last()
            .unwrap_or(16.0);

        let is_stacked = self.stack.enabled && self.items.len() > self.stack.threshold;
        let expanded = !is_stacked
            || store
                .get::<MessageStackExpanded>(scope, "antd-message-stack-expanded")
                .is_some_and(|st| st.0);

        let mut stack = col()
            .key("antd-message-stack")
            .items_center()
            .gap(if is_stacked && !expanded { 4.0 } else { 8.0 })
            .pin(Some(0.0), Some(top_pad), Some(0.0), None);
        if is_stacked {
            let st_h = store.clone();
            let sc_h = scope.to_owned();
            stack = stack.on_hover_change_any(move |inside, _tx| {
                st_h.set(&sc_h, "antd-message-stack-expanded", MessageStackExpanded(inside));
            });
        }

        let motion = if theme.motion {
            Transition::offset(0.0, -16.0).combined(Transition::opacity())
        } else {
            Transition::none()
        };

        let hidden_count = if is_stacked && !expanded {
            self.items.len().saturating_sub(self.stack.threshold)
        } else {
            0
        };
        let visible_slice: &[MessageEntry] = if hidden_count > 0 {
            &self.items[hidden_count..]
        } else {
            &self.items
        };

        for (idx, item) in visible_slice.iter().enumerate() {
            let icon_el = if let Some(ref src) = item.custom_icon {
                src.render(cx, 16.0, notice_color(item.kind, theme))
            } else {
                build_notice_icon(item.kind, 16.0, cx)
            };
            let icon_el = parts.apply_part(MessagePart::Icon, icon_el, theme);
            let text_c = item.style.text_color.unwrap_or(theme.color_text);
            let content_el = if let Some(ref slot) = item.content_slot {
                slot.render_el(cx)
            } else {
                text(item.content.clone())
                    .font(theme.font_base())
                    .color(text_c)
            };
            let content_el = parts.apply_part(MessagePart::Content, content_el, theme);

            let id = item.id;
            let mut pill = row()
                .key(format!("antd-msg-{id}"))
                .role("status")
                .px(12.0)
                .py(9.0)
                .gap(8.0)
                .center_y()
                .radius(theme.border_radius_lg)
                .fill(item.style.bg.unwrap_or(theme.color_bg_elevated))
                .transition(motion)
                .cursor(Cursor::Pointer)
                .keyboard_focus_only()
                .on_press(move |s: &mut S| on_dismiss(s, id))
                .child(icon_el)
                .child(content_el);

            if is_stacked && !expanded && idx == 0 && hidden_count > 0 {
                let badge = text(format!("+{hidden_count}"))
                    .key("antd-msg-stack-badge")
                    .font(theme.font_sm())
                    .color(theme.color_text_secondary);
                pill = pill.child(parts.apply_part(MessagePart::StackBadge, badge, theme));
            }
            if is_stacked && !expanded && idx + 1 < visible_slice.len() {
                let depth = (visible_slice.len() - 1 - idx) as f32;
                pill = pill
                    .scale((1.0 - depth * 0.03).max(0.88))
                    .opacity((1.0 - depth * 0.14).max(0.6));
            }

            if let Some((bw, bc)) = item.style.border {
                pill = pill.border(bw, bc);
            } else if theme.dark {
                pill = pill.border(1.0, theme.color_border_secondary);
            }
            pill = theme.apply_shadow(pill, &theme.box_shadow);
            pill = parts.apply_part(MessagePart::Pill, pill, theme);
            stack = stack.child(pill);
        }

        let stack = parts.apply_part(MessagePart::Stack, stack, theme);
        cx.push_message(stack);
    }
}

pub(crate) fn notice_color(kind: NoticeKind, theme: &AntTheme) -> Color {
    match kind {
        NoticeKind::Success => theme.success.base,
        NoticeKind::Info | NoticeKind::Loading => theme.info.base,
        NoticeKind::Warning => theme.warning.base,
        NoticeKind::Error => theme.error.base,
    }
}

pub(crate) fn build_notice_icon(kind: NoticeKind, size: f32, cx: &UiCtx) -> rune::El {
    let theme = cx.theme();
    match kind {
        NoticeKind::Success => AntIcon::new(&crate::icons::CHECK_CIRCLE_FILLED)
            .size(size)
            .color(theme.success.base)
            .build(cx),
        NoticeKind::Info => AntIcon::new(&crate::icons::INFO_CIRCLE_FILLED)
            .size(size)
            .color(theme.info.base)
            .build(cx),
        NoticeKind::Warning => AntIcon::new(&crate::icons::EXCLAMATION_CIRCLE_FILLED)
            .size(size)
            .color(theme.warning.base)
            .build(cx),
        NoticeKind::Error => AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
            .size(size)
            .color(theme.error.base)
            .build(cx),
        NoticeKind::Loading => AntIcon::new(&crate::icons::LOADING)
            .size(size)
            .color(theme.primary.base)
            .spin(theme.motion)
            .build(cx),
    }
}
