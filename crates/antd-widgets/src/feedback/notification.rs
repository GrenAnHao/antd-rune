//! Ant Design `NotificationState` (6 placements, `showProgress` + `pauseOnHover`, collapsible
//! `stack` mode, in-place `open_or_update` by `key`, custom `IconSource` / `btn` [`Slot`], and
//! `NotificationPart`).

use std::cell::RefCell;
use std::collections::HashSet;
use std::fmt;
use std::rc::Rc;

use rune::{Color, Cursor, Transition, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::theme::AntThemeExt;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers, Slot};

use super::message::{NoticeKind, build_notice_icon, notice_color};

/// Semantic sub-parts of [`NotificationState`] rendering customizable via
/// [`PartModifiers<NotificationPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotificationPart {
    Stack,
    Card,
    Icon,
    Title,
    Description,
    Actions,
    CloseButton,
    ProgressTrack,
    ProgressBar,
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

/// Collapsible stack configuration for [`NotificationState`] (`notification/demo/stack.tsx`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotificationStackConfig {
    pub enabled: bool,
    pub threshold: usize,
}

impl Default for NotificationStackConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            threshold: 3,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct NotificationStackExpanded(bool);

#[derive(Debug, Default)]
struct HoverTracker(Rc<RefCell<HashSet<u64>>>);

impl Clone for HoverTracker {
    fn clone(&self) -> Self {
        Self(Rc::new(RefCell::new(self.0.borrow().clone())))
    }
}

#[derive(Clone)]
pub struct NotificationEntry {
    pub id: u64,
    pub key: Option<String>,
    pub kind: NoticeKind,
    pub placement: NotificationPlacement,
    pub title: String,
    pub description: String,
    pub duration: f64,
    pub expires_at: Option<f64>,
    pub paused_remaining: Option<f64>,
    pub show_progress: bool,
    pub pause_on_hover: bool,
    pub show_icon: bool,
    pub closable: bool,
    pub custom_icon: Option<IconSource>,
    pub actions: Option<Slot>,
    pub bg: Option<Color>,
}

impl fmt::Debug for NotificationEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NotificationEntry")
            .field("id", &self.id)
            .field("key", &self.key)
            .field("kind", &self.kind)
            .field("placement", &self.placement)
            .field("title", &self.title)
            .field("duration", &self.duration)
            .field("show_progress", &self.show_progress)
            .field("pause_on_hover", &self.pause_on_hover)
            .finish()
    }
}

/// Rich builder specification for [`NotificationState::open_entry`].
#[derive(Clone)]
pub struct NotificationSpec {
    pub key: Option<String>,
    pub kind: NoticeKind,
    pub placement: NotificationPlacement,
    pub title: String,
    pub description: String,
    pub duration_secs: f64,
    pub show_progress: bool,
    pub pause_on_hover: bool,
    pub show_icon: bool,
    pub closable: bool,
    pub custom_icon: Option<IconSource>,
    pub actions: Option<Slot>,
    pub bg: Option<Color>,
}

