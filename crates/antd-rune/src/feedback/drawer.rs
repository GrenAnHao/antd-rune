//! Ant Design `Drawer` edge-docked panel (`Right`, `Left`, `Top`, `Bottom`, `Default`/`Large`
//! presets, `extra`, `footer`, `closable` placement, `mask`/`maskClosable`, `loading` skeleton).

use rune::{Cursor, Edge, El, ScrollSpec, Transition, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::feedback::skeleton::Skeleton;
use crate::icons::AntIcon;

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

/// Edge-docked `Drawer` panel mounted into `UiCtx` modal overlay tier.
pub struct Drawer {
    key: String,
    open: bool,
    title: String,
    placement: DrawerPlacement,
    size: f32,
    body_padding: f32,
    closable: bool,
    close_placement: DrawerClosePlacement,
    close_aria_label: Option<String>,
    mask: bool,
    mask_closable: bool,
    keyboard: bool,
    loading: bool,
    extra: Option<El>,
    footer: Option<El>,
    focus_return_key: Option<String>,
    content: El,
    on_close: Option<rune::TxHandler>,
}

impl Drawer {
    pub fn new(key: impl Into<String>, open: bool, title: impl Into<String>, content: El) -> Self {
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
            mask: true,
            mask_closable: true,
            keyboard: true,
            loading: false,
            extra: None,
            footer: None,
            focus_return_key: None,
            content,
            on_close: None,
        }
    }

    pub fn placement(mut self, placement: DrawerPlacement) -> Self { self.placement = placement; self }
    pub fn size(mut self, px: f32) -> Self { self.size = px.max(240.0); self }
    pub fn preset_size(mut self, preset: DrawerSize) -> Self { self.size = preset.px(); self }
    pub fn body_padding(mut self, px: f32) -> Self { self.body_padding = px.max(0.0); self }
    pub fn closable(mut self, closable: bool) -> Self { self.closable = closable; self }
    pub fn close_placement(mut self, place: DrawerClosePlacement) -> Self { self.close_placement = place; self }
    pub fn close_aria_label(mut self, label: impl Into<String>) -> Self { self.close_aria_label = Some(label.into()); self }
    pub fn mask(mut self, mask: bool) -> Self { self.mask = mask; self }
    pub fn mask_closable(mut self, closable: bool) -> Self { self.mask_closable = closable; self }
    pub fn keyboard(mut self, keyboard: bool) -> Self { self.keyboard = keyboard; self }
    pub fn loading(mut self, loading: bool) -> Self { self.loading = loading; self }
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

    pub fn build(self, cx: &UiCtx) -> El {
        if !self.open {
            return el();
        }
        let theme = cx.theme();
        let close_label = self
            .close_aria_label
            .unwrap_or_else(|| cx.locale().drawer.close_aria_label.clone());
        let sel_tint = theme.primary.base.alpha(0.22);
        let mask_motion = if theme.motion { Transition::opacity() } else { Transition::none() };
        let slide_edge = match self.placement {
            DrawerPlacement::Right => Edge::Trailing,
            DrawerPlacement::Left => Edge::Leading,
            DrawerPlacement::Top => Edge::Top,
            DrawerPlacement::Bottom => Edge::Bottom,
        };
        let panel_motion = if theme.motion {
            Transition::move_edge(slide_edge).fade_last(0.05)
        } else {
            Transition::none()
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
            btn
        });

        let show_header = self.closable || !self.title.is_empty() || self.extra.is_some();
        let header_opt = show_header.then(|| {
            let title_el = text(self.title)
                .key(format!("{}/title", self.key))
                .grow(1.0)
                .min_w(0.0)
                .font(theme.font_lg_strong())
                .color(theme.color_text)
                .selectable(true)
                .selection_color(sel_tint);
            let mut hdr = row()
                .w_full()
                .px(24.0)
                .py(16.0)
                .gap(8.0)
                .center_y()
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);
            match self.close_placement {
                DrawerClosePlacement::Start => {
                    hdr = hdr.children(close_btn).child(title_el).children(self.extra);
                }
                DrawerClosePlacement::End => {
                    hdr = hdr.child(title_el).children(self.extra).children(close_btn);
                }
            }
            hdr
        });

        let body_content = if self.loading {
            Skeleton::new().active(true).rows(4).build(cx)
        } else {
            self.content
        };
        let body = col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .padding(self.body_padding)
            .selection_group(true)
            .scroll(ScrollSpec { stick_bottom: false })
            .child(body_content);

        let mut panel = col()
            .key(self.key.clone())
            .role("dialog")
            .labelled_by(format!("{}/title", self.key))
            .fill(theme.color_bg_elevated)
            .transition(panel_motion)
            .children(header_opt)
            .child(body);
        if let Some(ftr) = self.footer {
            panel = panel.child(
                el().w_full()
                    .px(16.0)
                    .py(10.0)
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split)
                    .child(ftr),
            );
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

        let horiz_w = self.size.min((theme.viewport_width - 24.0).max(240.0));
        panel = match self.placement {
            DrawerPlacement::Right => panel.w(horiz_w).h_full().pin(None, Some(0.0), Some(0.0), Some(0.0)),
            DrawerPlacement::Left => panel.w(horiz_w).h_full().pin(Some(0.0), Some(0.0), None, Some(0.0)),
            DrawerPlacement::Top => panel.w_full().h(self.size).pin(Some(0.0), Some(0.0), Some(0.0), None),
            DrawerPlacement::Bottom => panel.w_full().h(self.size).pin(Some(0.0), None, Some(0.0), Some(0.0)),
        };

        if let Some(ret) = self.focus_return_key {
            panel = panel.focus_return(ret);
        }
        if let Some(ch) = self.on_close.clone() {
            if self.keyboard {
                panel = panel
                    .modal_handler(self.mask && self.mask_closable, ch.clone())
                    .on_escape_handler(ch);
            } else {
                panel = panel.modal_trap();
            }
        } else {
            panel = panel.modal_trap();
        }

        if self.mask {
            let mut backdrop = el()
                .key(format!("{}/mask", self.key))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .fill(theme.color_bg_mask)
                .transition(mask_motion);
            if self.mask_closable {
                if let Some(ch) = self.on_close {
                    backdrop = backdrop.child(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
                }
            }
            cx.push_modal(backdrop.child(panel));
        } else {
            cx.push_modal(panel);
        }
        el()
    }
}
