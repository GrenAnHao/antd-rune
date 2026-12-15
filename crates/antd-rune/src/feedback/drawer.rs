//! Ant Design `Drawer` edge-docked panel (`Right`, `Left`, `Top`, `Bottom`, `Default`/`Large`
//! presets, `extra`, `footer`, `closable` placement, `mask`/`maskClosable`, `loading` skeleton,
//! edge-drag `resizable` width/height, `multi-level-drawer` parent push offset, container-scoped
//! `render_in_current`, `MotionPrimitives::drawer_transition`, and `DrawerPart`).

use std::rc::Rc;

use rune::{Anim, Cursor, DragHandler, El, ScrollSpec, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::feedback::modal::ModalMaskStyle;
use crate::feedback::skeleton::Skeleton;
use crate::feedback::watermark::inherited_watermark;
use crate::icons::AntIcon;
use crate::primitives::{DragOutcome, DragSession, MotionPrimitives, PartModifiers, Slot};
use crate::theme::AntTheme;

/// Semantic sub-parts of [`Drawer`] customizable via [`PartModifiers<DrawerPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DrawerPart {
    Mask,
    Panel,
    ResizeHandle,
    Header,
    Title,
    CloseButton,
    Extra,
    Body,
    Footer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrawerPlacement {
    #[default]
    Right,
    Left,
    Top,
    Bottom,
}

/// Official Ant Design preset widths/heights (`Default = 378px`, `Large = 736px`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrawerSize {
    #[default]
    Default,
    Large,
}

impl DrawerSize {
    pub const fn px(self) -> f32 {
        match self {
            Self::Default => 378.0,
            Self::Large => 736.0,
        }
    }
}