impl NotificationSpec {
    pub fn new(kind: NoticeKind, title: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            key: None,
            kind,
            placement: NotificationPlacement::TopRight,
            title: title.into(),
            description: description.into(),
            duration_secs: NotificationState::DEFAULT_DURATION_SECS,
            show_progress: false,
            pause_on_hover: true,
            show_icon: true,
            closable: true,
            custom_icon: None,
            actions: None,
            bg: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn placement(mut self, placement: NotificationPlacement) -> Self { self.placement = placement; self }
    pub fn duration(mut self, secs: f64) -> Self { self.duration_secs = secs.max(0.0); self }
    pub fn show_progress(mut self, show: bool) -> Self { self.show_progress = show; self }
    pub fn pause_on_hover(mut self, pause: bool) -> Self { self.pause_on_hover = pause; self }
    pub fn show_icon(mut self, show: bool) -> Self { self.show_icon = show; self }
    pub fn closable(mut self, closable: bool) -> Self { self.closable = closable; self }
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self { self.custom_icon = Some(icon.into()); self }
    pub fn actions(mut self, btn: impl Into<Slot>) -> Self { self.actions = Some(btn.into()); self }
    pub fn bg(mut self, color: Color) -> Self { self.bg = Some(color); self }
}

/// App-owned queue for Ant Design `notification` cards (6 placements, 4.5s auto-dismiss).
#[derive(Clone, Debug)]
pub struct NotificationState {
    next_id: u64,
    last_now: f64,
    hovered_ids: HoverTracker,
    pub max_count: usize,
    pub default_placement: NotificationPlacement,
    pub stack: NotificationStackConfig,
    pub items: Vec<NotificationEntry>,
}

impl Default for NotificationState {
    fn default() -> Self {
        Self {
            next_id: 0,
            last_now: 0.0,
            hovered_ids: HoverTracker::default(),
            max_count: 4,
            default_placement: NotificationPlacement::TopRight,
            stack: NotificationStackConfig::default(),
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

    /// Configures collapsible stack compression (`notification/demo/stack.tsx`).
    pub fn with_stack(mut self, enabled: bool, threshold: usize) -> Self {
        self.stack = NotificationStackConfig {
            enabled,
            threshold: threshold.max(1),
        };
        self
    }

    pub fn set_stack(&mut self, enabled: bool, threshold: usize) {
        self.stack = NotificationStackConfig {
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
        let mut spec = NotificationSpec::new(kind, title, description)
            .placement(placement)
            .duration(duration_secs)
            .show_progress(show_progress)
            .show_icon(show_icon)
            .closable(closable);
        spec.key = key;
        self.open_entry(spec, tx);
    }

    /// Inserts or updates a rich [`NotificationSpec`] entry with `pauseOnHover`, custom icon,
    /// and custom action `btn` [`Slot`].
    pub fn open_entry(&mut self, spec: NotificationSpec, tx: &mut Tx) -> u64 {
        let dur = spec.duration_secs.max(0.0);
        let now = tx.clock();
        self.last_now = now;
        let expires = if dur > 0.0 {
            let deadline = now + dur;
            tx.wake_at(deadline);
            Some(deadline)
        } else {
            None
        };
        if let Some(ref k) = spec.key
            && let Some(existing) = self.items.iter_mut().find(|n| n.key.as_deref() == Some(k.as_str()))
        {
            existing.kind = spec.kind;
            existing.placement = spec.placement;
            existing.title = spec.title;
            existing.description = spec.description;
            existing.duration = dur;
            existing.expires_at = expires;
            existing.paused_remaining = None;
            existing.show_progress = spec.show_progress;
            existing.pause_on_hover = spec.pause_on_hover;
            existing.show_icon = spec.show_icon;
            existing.closable = spec.closable;
            existing.custom_icon = spec.custom_icon;
            existing.actions = spec.actions;
            existing.bg = spec.bg;
            return existing.id;
        }
        self.next_id += 1;
        let id = self.next_id;
        self.items.push(NotificationEntry {
            id,
            key: spec.key,
            kind: spec.kind,
            placement: spec.placement,
            title: spec.title,
            description: spec.description,
            duration: dur,
            expires_at: expires,
            paused_remaining: None,
            show_progress: spec.show_progress,
            pause_on_hover: spec.pause_on_hover,
            show_icon: spec.show_icon,
            closable: spec.closable,
            custom_icon: spec.custom_icon,
            actions: spec.actions,
            bg: spec.bg,
        });
        self.trim_to_max();
        id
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
            paused_remaining: None,
            show_progress: false,
            pause_on_hover: true,
            show_icon: true,
            closable: true,
            custom_icon: None,
            actions: None,
            bg: None,
        });
        self.trim_to_max();
    }

    /// Returns whether notification `id` is currently paused by pointer hover.
    pub fn is_hovered(&self, id: u64) -> bool {
        self.hovered_ids.0.borrow().contains(&id)
    }

    pub fn dismiss(&mut self, id: u64) {
        self.hovered_ids.0.borrow_mut().remove(&id);
        self.items.retain(|n| n.id != id);
    }

    pub fn dismiss_by_key(&mut self, key: &str) {
        self.items.retain(|n| n.key.as_deref() != Some(key));
        self.hovered_ids
            .0
            .borrow_mut()
            .retain(|id| self.items.iter().any(|n| n.id == *id));
    }

    pub fn destroy_all(&mut self) {
        self.hovered_ids.0.borrow_mut().clear();
        self.items.clear();
    }

    /// Advances notification expiry timers from `AppSpec::poll`, pausing countdown cleanly for
    /// hovered entries when `pause_on_hover == true` and settling to 0-FPS idle when paused/empty.
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        if self.items.is_empty() {
            self.hovered_ids.0.borrow_mut().clear();
            return false;
        }
        self.last_now = now;
        let hovered_snapshot = self.hovered_ids.0.borrow().clone();
        let mut next_deadline: Option<f64> = None;
        let mut has_progress = false;

        for item in &mut self.items {
            if item.duration <= 0.0 {
                continue;
            }
            if item.pause_on_hover && hovered_snapshot.contains(&item.id) {
                if item.paused_remaining.is_none() {
                    let rem = item
                        .expires_at
                        .map_or(item.duration, |due| (due - now).max(0.0));
                    item.paused_remaining = Some(rem);
                }
                item.expires_at = None;
                continue;
            }
            if let Some(rem) = item.paused_remaining.take() {
                item.expires_at = Some(now + rem);
            }
            let due = *item.expires_at.get_or_insert(now + item.duration);
            if due > now {
                next_deadline = Some(next_deadline.map_or(due, |d| d.min(due)));
                if item.show_progress {
                    has_progress = true;
                }
            }
        }

        let before = self.items.len();
        self.items.retain(|n| {
            n.duration <= 0.0
                || n.paused_remaining.is_some()
                || n.expires_at.is_none_or(|due| due > now)
        });
        self.hovered_ids
            .0
            .borrow_mut()
            .retain(|id| self.items.iter().any(|n| n.id == *id));

        if let Some(due) = next_deadline {
            let wake = if has_progress {
                (now + 0.08).min(due)
            } else {
                due
            };
            tx.wake_at(wake);
        }
        self.items.len() != before || (has_progress && !self.items.is_empty())
    }

