//! Animated & drag-reorderable [`TagGroup`] (`tag/demo/animation.tsx`, `tag/demo/draggable.tsx`).

use std::rc::Rc;

use rune::{Cursor, Drag, El, Phase, Transition, Tx, row};

use super::{Tag, TagColor, TagPart, TagVariant};
use crate::context::UiCtx;
use crate::primitives::{IconSource, PartModifiers};

/// Entry inside [`TagGroup`].
#[derive(Clone)]
pub struct TagGroupItem {
    pub id: String,
    pub label: String,
    pub color: TagColor,
    pub variant: Option<TagVariant>,
    pub closable: bool,
    pub icon: Option<IconSource>,
}

impl TagGroupItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            color: TagColor::Default,
            variant: None,
            closable: false,
            icon: None,
        }
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn color(mut self, color: TagColor) -> Self {
        self.color = color;
        self
    }
}

#[derive(Clone, Default)]
struct TagGroupUiState {
    order: Vec<String>,
    closed: Vec<String>,
    rects: Vec<(String, [f32; 4])>,
    dragging_id: Option<String>,
    drag_offset: [f32; 2],
    start_order: Vec<String>,
}

/// Animated & drag-reorderable group of [`TagGroupItem`]s (`tag/demo/animation.tsx`, `tag/demo/draggable.tsx`).
pub struct TagGroup {
    key: String,
    items: Vec<TagGroupItem>,
    gap: f32,
    animated: bool,
    draggable: bool,
    on_close: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    on_reorder: Option<Rc<dyn Fn(rune::StateAccess<'_>, Vec<String>, &mut Tx)>>,
    parts: PartModifiers<TagPart>,
}

impl TagGroup {
    pub fn new(key: impl Into<String>, items: Vec<TagGroupItem>) -> Self {
        Self {
            key: key.into(),
            items,
            gap: 8.0,
            animated: true,
            draggable: false,
            on_close: None,
            on_reorder: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    pub fn on_close<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(move |s: rune::StateAccess<'_>, id, tx| {
            f(s.downcast::<S>(), id, tx)
        }));
        self
    }