/// Close button placement inside `Drawer` header (official Ant Design v5.28+ `closable.placement`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrawerClosePlacement {
    #[default]
    Start,
    End,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct DrawerResizeState {
    prop_size: f32,
    placement: DrawerPlacement,
    size: f32,
    dragging: bool,
    viewport_h: Option<f32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct DrawerPushState {
    child_open: bool,
    distance: f32,
}

/// Callback invoked when edge-drag resizing updates [`Drawer`] size (`f32` logical px).
pub type DrawerResizeFn = Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>;

/// Edge-docked `Drawer` panel mounted into `UiCtx` modal overlay tier (or inline container when
/// `.render_in_current(true)` is enabled).
pub struct Drawer {
    key: String,
    open: bool,
    title: Slot,
    placement: DrawerPlacement,
    size: f32,
    body_padding: f32,
    closable: bool,
    close_placement: DrawerClosePlacement,
    close_aria_label: Option<String>,
    mask_style: ModalMaskStyle,
    mask_closable: bool,
    keyboard: bool,
    loading: bool,
    resizable: bool,
    resize_min: f32,
    resize_max: f32,
    pushed: bool,
    push_distance: f32,
    parent_key: Option<String>,
    render_in_current: bool,
    container_key: Option<String>,
    extra: Option<El>,
    footer: Option<El>,
    focus_return_key: Option<String>,
    content: El,
    on_close: Option<rune::TxHandler>,
    on_resize: Option<DrawerResizeFn>,
    parts: PartModifiers<DrawerPart>,
}

impl Drawer {
    pub fn new(key: impl Into<String>, open: bool, title: impl Into<Slot>, content: El) -> Self {
        Self {
            key: key.into(),
            open,
            title: title.into(),
            placement: DrawerPlacement::Right,
            size: DrawerSize::Default.px(),
            body_padding: 24.0,
            closable: true,
            close_placement: DrawerClosePlacement::Start,
            close_aria_label: None,
            mask_style: ModalMaskStyle::Dimmed,
            mask_closable: true,
            keyboard: true,
            loading: false,
            resizable: false,
            resize_min: 200.0,
            resize_max: 960.0,
            pushed: false,
            push_distance: 180.0,
            parent_key: None,
            render_in_current: false,
            container_key: None,
            extra: None,
            footer: None,
            focus_return_key: None,
            content,
            on_close: None,
            on_resize: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn placement(mut self, placement: DrawerPlacement) -> Self { self.placement = placement; self }
    pub fn size(mut self, px: f32) -> Self { self.size = px.max(200.0); self }
    pub fn preset_size(mut self, preset: DrawerSize) -> Self { self.size = preset.px(); self }
    pub fn body_padding(mut self, px: f32) -> Self { self.body_padding = px.max(0.0); self }
    pub fn closable(mut self, closable: bool) -> Self { self.closable = closable; self }
    pub fn close_placement(mut self, place: DrawerClosePlacement) -> Self { self.close_placement = place; self }
    pub fn close_aria_label(mut self, label: impl Into<String>) -> Self { self.close_aria_label = Some(label.into()); self }

    pub fn mask(mut self, mask: bool) -> Self {
        self.mask_style = if mask {
            if matches!(self.mask_style, ModalMaskStyle::Blur(_)) {
                self.mask_style
            } else {
                ModalMaskStyle::Dimmed
            }
        } else {
            ModalMaskStyle::None
        };
        self
    }

    pub fn mask_blur(mut self, blur: bool) -> Self {
        self.mask_style = if blur {
            ModalMaskStyle::Blur(8.0)
        } else {
            ModalMaskStyle::Dimmed
        };
        self
    }

    pub fn mask_style(mut self, style: ModalMaskStyle) -> Self {
        self.mask_style = style;
        self
    }

    pub fn mask_closable(mut self, closable: bool) -> Self { self.mask_closable = closable; self }
    pub fn keyboard(mut self, keyboard: bool) -> Self { self.keyboard = keyboard; self }
    pub fn loading(mut self, loading: bool) -> Self { self.loading = loading; self }

    /// Enables 1:1 edge-drag resizing with Escape rollback (`drawer/demo/resizable.tsx`).
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Configures `[min, max]` bounds (in logical px) for edge-drag resizing and enables resizing.
    pub fn resizable_range(mut self, min_px: f32, max_px: f32) -> Self {
        self.resizable = true;
        self.resize_min = min_px.max(120.0);
        self.resize_max = max_px.max(self.resize_min);
        self
    }

    /// Callback invoked on edge-drag resize updates (`onResize`).
    pub fn on_resize<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_resize = Some(Rc::new(move |s, sz, tx| {
            f(s.downcast::<S>(), sz, tx);
        }));
        self
    }

    /// Explicitly marks this drawer as pushed by an active child drawer (`180px` default offset).
    pub fn pushed(mut self, pushed: bool) -> Self {
        self.pushed = pushed;
        self
    }

    /// Sets multi-level push offset distance in logical points (default `180.0`).
    pub fn push_distance(mut self, px: f32) -> Self {
        self.push_distance = px.max(0.0);
        self
    }

    /// Links this child drawer to a parent drawer `key` so opening automatically shifts the parent
    /// (`drawer/demo/multi-level-drawer.tsx`).
    pub fn parent_key(mut self, parent_drawer_key: impl Into<String>) -> Self {
        self.parent_key = Some(parent_drawer_key.into());
        self
    }

    /// Renders this drawer inside its immediate container element (`getContainer={false}`) rather
    /// than the root modal overlay tier (`drawer/demo/render-in-current.tsx`).
    pub fn render_in_current(mut self, current: bool) -> Self {
        self.render_in_current = current;
        self
    }

    /// Scopes modal isolation to `host_key` (`El::modal_scope`) when `render_in_current(true)` is active.
    pub fn container_key(mut self, host_key: impl Into<String>) -> Self {
        self.render_in_current = true;
        self.container_key = Some(host_key.into());
        self
    }

    pub fn extra(mut self, extra: El) -> Self { self.extra = Some(extra); self }
    pub fn footer(mut self, footer: El) -> Self { self.footer = Some(footer); self }
    pub fn focus_return(mut self, trigger_key: impl Into<String>) -> Self {
        self.focus_return_key = Some(trigger_key.into());
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    /// Attaches a [`PartModifiers<DrawerPart>`] collection for customizing sub-part elements.
    pub fn parts(mut self, parts: PartModifiers<DrawerPart>) -> Self {
        self.parts = parts;
        self
    }

    /// Appends a modifier targeting a specific [`DrawerPart`].
    pub fn map_part(mut self, part: DrawerPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let store = cx.store();
        let scope = cx.scope();

        if let Some(ref pkey) = self.parent_key {
            store.set(
                scope,
                &format!("{pkey}/push"),
                DrawerPushState {
                    child_open: self.open,
                    distance: self.push_distance,
                },
            );
        }

        if !self.open {
            if self.render_in_current {
                return el()
                    .key(format!("{}/local-host", self.key))
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .clip_soft(0.0)
                    .inert()
                    .animated_changes();
            }
            return el();
        }

        let theme = cx.theme();
        let close_label = self
            .close_aria_label
            .unwrap_or_else(|| cx.locale().drawer.close_aria_label.clone());
        let sel_tint = theme.primary.base.alpha(0.22);
        let drawer_tr = MotionPrimitives::drawer_transition(self.placement, theme);

        let resize_key = format!("{}/resize", self.key);
        let stored_resize = store.get::<DrawerResizeState>(scope, &resize_key);
        let max_bounds = match self.placement {
            DrawerPlacement::Right | DrawerPlacement::Left => {
                self.resize_max.min((theme.viewport_width - 24.0).max(self.resize_min))
            }
            DrawerPlacement::Top | DrawerPlacement::Bottom => {
                let vp_h = stored_resize
                    .and_then(|st| st.viewport_h)
                    .unwrap_or_else(|| (theme.viewport_width * 0.75).max(self.resize_min));
                self.resize_max.min((vp_h - 24.0).max(self.resize_min))
            }
        };
        let eff_size = if !self.resizable {
            self.size
        } else {
            match stored_resize {
                Some(st)
                    if (st.prop_size - self.size).abs() <= 0.1
                        && st.placement == self.placement =>
                {
                    st.size.clamp(self.resize_min, max_bounds)
                }
                _ => {
                    let init = self.size.clamp(self.resize_min, max_bounds);
                    store.set(
                        scope,
                        &resize_key,
                        DrawerResizeState {
                            prop_size: self.size,
                            placement: self.placement,
                            size: init,
                            dragging: false,
                            viewport_h: stored_resize.and_then(|s| s.viewport_h),
                        },
                    );
                    init
                }
            }
        };

        let close_btn = self.closable.then(|| {
            let mut btn = el()
                .key(format!("{}/close", self.key))
                .role("button")
                .label(close_label)
                .w(24.0)
                .h(24.0)
                .center()
                .radius(theme.border_radius_sm)
                .hover_group_pointer()
                .hover_fill(theme.color_bg_text_hover)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .child(
                    AntIcon::new(&crate::icons::CLOSE)
                        .size(14.0)
                        .color(theme.color_text_tertiary)
                        .group_color(theme.color_text)
                        .build(cx),
                );
            if let Some(ch) = self.on_close.clone() {
                btn = btn.on_press(ch);
            }
            self.parts.apply_part(DrawerPart::CloseButton, btn, theme)
        });

        let title_empty = match &self.title {
            Slot::Text(s) => s.is_empty(),
            Slot::Custom { .. } => false,
        };
        let show_header = self.closable || !title_empty || self.extra.is_some();
        let header_opt = show_header.then(|| {
            let title_el = match self.title {
                Slot::Text(s) => text(s)
                    .key(format!("{}/title", self.key))
                    .grow(1.0)
                    .min_w(0.0)
                    .font(theme.font_lg_strong())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint),
                Slot::Custom { render, .. } => render(cx).key(format!("{}/title", self.key)),
            };
            let title_el = self.parts.apply_part(DrawerPart::Title, title_el, theme);
            let extra_el = self
                .extra
                .map(|e| self.parts.apply_part(DrawerPart::Extra, e, theme));
            let mut hdr = row()
                .w_full()
                .px(24.0)
                .py(16.0)
                .gap(8.0)
                .center_y()
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);
            match self.close_placement {
                DrawerClosePlacement::Start => {
                    hdr = hdr.children(close_btn).child(title_el).children(extra_el);
                }
                DrawerClosePlacement::End => {
                    hdr = hdr.child(title_el).children(extra_el).children(close_btn);
                }
            }
            self.parts.apply_part(DrawerPart::Header, hdr, theme)
        });

        let body_content = if self.loading {
            Skeleton::new().active(true).rows(4).build(cx)
        } else {
            self.content
        };
        let body = self.parts.apply_part(
            DrawerPart::Body,
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .padding(self.body_padding)
                .selection_group(true)
                .frame_motion(Anim::INSTANT)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(body_content),
            theme,
        );

        let mut panel = col()
            .key(self.key.clone())
            .role("dialog")
            .labelled_by(format!("{}/title", self.key))
            .fill(theme.color_bg_elevated)
            .children(header_opt)
            .child(body);

        if let Some(ftr) = self.footer {
            let ftr_wrap = self.parts.apply_part(
                DrawerPart::Footer,
                el().w_full()
                    .px(16.0)
                    .py(10.0)
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split)
                    .child(ftr),
                theme,
            );
            panel = panel.child(ftr_wrap);
        }
        if let Some(wm) = inherited_watermark(cx) {
            panel = panel
                .clip_soft(0.0)
                .child(wm.build_overlay(cx, &PartModifiers::new()));
        }
        if theme.dark {
            let sides = match self.placement {
                DrawerPlacement::Right => [0.0, 0.0, 0.0, 1.0],
                DrawerPlacement::Left => [0.0, 1.0, 0.0, 0.0],
                DrawerPlacement::Top => [0.0, 0.0, 1.0, 0.0],
                DrawerPlacement::Bottom => [1.0, 0.0, 0.0, 0.0],
            };
            panel = panel.border_sides(sides, theme.color_border_secondary);
        }
        panel = theme.apply_shadow(panel, &theme.box_shadow);

        let horiz_w = if self.render_in_current {
            eff_size
        } else {
            eff_size.min((theme.viewport_width - 24.0).max(200.0))
        };
        panel = match self.placement {
            DrawerPlacement::Right => panel.w(horiz_w).h_full().pin(None, Some(0.0), Some(0.0), Some(0.0)),
            DrawerPlacement::Left => panel.w(horiz_w).h_full().pin(Some(0.0), Some(0.0), None, Some(0.0)),
            DrawerPlacement::Top => panel.w_full().h(eff_size).pin(Some(0.0), Some(0.0), Some(0.0), None),
            DrawerPlacement::Bottom => panel.w_full().h(eff_size).pin(Some(0.0), None, Some(0.0), Some(0.0)),
        };

        if self.resizable {
            let (base_session, reversed, cursor) = match self.placement {
                DrawerPlacement::Right => (DragSession::horizontal(), true, Cursor::ResizeEw),
                DrawerPlacement::Left => (DragSession::horizontal(), false, Cursor::ResizeEw),
                DrawerPlacement::Top => (DragSession::vertical(), false, Cursor::ResizeNs),
                DrawerPlacement::Bottom => (DragSession::vertical(), true, Cursor::ResizeNs),
            };
            let session = base_session
                .range(self.resize_min, max_bounds)
                .reversed(reversed);
            let st_r = store.clone();
            let sc_r = scope.to_owned();
            let rk_r = resize_key.clone();
            let on_resize_cb = self.on_resize.clone();
            let prop_sz = self.size;
            let place = self.placement;

            let handle_base = match self.placement {
                DrawerPlacement::Right => el().pin(Some(-4.0), Some(0.0), None, Some(0.0)).w(8.0),
                DrawerPlacement::Left => el().pin(None, Some(0.0), Some(-4.0), Some(0.0)).w(8.0),
                DrawerPlacement::Top => el().pin(Some(0.0), None, Some(0.0), Some(-4.0)).h(8.0),
                DrawerPlacement::Bottom => el().pin(Some(0.0), Some(-4.0), Some(0.0), None).h(8.0),
            };
            let handle = handle_base
                .key(format!("{}/resize-handle", self.key))
                .cursor(cursor)
                .hover_fill(theme.primary.base.alpha(0.25))
                .on_drag_handler(DragHandler::from_erased(move |mut s, d, tx| {
                    let prev_st = st_r.get::<DrawerResizeState>(&sc_r, &rk_r);
                    let cur_sz = prev_st.map_or(eff_size, |st| st.size);
                    let outcome = session.step_delta(d, cur_sz, 1.0);
                    let next_sz = outcome.value();
                    let still_dragging = matches!(outcome, DragOutcome::Start(_) | DragOutcome::Move(_));
                    st_r.set(
                        &sc_r,
                        &rk_r,
                        DrawerResizeState {
                            prop_size: prop_sz,
                            placement: place,
                            size: next_sz,
                            dragging: still_dragging,
                            viewport_h: prev_st.and_then(|p| p.viewport_h),
                        },
                    );
                    if let Some(cb) = &on_resize_cb {
                        cb(s.reborrow(), next_sz, tx);
                    }
                }));
            panel = panel
                .child(self.parts.apply_part(DrawerPart::ResizeHandle, handle, theme))
                .frame_motion(Anim::INSTANT);
        }

        // Multi-level drawer push offset (explicit `.pushed(true)` OR child drawer linking `.parent_key(...)`).
        let child_push = store
            .get::<DrawerPushState>(scope, &format!("{}/push", self.key))
            .filter(|st| st.child_open)
            .map(|st| st.distance);
        let push_px = if let Some(d) = child_push {
            d
        } else if self.pushed {
            self.push_distance
        } else {
            0.0
        };
        if push_px > 0.0 || self.parent_key.is_some() || self.pushed {
            let (ox, oy) = match self.placement {
                DrawerPlacement::Right => (-push_px, 0.0),
                DrawerPlacement::Left => (push_px, 0.0),
                DrawerPlacement::Top => (0.0, push_px),
                DrawerPlacement::Bottom => (0.0, -push_px),
            };
            panel = panel
                .offset(ox, oy)
                .offset_motion(MotionPrimitives::slide_anim(theme));
        }

        panel = drawer_tr.apply_panel(panel);
        if let Some(ret) = self.focus_return_key {
            panel = panel.focus_return(ret);
        }
        let has_mask = !matches!(self.mask_style, ModalMaskStyle::None);
        let apply_modal_isolation = !self.render_in_current || self.container_key.is_some();
        if apply_modal_isolation {
            if let Some(ch) = self.on_close.clone() {
                if self.keyboard {
                    panel = panel
                        .modal_handler(has_mask && self.mask_closable, ch.clone())
                        .on_escape_handler(ch);
                } else {
                    panel = panel.modal_trap();
                }
            } else {
                panel = panel.modal_trap();
            }
            if let Some(hk) = &self.container_key {
                panel = panel.modal_scope(hk.clone());
            }
        } else if self.keyboard
            && let Some(ch) = self.on_close.clone()
        {
            panel = panel.on_escape_handler(ch);
        }
        panel = self.parts.apply_part(DrawerPart::Panel, panel, theme);

        let overlay = if has_mask || self.render_in_current {
            let mut backdrop = el()
                .key(format!("{}/mask", self.key))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
            if self.resizable {
                let st_vh = store.clone();
                let sc_vh = scope.to_owned();
                let rk_vh = resize_key;
                let prop_sz = self.size;
                let place = self.placement;
                backdrop = backdrop.on_layout_any(move |rect, tx| {
                    let h = (rect[3] - rect[1]).max(0.0);
                    if h > 0.0 {
                        st_vh.update(
                            &sc_vh,
                            &rk_vh,
                            || DrawerResizeState {
                                prop_size: prop_sz,
                                placement: place,
                                size: prop_sz,
                                dragging: false,
                                viewport_h: None,
                            },
                            |st| st.viewport_h = Some(h),
                        );
                    }
                    tx.live_only();
                });
            }
            match self.mask_style {
                ModalMaskStyle::Dimmed => backdrop = backdrop.fill(theme.color_bg_mask),
                ModalMaskStyle::Blur(sigma) => {
                    backdrop = backdrop
                        .fill(theme.color_bg_mask)
                        .backdrop_blur(sigma.max(1.0));
                }
                ModalMaskStyle::None => {}
            }
            if has_mask
                && self.mask_closable
                && let Some(ch) = self.on_close
            {
                backdrop = backdrop.child(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
            }
            backdrop = drawer_tr.apply_scrim(backdrop);
            backdrop = self.parts.apply_part(DrawerPart::Mask, backdrop, theme);
            backdrop.child(panel)
        } else {
            panel
        };

        if self.render_in_current {
            el().key(format!("{}/local-host", self.key))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .clip_soft(0.0)
                .animated_changes()
                .child(overlay)
        } else {
            cx.push_modal(overlay);
            el()
        }
    }
}
