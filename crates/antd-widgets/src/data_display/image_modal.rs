//! Shared interactive lightbox modal for `AntImage` and `ImagePreviewGroup` (`Data Display`).

use std::rc::Rc;

use rune::{Color, Cursor, Drag, El, Key, KeyEvent, KeyHandler, Phase, Transition, Tx, col, el, row, text};

use super::image_preview::{ImageGroupUiState, PreviewImageItem};
use super::{ImagePart, ImagePreviewCtx, ImageRenderFn, ImageTransform, ImageUiState};
use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers};
use crate::types::rgba;

fn apply_transform_update(
    store: &crate::store::WidgetStore,
    scope: &str,
    store_key: &str,
    grouped: bool,
    f: impl FnOnce(&mut ImageTransform),
) {
    if grouped {
        store.update(scope, store_key, ImageGroupUiState::default, |state| {
            f(&mut state.transform);
        });
    } else {
        store.update(scope, store_key, ImageUiState::default, |state| {
            state.interacted = true;
            f(&mut state.transform);
        });
    }
}

fn make_transform_handler(
    store: &crate::store::WidgetStore,
    scope: &str,
    store_key: &str,
    grouped: bool,
    mut_fn: impl Fn(&mut ImageTransform) + 'static,
) -> rune::TxHandler {
    let st = store.clone();
    let sc = scope.to_owned();
    let k = store_key.to_owned();
    rune::TxHandler::from_erased(move |_, _| {
        apply_transform_update(&st, &sc, &k, grouped, &mut_fn);
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_preview_modal(
    cx: &UiCtx,
    key: &str,
    focus_return_key: &str,
    items: &[PreviewImageItem],
    cur_idx: usize,
    transform: ImageTransform,
    scale_step: f32,
    min_scale: f32,
    max_scale: f32,
    show_actions: bool,
    count_render: Option<&Rc<dyn Fn(usize, usize) -> String>>,
    image_render: Option<&ImageRenderFn>,
    toolbar_render: Option<&ImageRenderFn>,
    on_step_index: Option<Rc<dyn Fn(rune::StateAccess<'_>, isize, &mut Tx)>>,
    _reserved: Option<()>,
    on_zoom: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>>,
    on_rotate: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>>,
    close_h: rune::TxHandler,
    group_store_key: Option<String>,
    parts: &PartModifiers<ImagePart>,
) -> El {
    let theme = cx.theme();
    let locale = cx.locale();
    let store = cx.store();
    let scope = cx.scope().to_owned();
    let total = items.len().max(1);
    let item = &items[cur_idx.min(total - 1)];
    let is_group = total > 1;
    let store_key = group_store_key.clone().unwrap_or_else(|| key.to_owned());
    let grouped = group_store_key.is_some();

    let flip_x_h = make_transform_handler(store, &scope, &store_key, grouped, |t| t.flip_x = !t.flip_x);
    let flip_y_h = make_transform_handler(store, &scope, &store_key, grouped, |t| t.flip_y = !t.flip_y);
    let reset_h = make_transform_handler(store, &scope, &store_key, grouped, |t| *t = ImageTransform::default());

    let rot_l_h = if let Some(rh) = on_rotate.clone() {
        let deg = transform.rotate - 90.0;
        rune::TxHandler::from_erased(move |s, tx| rh(s, deg, tx))
    } else {
        make_transform_handler(store, &scope, &store_key, grouped, |t| t.rotate -= 90.0)
    };
    let rot_r_h = if let Some(rh) = on_rotate {
        let deg = transform.rotate + 90.0;
        rune::TxHandler::from_erased(move |s, tx| rh(s, deg, tx))
    } else {
        make_transform_handler(store, &scope, &store_key, grouped, |t| t.rotate += 90.0)
    };
    let z_out_h = if let Some(zh) = on_zoom.clone() {
        let z = (transform.scale - scale_step).max(min_scale);
        rune::TxHandler::from_erased(move |s, tx| zh(s, z, tx))
    } else {
        make_transform_handler(store, &scope, &store_key, grouped, move |t| {
            t.scale = (t.scale - scale_step).clamp(min_scale, max_scale)
        })
    };
    let z_in_h = if let Some(zh) = on_zoom {
        let z = (transform.scale + scale_step).min(max_scale);
        rune::TxHandler::from_erased(move |s, tx| zh(s, z, tx))
    } else {
        make_transform_handler(store, &scope, &store_key, grouped, move |t| {
            t.scale = (t.scale + scale_step).clamp(min_scale, max_scale)
        })
    };

    let can_prev = is_group && cur_idx > 0;
    let can_next = is_group && cur_idx + 1 < total;
    let prev_h = on_step_index
        .clone()
        .map(|f| rune::TxHandler::from_erased(move |s, tx| f(s, -1, tx)));
    let next_h = on_step_index
        .clone()
        .map(|f| rune::TxHandler::from_erased(move |s, tx| f(s, 1, tx)));

    let ctx_snapshot = ImagePreviewCtx {
        current: cur_idx,
        total,
        title: item.title.clone(),
        src: item.src.clone(),
        alt: item.alt.clone(),
        width: item.width,
        height: item.height,
        accent: item.accent,
        accent_end: item.accent_end,
        transform,
        min_scale,
        max_scale,
        can_prev,
        can_next,
        on_prev: prev_h.clone(),
        on_next: next_h.clone(),
        on_flip_x: flip_x_h.clone(),
        on_flip_y: flip_y_h.clone(),
        on_rotate_left: rot_l_h.clone(),
        on_rotate_right: rot_r_h.clone(),
        on_zoom_out: z_out_h.clone(),
        on_zoom_in: z_in_h.clone(),
        on_reset: reset_h.clone(),
        on_close: close_h.clone(),
    };

    let sx = if transform.flip_x { -1.0 } else { 1.0 };
    let sy = if transform.flip_y { -1.0 } else { 1.0 };

    let st_drag = store.clone();
    let sc_drag = scope.clone();
    let k_drag = store_key.clone();
    let cur_xy = [transform.x, transform.y];
    let pan_drag = rune::DragHandler::from_erased(move |_, d: &mut Drag, tx: &mut Tx| match d.phase {
        Phase::Down => d.set_data_rect([cur_xy[0], cur_xy[1], 0.0, 0.0]),
        Phase::Move => {
            let [sx0, sy0, _, _] = d.data_rect();
            tx.instant();
            apply_transform_update(&st_drag, &sc_drag, &k_drag, grouped, |t| {
                t.x = sx0 + d.dx;
                t.y = sy0 + d.dy;
            });
        }
        Phase::Up if d.cancelled() => {
            let [sx0, sy0, _, _] = d.data_rect();
            apply_transform_update(&st_drag, &sc_drag, &k_drag, grouped, |t| {
                t.x = sx0;
                t.y = sy0;
            });
        }
        Phase::Up => {}
    });

    let mut media = if let Some(renderer) = image_render {
        renderer(&ctx_snapshot, cx)
    } else {
        let mut inner = col()
            .w(item.width * 2.2 * transform.scale)
            .h(item.height * 2.2 * transform.scale)
            .radius(theme.border_radius_lg)
            .linear_gradient(0.8, &[(0.0, item.accent), (1.0, item.accent_end)])
            .center()
            .gap(10.0);
        if let Some(c) = &item.custom_content {
            inner = inner.child(c.clone().render_el(cx));
        } else {
            inner = inner
                .child(
                    AntIcon::new(&crate::icons::PICTURE)
                        .size(48.0)
                        .color(Color::WHITE)
                        .build(cx),
                )
                .child(
                    text(format!("{} ({:.0}%)", item.title, transform.scale * 100.0))
                        .font(theme.font_lg_strong())
                        .color(Color::WHITE),
                );
        }
        inner
    };

    media = media
        .key(format!("{key}/canvas"))
        .offset(transform.x, transform.y)
        .rotate(transform.rotate.to_radians())
        .scale_xy(sx, sy)
        .cursor(Cursor::Grab)
        .on_drag_handler(pan_drag);
    if theme.motion {
        media = media.transition(Transition::scale(0.95).combined(Transition::opacity()));
    }
    let media = parts.apply_part(ImagePart::Canvas, media, theme);

    let op_btn = |id: &str, lbl: &'static str, glyph: IconSource, rot: f32, disabled: bool, h: Option<rune::TxHandler>| {
        let mut ic = AntIcon::new(glyph)
            .size(18.0)
            .color(rgba(255, 255, 255, if disabled { 0.25 } else { 0.65 }));
        if rot.abs() > 0.1 {
            ic = ic.rotate(rot);
        }
        if !disabled {
            ic = ic.group_color(rgba(255, 255, 255, 0.85));
        }
        let mut b = el()
            .key(format!("{key}/{id}"))
            .role("button")
            .label(lbl)
            .w(42.0)
            .h(42.0)
            .radius(21.0)
            .center()
            .focusable(!disabled)
            .keyboard_focus_only()
            .child(ic.build(cx));
        if disabled {
            b.disabled(true).cursor(Cursor::NotAllowed)
        } else {
            b = b
                .hover_group_pointer()
                .hover_fill(rgba(255, 255, 255, 0.12))
                .cursor(Cursor::Pointer);
            if let Some(cb) = h {
                b = b.on_press(cb);
            }
            b
        }
    };

    let close_btn = el()
        .key(format!("{key}/close"))
        .role("button")
        .label(locale.common.close.clone())
        .pin(None, Some(12.0), Some(12.0), None)
        .w(42.0)
        .h(42.0)
        .radius(21.0)
        .fill(rgba(0, 0, 0, 0.10))
        .hover_group_pointer()
        .hover_fill(rgba(0, 0, 0, 0.20))
        .center()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .on_press(close_h.clone())
        .child(
            AntIcon::new(&crate::icons::CLOSE)
                .size(18.0)
                .color(Color::WHITE)
                .build(cx),
        );

    let st_w = store.clone();
    let sc_w = scope.clone();
    let k_w = store_key.clone();

    let mut modal = col()
        .key(format!("{key}/modal"))
        .role("dialog")
        .label(format!("{} preview", item.title))
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(theme.color_bg_mask)
        .center()
        .focus_return(focus_return_key.to_owned())
        .on_wheel_any(move |ev, tx| {
            let delta = if ev.dy > 0.0 {
                scale_step
            } else if ev.dy < 0.0 {
                -scale_step
            } else {
                0.0
            };
            if delta.abs() > 0.0 {
                tx.instant();
                apply_transform_update(&st_w, &sc_w, &k_w, grouped, |t| {
                    t.scale = (t.scale + delta).clamp(min_scale, max_scale);
                });
                true
            } else {
                false
            }
        });

    if let Some(step_fn) = on_step_index {
        modal = modal.on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| match ev.key {
            Key::Left => {
                step_fn(s, -1, tx);
                true
            }
            Key::Right => {
                step_fn(s, 1, tx);
                true
            }
            _ => false,
        }));
    }

    if is_group {
        let count_txt = match count_render {
            Some(f) => f(cur_idx + 1, total),
            None => format!("{} / {}", cur_idx + 1, total),
        };
        let counter = el()
            .key(format!("{key}/counter"))
            .pin(None, Some(20.0), None, None)
            .px(12.0)
            .py(4.0)
            .radius(100.0)
            .fill(rgba(0, 0, 0, 0.28))
            .child(text(count_txt).font(theme.font_base()).color(Color::WHITE));
        let prev_btn = op_btn("prev", "Previous image", (&crate::icons::LEFT).into(), 0.0, !can_prev, prev_h)
            .fill(if can_prev { rgba(0, 0, 0, 0.10) } else { Color::TRANSPARENT })
            .pin(Some(12.0), None, None, None);
        let next_btn = op_btn("next", "Next image", (&crate::icons::RIGHT).into(), 0.0, !can_next, next_h)
            .fill(if can_next { rgba(0, 0, 0, 0.10) } else { Color::TRANSPARENT })
            .pin(None, None, Some(12.0), None);
        modal = modal
            .child(parts.apply_part(ImagePart::Counter, counter, theme))
            .child(prev_btn)
            .child(next_btn);
    }

    modal = modal.child(media);

    if show_actions {
        let toolbar = if let Some(tr) = toolbar_render {
            tr(&ctx_snapshot, cx)
        } else {
            row()
                .key(format!("{key}/toolbar"))
                .px(24.0)
                .py(2.0)
                .gap(8.0)
                .center_y()
                .radius(100.0)
                .fill(rgba(0, 0, 0, 0.12))
                .child(op_btn("flipy", "Flip vertical", (&crate::icons::SWAP).into(), 90.0, false, Some(flip_y_h)))
                .child(op_btn("flipx", "Flip horizontal", (&crate::icons::SWAP).into(), 0.0, false, Some(flip_x_h)))
                .child(op_btn("rotl", "Rotate left", (&crate::icons::ROTATE_LEFT).into(), 0.0, false, Some(rot_l_h)))
                .child(op_btn("rotr", "Rotate right", (&crate::icons::ROTATE_RIGHT).into(), 0.0, false, Some(rot_r_h)))
                .child(op_btn("zout", "Zoom out", (&crate::icons::ZOOM_OUT).into(), 0.0, transform.scale <= min_scale + 0.001, Some(z_out_h)))
                .child(op_btn("zin", "Zoom in", (&crate::icons::ZOOM_IN).into(), 0.0, transform.scale >= max_scale - 0.001, Some(z_in_h)))
                .child(op_btn("reset", "Reset", (&crate::icons::UNDO).into(), 0.0, false, Some(reset_h)))
        };
        let footer = row()
            .pin(Some(0.0), None, Some(0.0), Some(32.0))
            .center()
            .child(parts.apply_part(ImagePart::Toolbar, toolbar, theme));
        modal = modal.child(footer);
    }

    modal = modal.child(close_btn);
    if theme.motion {
        modal = modal.transition(Transition::opacity());
    }
    modal = modal.modal_handler(true, close_h.clone()).on_escape_handler(close_h);
    parts.apply_part(ImagePart::Modal, modal, theme)
}