    pub fn render<S: 'static>(&self, cx: &UiCtx, on_dismiss: fn(&mut S, u64)) {
        self.render_with_parts(cx, on_dismiss, &PartModifiers::new());
    }

    /// Renders active notifications with optional [`PartModifiers<NotificationPart>`].
    pub fn render_with_parts<S: 'static>(
        &self,
        cx: &UiCtx,
        on_dismiss: fn(&mut S, u64),
        parts: &PartModifiers<NotificationPart>,
    ) {
        if self.items.is_empty() {
            return;
        }
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let card_w = 384.0_f32.min((theme.viewport_width - 32.0).max(240.0));
        let sel_tint = theme.primary.base.alpha(0.22);

        for placement in NotificationPlacement::ALL {
            let group: Vec<&NotificationEntry> =
                self.items.iter().filter(|n| n.placement == placement).collect();
            if group.is_empty() {
                continue;
            }
            let stack_key = placement.stack_key();
            let exp_key = format!("{stack_key}-expanded");
            let is_stacked = self.stack.enabled && group.len() > self.stack.threshold;
            let expanded = !is_stacked
                || store
                    .get::<NotificationStackExpanded>(scope, &exp_key)
                    .is_some_and(|st| st.0);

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

            let mut stack = col()
                .key(stack_key)
                .gap(if is_stacked && !expanded { 6.0 } else { 16.0 });
            if is_stacked {
                let st_h = store.clone();
                let sc_h = scope.to_owned();
                let ek = exp_key;
                stack = stack.on_hover_change_any(move |inside, _tx| {
                    st_h.set(&sc_h, &ek, NotificationStackExpanded(inside));
                });
            }
            stack = match placement {
                NotificationPlacement::TopRight => stack.w(card_w).pin(None, Some(24.0), Some(24.0), None),
                NotificationPlacement::TopLeft => stack.w(card_w).pin(Some(24.0), Some(24.0), None, None),
                NotificationPlacement::Top => stack.items_center().pin(Some(0.0), Some(24.0), Some(0.0), None),
                NotificationPlacement::BottomRight => stack.w(card_w).pin(None, None, Some(24.0), Some(24.0)),
                NotificationPlacement::BottomLeft => stack.w(card_w).pin(Some(24.0), None, None, Some(24.0)),
                NotificationPlacement::Bottom => stack.items_center().pin(Some(0.0), None, Some(0.0), Some(24.0)),
            };

            let hidden_count = if is_stacked && !expanded {
                group.len().saturating_sub(self.stack.threshold)
            } else {
                0
            };
            let visible_group = if hidden_count > 0 {
                &group[hidden_count..]
            } else {
                &group[..]
            };

            for (idx, item) in visible_group.iter().enumerate() {
                let id = item.id;
                let mut header_row = row().w_full().gap(12.0).items_start();
                if item.show_icon {
                    let ic = if let Some(ref src) = item.custom_icon {
                        src.render(cx, 24.0, notice_color(item.kind, theme))
                    } else {
                        build_notice_icon(item.kind, 24.0, cx)
                    };
                    header_row = header_row.child(parts.apply_part(NotificationPart::Icon, ic, theme));
                }
                let title_el = parts.apply_part(
                    NotificationPart::Title,
                    text(item.title.clone())
                        .font(theme.font_lg())
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint)
                        .wrap(),
                    theme,
                );
                let mut text_col = col().grow(1.0).min_w(0.0).selection_group(true).gap(8.0).child(title_el);
                if !item.description.is_empty() {
                    let desc_el = parts.apply_part(
                        NotificationPart::Description,
                        text(item.description.clone())
                            .font(theme.font_base())
                            .color(theme.color_text)
                            .selectable(true)
                            .selection_color(sel_tint)
                            .wrap(),
                        theme,
                    );
                    text_col = text_col.child(desc_el);
                }
                if is_stacked && !expanded && idx == 0 && hidden_count > 0 {
                    text_col = text_col.child(
                        text(format!("+{hidden_count} more notifications"))
                            .font(theme.font_sm())
                            .color(theme.color_text_tertiary),
                    );
                }
                header_row = header_row.child(text_col);
                if item.closable {
                    let close_btn = el()
                        .key(format!("antd-notif-close-{id}"))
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
                                .build(cx),
                        );
                    header_row = header_row.child(parts.apply_part(
                        NotificationPart::CloseButton,
                        close_btn,
                        theme,
                    ));
                }

                let mut card = col()
                    .key(format!("antd-notif-{id}"))
                    .role("alert")
                    .w(card_w)
                    .px(24.0)
                    .py(20.0)
                    .gap(12.0)
                    .radius(theme.border_radius_lg)
                    .fill(item.bg.unwrap_or(theme.color_bg_elevated))
                    .transition(motion)
                    .child(header_row);

                if item.pause_on_hover && item.duration > 0.0 {
                    let hov = self.hovered_ids.0.clone();
                    card = card.on_hover_change_any(move |inside, _tx| {
                        let mut set = hov.borrow_mut();
                        if inside {
                            set.insert(id);
                        } else {
                            set.remove(&id);
                        }
                    });
                }

                if let Some(ref actions_slot) = item.actions {
                    let act_row = row().w_full().justify_end().child(actions_slot.render_el(cx));
                    card = card.child(parts.apply_part(NotificationPart::Actions, act_row, theme));
                }

                if item.show_progress && item.duration > 0.0 {
                    let frac = if let Some(rem) = item.paused_remaining {
                        (rem / item.duration).clamp(0.0, 1.0) as f32
                    } else {
                        match item.expires_at {
                            Some(due) => ((due - self.last_now) / item.duration).clamp(0.0, 1.0) as f32,
                            None => 1.0,
                        }
                    };
                    let bar_el = parts.apply_part(
                        NotificationPart::ProgressBar,
                        el().w_frac(frac).h(2.0).radius(1.0).linear_gradient(
                            std::f32::consts::FRAC_PI_2,
                            &[
                                (0.0, theme.primary.border_hover),
                                (1.0, theme.primary.base),
                            ],
                        ),
                        theme,
                    );
                    let track = parts.apply_part(
                        NotificationPart::ProgressTrack,
                        el().key(format!("antd-notif-prog-{id}"))
                            .pin(
                                Some(theme.border_radius_lg),
                                None,
                                Some(theme.border_radius_lg),
                                Some(0.0),
                            )
                            .h(2.0)
                            .radius(1.0)
                            .fill(theme.color_fill_tertiary)
                            .clip_soft(0.0)
                            .child(bar_el),
                        theme,
                    );
                    card = card.child(track);
                }

                if is_stacked && !expanded && idx + 1 < visible_group.len() {
                    let depth = (visible_group.len() - 1 - idx) as f32;
                    card = card
                        .scale((1.0 - depth * 0.03).max(0.88))
                        .opacity((1.0 - depth * 0.14).max(0.6));
                }

                if theme.dark {
                    card = card.border(1.0, theme.color_border_secondary);
                }
                card = theme.apply_shadow(card, &theme.box_shadow);
                card = parts.apply_part(NotificationPart::Card, card, theme);
                stack = stack.child(card);
            }
            let stack = parts.apply_part(NotificationPart::Stack, stack, theme);
            cx.push_notification(stack);
        }
    }
}
