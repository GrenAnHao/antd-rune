//! Ant Design `Alert` feedback banner (`Success`, `Info`, `Warning`, `Error`, `Outlined`/`Filled`,
//! `description`, `banner`, custom `IconSource`, `action`, `closable` with `smooth_close`
//! fixed-topology height collapse, `loop_banner` auto-cycling / marquee, `AlertErrorBoundary`,
//! `custom-title-alignment`, and `AlertPart`).

use rune::{Anim, AnimExt, Cursor, Curve, Easing, El, LoopSpec, Transition, col, el, row, text};

use crate::context::UiCtx;
use crate::general::Button;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, MotionPrimitives, PartModifiers, Slot};
use crate::theme::AntTheme;

/// Semantic sub-parts of [`Alert`] customizable via [`PartModifiers<AlertPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AlertPart {
    Root,
    Icon,
    Content,
    Title,
    Description,
    Action,
    CloseButton,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct AlertClosedState(bool);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct AlertLoopState {
    index: usize,
    paused: bool,
    booted: bool,
    armed: bool,
    parity: bool,
    seq: u64,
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
    open: Option<bool>,
    alert_type: AlertType,
    explicit_type: bool,
    variant: AlertVariant,
    message: Slot,
    description: Option<Slot>,
    show_icon: Option<bool>,
    custom_icon: Option<El>,
    icon_source: Option<IconSource>,
    banner: bool,
    closable: bool,
    smooth_close: bool,
    first_line_aligned: bool,
    marquee: bool,
    pause_on_hover: bool,
    loop_items: Option<Vec<String>>,
    loop_interval_secs: f32,
    close_icon: Option<El>,
    close_text: Option<String>,
    action: Option<El>,
    on_close: Option<rune::TxHandler>,
    parts: PartModifiers<AlertPart>,
}

impl Alert {
    pub fn new(message: impl Into<Slot>) -> Self {
        Self {
            key: None,
            open: None,
            alert_type: AlertType::Info,
            explicit_type: false,
            variant: AlertVariant::Outlined,
            message: message.into(),
            description: None,
            show_icon: None,
            custom_icon: None,
            icon_source: None,
            banner: false,
            closable: false,
            smooth_close: false,
            first_line_aligned: false,
            marquee: false,
            pause_on_hover: true,
            loop_items: None,
            loop_interval_secs: 3.0,
            close_icon: None,
            close_text: None,
            action: None,
            on_close: None,
            parts: PartModifiers::new(),
        }
    }