    pub fn on_reorder<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_reorder = Some(Rc::new(move |s: rune::StateAccess<'_>, ord, tx| {
            f(s.downcast::<S>(), ord, tx)
        }));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<TagPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let incoming_ids: Vec<String> = self.items.iter().map(|i| i.id.clone()).collect();
        let st_snap = store.get_or_insert_with(scope, &self.key, || TagGroupUiState {
            order: incoming_ids.clone(),
            ..TagGroupUiState::default()
        });

        let controlled_order = self.on_reorder.is_some();
        let controlled_close = self.on_close.is_some();

        let effective_ids: Vec<String> = if controlled_order {
            incoming_ids
        } else {
            let mut merged: Vec<String> = st_snap
                .order
                .iter()
                .filter(|id| incoming_ids.contains(id))
                .cloned()
                .collect();
            for id in &incoming_ids {
                if !merged.contains(id) {
                    merged.push(id.clone());
                }
            }
            merged
        };

        let mut container = row().key(self.key.clone()).gap(self.gap).flex_wrap().center_y();
        if self.animated && theme.motion {
            container = container.child_exit(
                Transition::scale(0.0).combined(Transition::opacity()),
            );
        }

        for id in &effective_ids {
            if !controlled_close && st_snap.closed.contains(id) {
                continue;
            }
            let Some(spec) = self.items.iter().find(|item| &item.id == id) else {
                continue;
            };
            let item_key = format!("{}/item/{}", self.key, spec.id);
            let mut tag = Tag::new(spec.label.clone())
                .key(item_key.clone())
                .color(spec.color)
                .closable(spec.closable)
                .animated(self.animated)
                .parts(self.parts.clone());
            if let Some(v) = spec.variant {
                tag = tag.variant(v);
            }
            if let Some(ic) = &spec.icon {
                tag = tag.icon(ic.clone());
            }
            if spec.closable {
                let st_c = store.clone();
                let sc_c = scope.to_owned();
                let gk = self.key.clone();
                let tid = spec.id.clone();
                let user_close = self.on_close.clone();
                tag = tag.on_close_handler(rune::TxHandler::from_erased(move |s, tx| {
                    if let Some(cb) = &user_close {
                        cb(s, &tid, tx);
                    } else {
                        st_c.update(&sc_c, &gk, TagGroupUiState::default, |u| {
                            if !u.closed.contains(&tid) {
                                u.closed.push(tid.clone());
                            }
                        });
                    }
                }));
            }

            let mut built = tag.build(cx);
            if self.draggable {
                let st_l = store.clone();
                let sc_l = scope.to_owned();
                let gk_l = self.key.clone();
                let tid_l = spec.id.clone();
                built = built.on_layout_any(move |rect, tx| {
                    tx.live_only();
                    st_l.update(&sc_l, &gk_l, TagGroupUiState::default, |u| {
                        if let Some(slot) = u.rects.iter_mut().find(|(k, _)| k == &tid_l) {
                            slot.1 = rect;
                        } else {
                            u.rects.push((tid_l.clone(), rect));
                        }
                    });
                });

                let st_d = store.clone();
                let sc_d = scope.to_owned();
                let gk_d = self.key.clone();
                let tid_d = spec.id.clone();
                let ord_snap = effective_ids.clone();
                let reorder_cb = self.on_reorder.clone();
                let drag_h = rune::DragHandler::from_erased(move |s, d: &mut Drag, tx: &mut Tx| {
                    match d.phase {
                        Phase::Down => {
                            let start_center = st_d
                                .get::<TagGroupUiState>(&sc_d, &gk_d)
                                .and_then(|u| {
                                    u.rects
                                        .iter()
                                        .find(|(k, _)| k == &tid_d)
                                        .map(|(_, r)| [r[0] + r[2] * 0.5, r[1] + r[3] * 0.5])
                                })
                                .unwrap_or([0.0, 0.0]);
                            d.set_data_rect([start_center[0], start_center[1], 0.0, 0.0]);
                            st_d.update(&sc_d, &gk_d, TagGroupUiState::default, |u| {
                                u.dragging_id = Some(tid_d.clone());
                                u.drag_offset = [0.0, 0.0];
                                u.start_order = ord_snap.clone();
                                if u.order.is_empty() {
                                    u.order = ord_snap.clone();
                                }
                            });
                        }
                        Phase::Move => {
                            let [cx0, cy0, _, _] = d.data_rect();
                            let px = cx0 + d.dx;
                            let py = cy0 + d.dy;
                            tx.instant();
                            let mut next_order_opt = None;
                            st_d.update(&sc_d, &gk_d, TagGroupUiState::default, |u| {
                                u.drag_offset = [d.dx, d.dy];
                                let mut cur = if u.order.is_empty() {
                                    ord_snap.clone()
                                } else {
                                    u.order.clone()
                                };
                                if let Some(from) = cur.iter().position(|x| x == &tid_d) {
                                    let mut best_idx = from;
                                    let mut best_dist = f32::MAX;
                                    for (idx, oid) in cur.iter().enumerate() {
                                        if let Some((_, r)) = u.rects.iter().find(|(k, _)| k == oid) {
                                            let rcx = r[0] + r[2] * 0.5;
                                            let rcy = r[1] + r[3] * 0.5;
                                            let dist = (px - rcx).powi(2) + (py - rcy).powi(2);
                                            if dist < best_dist {
                                                best_dist = dist;
                                                best_idx = idx;
                                            }
                                        }
                                    }
                                    if best_idx != from {
                                        let moved = cur.remove(from);
                                        cur.insert(best_idx, moved);
                                        u.order = cur.clone();
                                        next_order_opt = Some(cur);
                                    }
                                }
                            });
                            if let (Some(ord), Some(cb)) = (next_order_opt, &reorder_cb) {
                                cb(s, ord, tx);
                            }
                        }
                        Phase::Up => {
                            let cancelled = d.cancelled();
                            let mut restored = None;
                            st_d.update(&sc_d, &gk_d, TagGroupUiState::default, |u| {
                                if cancelled && !u.start_order.is_empty() {
                                    u.order = u.start_order.clone();
                                    restored = Some(u.start_order.clone());
                                }
                                u.dragging_id = None;
                                u.drag_offset = [0.0, 0.0];
                            });
                            if let (Some(ord), Some(cb)) = (restored, &reorder_cb) {
                                cb(s, ord, tx);
                            }
                        }
                    }
                });

                built = built.cursor(Cursor::Move).on_drag_handler(drag_h);
                if st_snap.dragging_id.as_deref() == Some(spec.id.as_str()) {
                    built = built
                        .offset(st_snap.drag_offset[0], st_snap.drag_offset[1])
                        .opacity(0.85);
                }
            }

            container = container.child(built);
        }

        container
    }
}