    /// Creates an auto-cycling banner `Alert` that rotates through `items` every `interval_secs`
    /// and pauses on pointer hover (`alert/demo/loop-banner.tsx`).
    pub fn loop_banner(
        key: impl Into<String>,
        items: Vec<String>,
        interval_secs: f32,
    ) -> Self {
        let first = items.first().cloned().unwrap_or_default();
        Self::new(first)
            .key(key)
            .banner(true)
            .loop_items(items, interval_secs)
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn title(mut self, title: impl Into<Slot>) -> Self { self.message = title.into(); self }
    pub fn alert_type(mut self, ty: AlertType) -> Self { self.alert_type = ty; self.explicit_type = true; self }
    pub fn info(self) -> Self { self.alert_type(AlertType::Info) }
    pub fn success(self) -> Self { self.alert_type(AlertType::Success) }
    pub fn warning(self) -> Self { self.alert_type(AlertType::Warning) }
    pub fn error(self) -> Self { self.alert_type(AlertType::Error) }
    pub fn variant(mut self, variant: AlertVariant) -> Self { self.variant = variant; self }
    pub fn filled(mut self) -> Self { self.variant = AlertVariant::Filled; self }
    pub fn description(mut self, desc: impl Into<Slot>) -> Self { self.description = Some(desc.into()); self }
    pub fn show_icon(mut self, show: bool) -> Self { self.show_icon = Some(show); self }
    pub fn icon(mut self, icon: El) -> Self { self.custom_icon = Some(icon); self.show_icon = Some(true); self }
    pub fn icon_source(mut self, icon: impl Into<IconSource>) -> Self { self.icon_source = Some(icon.into()); self.show_icon = Some(true); self }
    pub fn closable(mut self, closable: bool) -> Self { self.closable = closable; self }

    /// Collapses the banner smoothly using fixed-topology [`MotionPrimitives::animated_disclosure_box`]
    /// when closed (`alert/demo/smooth-closed.tsx`).
    pub fn smooth_close(mut self, smooth: bool) -> Self { self.smooth_close = smooth; self }

    /// Aligns leading icon, actions, and close button to the first line of wrapped titles
    /// (`alert/demo/custom-title-alignment.tsx`).
    pub fn first_line_aligned(mut self, aligned: bool) -> Self { self.first_line_aligned = aligned; self }

    /// Enables marquee sliding motion inside a clipped banner container (`alert/demo/loop-banner.tsx`).
    pub fn marquee(mut self, marquee: bool) -> Self { self.marquee = marquee; self }

    /// Pauses marquee/loop cycling while pointer hovers over the banner (default `true`).
    pub fn pause_on_hover(mut self, pause: bool) -> Self { self.pause_on_hover = pause; self }

    /// Configures rotating multi-message items with interval duration in seconds.
    pub fn loop_items(mut self, items: Vec<String>, interval_secs: f32) -> Self {
        if !items.is_empty() {
            self.loop_items = Some(items);
        }
        self.loop_interval_secs = interval_secs.clamp(0.2, 60.0);
        self
    }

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

    pub fn parts(mut self, parts: PartModifiers<AlertPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn map_part(mut self, part: AlertPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let is_open = if let Some(explicit) = self.open {
            explicit
        } else if self.closable && self.on_close.is_none() {
            if let Some(ref k) = self.key {
                !store
                    .get::<AlertClosedState>(scope, k)
                    .is_some_and(|st| st.0)
            } else {
                true
            }
        } else {
            true
        };

        if !self.smooth_close && !is_open {
            if let Some(ref k) = self.key {
                return el().key(format!("{k}-closed")).w(0.0).h(0.0);
            }
            return el().w(0.0).h(0.0);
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

        let loop_key = format!("{}/loop", self.key.as_deref().unwrap_or("alert"));
        let mut loop_timer: Option<El> = None;
        let mut loop_paused = false;
        let msg_slot = if let Some(ref items) = self.loop_items {
            let prev = store.get::<AlertLoopState>(scope, &loop_key).unwrap_or_default();
            loop_paused = prev.paused;
            let idx = prev.index % items.len();
            if items.len() > 1 && theme.motion && !prev.paused {
                let st_t = store.clone();
                let sc_t = scope.to_owned();
                let lk_t = loop_key.clone();
                let count = items.len();
                let token = prev.seq.max(1);
                let at_frame0 = !prev.booted && store.current_epoch() == 0;
                if at_frame0 {
                    store.update(scope, &loop_key, AlertLoopState::default, |st| {
                        st.booted = true;
                    });
                }
                let target_op = if prev.armed && prev.parity { 1.0 } else { 0.0 };
                let mut timer = el()
                    .key(format!("{loop_key}/timer"))
                    .pin(Some(0.0), Some(0.0), None, None)
                    .w(0.0)
                    .h(0.0)
                    .inert()
                    .a11y_hidden()
                    .animated_changes()
                    .transition(Transition::none())
                    .opacity(target_op);
                if at_frame0 {
                    timer = timer.opacity_motion(Anim::INSTANT);
                } else if !prev.armed {
                    let st_m = store.clone();
                    let sc_m = scope.to_owned();
                    let lk_m = loop_key.clone();
                    let arm = el()
                        .key(format!("{loop_key}/arm"))
                        .w(0.0)
                        .h(0.0)
                        .inert()
                        .a11y_hidden()
                        .on_mount_any(move |tx| {
                            let mut started = false;
                            st_m.update(&sc_m, &lk_m, AlertLoopState::default, |st| {
                                st.booted = true;
                                if !st.armed {
                                    st.armed = true;
                                    st.parity = true;
                                    st.seq = st.seq.wrapping_add(1).max(1);
                                    started = true;
                                }
                            });
                            if started {
                                tx.animated();
                            }
                        });
                    timer = timer.opacity_motion(Anim::INSTANT).child(arm);
                } else {
                    timer = timer
                        .opacity_motion(
                            Curve::tween(self.loop_interval_secs, Easing::LINEAR).completion(token),
                        )
                        .on_anim_complete_handler(move |_, tok, finished, tx| {
                            let mut advanced = false;
                            st_t.update(&sc_t, &lk_t, AlertLoopState::default, |st| {
                                if finished && tok == st.seq.max(1) && !st.paused {
                                    st.index = (st.index + 1) % count;
                                    st.parity = !st.parity;
                                    st.seq = st.seq.wrapping_add(1).max(1);
                                    advanced = true;
                                }
                            });
                            if advanced {
                                tx.animated();
                            }
                        });
                }
                loop_timer = Some(timer);
            } else if prev.armed {
                store.update(scope, &loop_key, AlertLoopState::default, |st| {
                    st.booted = true;
                    st.armed = false;
                });
            }
            Slot::Text(items[idx].clone())
        } else {
            self.message
        };

        let title_el = match msg_slot {
            Slot::Text(s) => {
                let mut t = text(s)
                    .font(if has_desc { theme.font_lg() } else { theme.font_base() })
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint);
                if self.marquee {
                    if theme.motion && !loop_paused {
                        t = t.looping(LoopSpec::slide(8.0, [0.45, 0.0], [-0.45, 0.0]));
                    }
                    el().w_full().clip_soft(0.0).child(t)
                } else {
                    t.wrap()
                }
            }
            Slot::Custom { render, .. } => render(cx),
        };
        let title_el = self.parts.apply_part(AlertPart::Title, title_el, theme);

        let mut body = col()
            .grow(1.0)
            .min_w(0.0)
            .selection_group(true)
            .gap(8.0)
            .child(title_el);
        if let Some(desc_slot) = self.description {
            let desc_el = match desc_slot {
                Slot::Text(desc) => text(desc)
                    .font(theme.font_base())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
                Slot::Custom { render, .. } => render(cx),
            };
            body = body.child(self.parts.apply_part(AlertPart::Description, desc_el, theme));
        }
        let body = self.parts.apply_part(AlertPart::Content, body, theme);

        let mut box_row = row()
            .role("alert")
            .w_full()
            .px(if has_desc { 24.0 } else { 12.0 })
            .py(if has_desc { 20.0 } else { 8.0 })
            .gap(if has_desc { 12.0 } else { 8.0 })
            .fill(ramp.bg)
            .radius(if self.banner { 0.0 } else { theme.border_radius_lg });
        box_row = if has_desc || self.first_line_aligned {
            box_row.items_start()
        } else {
            box_row.center_y()
        };
        if !self.smooth_close
            && let Some(key) = &self.key
        {
            box_row = box_row.key(key.clone());
        }
        if !self.banner && self.variant == AlertVariant::Outlined {
            box_row = box_row.border(1.0, ramp.border);
        }
        if show_icon {
            let ic_sz = if has_desc { 24.0 } else { 16.0 };
            let mut ic = if let Some(src) = self.icon_source {
                src.render(cx, ic_sz, ramp.base)
            } else if let Some(custom) = self.custom_icon {
                custom
            } else {
                AntIcon::new(glyph).size(ic_sz).color(ramp.base).build(cx)
            };
            if self.first_line_aligned {
                ic = el().pt(3.0).child(ic);
            }
            box_row = box_row.child(self.parts.apply_part(AlertPart::Icon, ic, theme));
        }
        box_row = box_row.child(body);
        if let Some(act) = self.action {
            let act_el = self.parts.apply_part(AlertPart::Action, act, theme);
            box_row = box_row.child(act_el);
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
                    .build(cx)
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
            } else if let Some(ref k) = self.key {
                let store_close = store.clone();
                let scope_close = scope.to_owned();
                let k_close = k.clone();
                close_btn = close_btn.on_press(rune::TxHandler::any(move |_| {
                    store_close.set(&scope_close, &k_close, AlertClosedState(true));
                }));
            }
            box_row = box_row.child(self.parts.apply_part(AlertPart::CloseButton, close_btn, theme));
        }
        if let Some(timer) = loop_timer {
            box_row = box_row.child(timer);
        }
        if self.pause_on_hover && (self.marquee || self.loop_items.is_some()) {
            let st_p = store.clone();
            let sc_p = scope.to_owned();
            let lk_p = loop_key;
            box_row = box_row.on_hover_change_any(move |inside, _| {
                st_p.update(&sc_p, &lk_p, AlertLoopState::default, |st| {
                    st.paused = inside;
                });
            });
        }

        let built = if self.smooth_close {
            let mut wrap = MotionPrimitives::animated_disclosure_box(box_row, is_open, theme);
            if let Some(ref k) = self.key {
                wrap = wrap.key(k.clone());
            }
            wrap
        } else {
            box_row
        };
        let root = self.parts.apply_part(AlertPart::Root, built, theme);
        self.parts.apply_root(root, theme)
    }
}

/// Interactive error-boundary wrapper (`Alert::ErrorBoundary` equivalent, `alert/demo/error-boundary.tsx`).
pub struct AlertErrorBoundary {
    key: String,
    error_message: Option<String>,
    title: String,
    reset_label: String,
    child: El,
    on_reset: Option<rune::TxHandler>,
}

impl AlertErrorBoundary {
    pub fn new(key: impl Into<String>, error_message: Option<String>, child: El) -> Self {
        Self {
            key: key.into(),
            error_message,
            title: "Something went wrong".into(),
            reset_label: "Reset".into(),
            child,
            on_reset: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self { self.title = title.into(); self }
    pub fn reset_label(mut self, label: impl Into<String>) -> Self { self.reset_label = label.into(); self }

    pub fn on_reset<S: 'static>(mut self, f: impl Fn(&mut S, &mut rune::Tx) + 'static) -> Self {
        self.on_reset = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        if let Some(err) = self.error_message {
            let mut alert = Alert::new(self.title)
                .key(format!("{}/error", self.key))
                .error()
                .show_icon(true)
                .description(err);
            if let Some(rst) = self.on_reset {
                alert = alert.action(
                    Button::new(self.reset_label)
                        .key(format!("{}/reset", self.key))
                        .size(crate::types::ComponentSize::Small)
                        .on_press_handler(rst)
                        .build(cx),
                );
            }
            alert.build(cx)
        } else {
            el().key(self.key).w_full().child(self.child)
        }
    }
}
