//! Ant Design `Form.List` dynamic field arrays (`add`, `insert`, `remove`, `move`,
//! drag-sorting with `HOLDER_ICON` + Escape rollback, nested lists, and animated validation rules)
//! (`Data Entry`).

use std::rc::Rc;

use rune::{Color, Cursor, Drag, DragHandler, El, Icon, Phase, Tx, TxHandler, col, el, row, text};

use crate::context::UiCtx;
use crate::general::{Button, ButtonVariant};
use crate::icons::AntIcon;
use crate::locale::is_zh_cn_tag;
use crate::primitives::MotionPrimitives;
use crate::types::ComponentSize;

/// Verbatim official Ant Design `HolderOutlined` SVG path (`.ref/ant-design-icons/.../holder.svg`).
pub(crate) const HOLDER_ICON: Icon = Icon {
    name: "antd-outlined-holder",
    view: 1024.0,
    body: r#"<path d="M300,276.497424 C317.32646,286.500861 338.67354,286.500861 356,276.497424 C373.326461,266.493987 384,248.006874 384,228 C384,207.993128 373.326461,189.506014 356,179.502578 C338.67354,169.499141 317.32646,169.499141 300,179.502578 C282.673539,189.506014 272,207.993128 272,228 C272,248.006874 282.673539,266.493987 300,276.497424 Z M300,560.497426 C317.32646,570.500863 338.67354,570.500863 356,560.497426 C373.326461,550.493989 384,532.006876 384,512.000002 C384,491.993129 373.326461,473.506016 356,463.502579 C338.67354,453.499142 317.32646,453.499142 300,463.502579 C282.673539,473.506016 272,491.993129 272,512.000002 C272,532.006876 282.673539,550.493989 300,560.497426 Z M640,228 C640,248.006874 650.673539,266.493987 668,276.497424 C685.32646,286.500861 706.67354,286.500861 724,276.497424 C741.326461,266.493987 752,248.006874 752,228 C752,207.993128 741.326461,189.506014 724,179.502578 C706.67354,169.499141 685.32646,169.499141 668,179.502578 C650.673539,189.506014 640,207.993128 640,228 L640,228 Z M640,512.000002 C640,532.006876 650.673539,550.493989 668,560.497426 C685.32646,570.500863 706.67354,570.500863 724,560.497426 C741.326461,550.493989 752,532.006876 752,512.000002 C752,491.993129 741.326461,473.506016 724,463.502579 C706.67354,453.499142 685.32646,453.499142 668,463.502579 C650.673539,473.506016 640,491.993129 640,512.000002 L640,512.000002 Z M300,844.497427 C317.32646,854.500864 338.67354,854.500864 356,844.497427 C373.326461,834.493991 384,816.006877 384,796.000003 C384,775.993131 373.326461,757.506018 356,747.502581 C338.67354,737.499144 317.32646,737.499144 300,747.502581 C282.673539,757.506018 272,775.993131 272,796.000003 C272,816.006877 282.673539,834.493991 300,844.497427 Z M640,796.000003 C640,816.006877 650.673539,834.493991 668,844.497427 C685.32646,854.500864 706.67354,854.500864 724,844.497427 C741.326461,834.493991 752,816.006877 752,796.000003 C752,775.993131 741.326461,757.506018 724,747.502581 C706.67354,737.499144 685.32646,737.499144 668,747.502581 C650.673539,757.506018 640,775.993131 640,796.000003 L640,796.000003 Z"/>"#,
};

/// One stably-keyed item in [`FormListState<T>`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormListEntry<T> {
    pub key: u64,
    pub value: T,
}

/// Owned list state with monotonically assigned stable row keys (preventing key collisions on
/// remove, insert, and drag-sort).
#[derive(Clone, Debug)]
pub struct FormListState<T> {
    entries: Vec<FormListEntry<T>>,
    next_id: u64,
}

impl<T> Default for FormListState<T> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            next_id: 1,
        }
    }
}

impl<T> FormListState<T> {
    pub fn new(items: impl IntoIterator<Item = T>) -> Self {
        let mut st = Self::default();
        for item in items {
            st.add(item);
        }
        st
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn entries(&self) -> &[FormListEntry<T>] {
        &self.entries
    }

    pub fn entries_mut(&mut self) -> &mut [FormListEntry<T>] {
        &mut self.entries
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        self.entries.get(index).map(|e| &e.value)
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        self.entries.get_mut(index).map(|e| &mut e.value)
    }

    pub fn add(&mut self, value: T) -> u64 {
        let key = self.next_id;
        self.next_id += 1;
        self.entries.push(FormListEntry { key, value });
        key
    }

    pub fn insert(&mut self, index: usize, value: T) -> u64 {
        let key = self.next_id;
        self.next_id += 1;
        let idx = index.min(self.entries.len());
        self.entries.insert(idx, FormListEntry { key, value });
        key
    }

    pub fn remove(&mut self, index: usize) -> Option<T> {
        (index < self.entries.len()).then(|| self.entries.remove(index).value)
    }

    pub fn move_row(&mut self, from: usize, to: usize) {
        let len = self.entries.len();
        if from >= len || to >= len || from == to {
            return;
        }
        let item = self.entries.remove(from);
        self.entries.insert(to, item);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct DragPreviewState {
    dragging: Option<usize>,
    target: Option<usize>,
}

#[derive(Clone, Debug)]
struct UncontrolledFormListCache<T> {
    state: Option<FormListState<T>>,
}

impl<T> Default for UncontrolledFormListCache<T> {
    fn default() -> Self {
        Self { state: None }
    }
}

/// Per-row context handed to `FormList`'s row renderer, exposing stable key, index,
/// drag-sort handle (when `draggable(true)`), and built-in remove trigger.
pub struct FormListRowCtx<'a, T> {
    pub index: usize,
    pub total: usize,
    pub row_key: u64,
    pub value: &'a T,
    pub drag_handle: Option<El>,
    pub remove_button: El,
}

type AddCb<T> = Rc<dyn Fn(rune::StateAccess<'_>, Option<usize>, T, &mut Tx)>;
type RemoveCb = Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)>;
type MoveCb = Rc<dyn Fn(rune::StateAccess<'_>, usize, usize, &mut Tx)>;

/// Dynamic `Form.List` builder supporting `add` / `insert` / `remove` / `move`,
/// `DragSession` handle drag-sorting with Escape rollback, `min_items` validation rules,
/// animated error disclosure, and uncontrolled `WidgetStore` fallback.
pub struct FormList<T: Clone + 'static> {
    key: String,
    state: FormListState<T>,
    default_item: Rc<dyn Fn() -> T>,
    draggable: bool,
    row_pitch: f32,
    min_items: Option<usize>,
    min_error: Option<String>,
    add_label: Option<String>,
    insert_at_head_label: Option<String>,
    show_add_button: bool,
    disabled: bool,
    render_row: Rc<dyn Fn(&UiCtx, FormListRowCtx<'_, T>) -> El>,
    on_add: Option<AddCb<T>>,
    on_remove: Option<RemoveCb>,
    on_move: Option<MoveCb>,
}

impl<T: Clone + 'static> FormList<T> {
    pub fn new(
        key: impl Into<String>,
        state: &FormListState<T>,
        default_item: impl Fn() -> T + 'static,
        render_row: impl Fn(&UiCtx, FormListRowCtx<'_, T>) -> El + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            state: state.clone(),
            default_item: Rc::new(default_item),
            draggable: false,
            row_pitch: 56.0,
            min_items: None,
            min_error: None,
            add_label: None,
            insert_at_head_label: None,
            show_add_button: true,
            disabled: false,
            render_row: Rc::new(render_row),
            on_add: None,
            on_remove: None,
            on_move: None,
        }
    }

    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    /// Estimated row height + gap in logical points used for drag-sort target calculation.
    pub fn row_pitch(mut self, pitch: f32) -> Self {
        self.row_pitch = pitch.max(24.0);
        self
    }

    pub fn min_items(mut self, min: usize, message: impl Into<String>) -> Self {
        self.min_items = Some(min);
        self.min_error = Some(message.into());
        self
    }

    pub fn add_label(mut self, label: impl Into<String>) -> Self {
        self.add_label = Some(label.into());
        self
    }

    pub fn insert_at_head_label(mut self, label: impl Into<String>) -> Self {
        self.insert_at_head_label = Some(label.into());
        self
    }

    pub fn show_add_button(mut self, show: bool) -> Self {
        self.show_add_button = show;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Fired when adding or inserting (`insert_index == None` appends, `Some(i)` inserts at `i`).
    pub fn on_add<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<usize>, T, &mut Tx) + 'static,
    ) -> Self {
        self.on_add = Some(Rc::new(move |s: rune::StateAccess<'_>, idx, item, tx| {
            f(s.downcast::<S>(), idx, item, tx);
        }));
        self
    }

    pub fn on_remove<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_remove = Some(Rc::new(move |s: rune::StateAccess<'_>, idx, tx| {
            f(s.downcast::<S>(), idx, tx);
        }));
        self
    }

    pub fn on_move<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, usize, &mut Tx) + 'static,
    ) -> Self {
        self.on_move = Some(Rc::new(move |s: rune::StateAccess<'_>, from, to, tx| {
            f(s.downcast::<S>(), from, to, tx);
        }));
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.disabled = self.disabled || cx.field_disabled();
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let is_zh = is_zh_cn_tag(cx.locale().lang_tag());

        let controlled =
            self.on_add.is_some() || self.on_remove.is_some() || self.on_move.is_some();
        let effective_state = if controlled {
            self.state.clone()
        } else {
            store
                .get::<UncontrolledFormListCache<T>>(scope, &self.key)
                .and_then(|c| c.state)
                .unwrap_or_else(|| self.state.clone())
        };
        let drag_preview = store
            .get::<DragPreviewState>(scope, &self.key)
            .unwrap_or_default();

        // Unified emitters
        let init_add = effective_state.clone();
        let (k_add, st_add, sc_add) = (self.key.clone(), store.clone(), scope.to_owned());
        let user_add = self.on_add.clone();
        let def_item = self.default_item.clone();
        let emit_add = Rc::new(move |s: rune::StateAccess<'_>, idx: Option<usize>, tx: &mut Tx| {
            let item = def_item();
            if let Some(cb) = &user_add {
                cb(s, idx, item, tx);
            } else if !controlled {
                let _ = st_add.update::<UncontrolledFormListCache<T>>(
                    &sc_add,
                    &k_add,
                    UncontrolledFormListCache::default,
                    |cache| {
                        let st = cache.state.get_or_insert_with(|| init_add.clone());
                        if let Some(i) = idx {
                            st.insert(i, item.clone());
                        } else {
                            st.add(item.clone());
                        }
                    },
                );
            }
        });

        let init_rem = effective_state.clone();
        let (k_rem, st_rem, sc_rem) = (self.key.clone(), store.clone(), scope.to_owned());
        let user_rem = self.on_remove.clone();
        let emit_remove = Rc::new(move |s: rune::StateAccess<'_>, idx: usize, tx: &mut Tx| {
            if let Some(cb) = &user_rem {
                cb(s, idx, tx);
            } else if !controlled {
                let _ = st_rem.update::<UncontrolledFormListCache<T>>(
                    &sc_rem,
                    &k_rem,
                    UncontrolledFormListCache::default,
                    |cache| {
                        let st = cache.state.get_or_insert_with(|| init_rem.clone());
                        st.remove(idx);
                    },
                );
            }
        });

        let init_mv = effective_state.clone();
        let (k_mv, st_mv, sc_mv) = (self.key.clone(), store.clone(), scope.to_owned());
        let user_mv = self.on_move.clone();
        let emit_move = Rc::new(
            move |s: rune::StateAccess<'_>, from: usize, to: usize, tx: &mut Tx| {
                if let Some(cb) = &user_mv {
                    cb(s, from, to, tx);
                } else if !controlled {
                    let _ = st_mv.update::<UncontrolledFormListCache<T>>(
                        &sc_mv,
                        &k_mv,
                        UncontrolledFormListCache::default,
                        |cache| {
                            let st = cache.state.get_or_insert_with(|| init_mv.clone());
                            st.move_row(from, to);
                        },
                    );
                }
            },
        );

        let total = effective_state.entries().len();
        let mut list_col = col().key(self.key.clone()).w_full().gap(8.0);
        let pitch = self.row_pitch;
        let show_indicator = drag_preview.dragging.is_some()
            && drag_preview.target.is_some()
            && drag_preview.dragging != drag_preview.target;

        for (idx, entry) in effective_state.entries().iter().enumerate() {
            if show_indicator && drag_preview.target == Some(idx) && drag_preview.dragging.is_some_and(|d| d > idx) {
                list_col = list_col.child(
                    el().key(format!("{}/drop-indicator", self.key))
                        .w_full()
                        .h(2.0)
                        .radius(1.0)
                        .fill(theme.primary.base),
                );
            }

            let drag_handle = if self.draggable {
                let (k_d, st_d, sc_d) = (self.key.clone(), store.clone(), scope.to_owned());
                let mv = emit_move.clone();
                let last_idx = total.saturating_sub(1);
                let mut h = el()
                    .key(format!("{}/drag-{}", self.key, entry.key))
                    .role("button")
                    .label("Drag to reorder")
                    .w(24.0)
                    .h(28.0)
                    .center()
                    .radius(theme.border_radius_sm)
                    .focusable(!self.disabled)
                    .keyboard_focus_only()
                    .child(
                        AntIcon::new(&HOLDER_ICON)
                            .size(14.0)
                            .color(if self.disabled {
                                theme.color_text_disabled
                            } else {
                                theme.color_text_tertiary
                            })
                            .build(cx),
                    );
                if !self.disabled {
                    h = h
                        .cursor(Cursor::Grab)
                        .hover_fill(theme.color_fill_tertiary)
                        .on_drag_handler(DragHandler::from_erased(move |s, d: &mut Drag, tx| {
                            match d.phase {
                                Phase::Down => {
                                    d.set_data_rect([idx as f32, pitch, 0.0, 0.0]);
                                    st_d.set(
                                        &sc_d,
                                        &k_d,
                                        DragPreviewState {
                                            dragging: Some(idx),
                                            target: Some(idx),
                                        },
                                    );
                                    tx.instant();
                                }
                                Phase::Move => {
                                    let [start_idx, row_p, _, _] = d.data_rect();
                                    let delta = (d.dy / row_p.max(24.0)).round() as isize;
                                    let target = (start_idx as isize + delta)
                                        .clamp(0, last_idx as isize)
                                        as usize;
                                    let prev = st_d
                                        .get::<DragPreviewState>(&sc_d, &k_d)
                                        .unwrap_or_default();
                                    if prev.target != Some(target) {
                                        st_d.set(
                                            &sc_d,
                                            &k_d,
                                            DragPreviewState {
                                                dragging: Some(start_idx as usize),
                                                target: Some(target),
                                            },
                                        );
                                        tx.instant();
                                    }
                                }
                                Phase::Up => {
                                    let [start_idx, row_p, _, _] = d.data_rect();
                                    st_d.remove::<DragPreviewState>(&sc_d, &k_d);
                                    if !d.cancelled() {
                                        let delta = (d.dy / row_p.max(24.0)).round() as isize;
                                        let target = (start_idx as isize + delta)
                                            .clamp(0, last_idx as isize)
                                            as usize;
                                        let from = start_idx as usize;
                                        if from != target {
                                            mv(s, from, target, tx);
                                        }
                                    }
                                    tx.instant();
                                }
                            }
                        }));
                }
                Some(h)
            } else {
                None
            };

            let rm_cb = emit_remove.clone();
            let mut remove_btn = el()
                .key(format!("{}/remove-{}", self.key, entry.key))
                .role("button")
                .label(if is_zh { "移除字段" } else { "Remove field" })
                .w(24.0)
                .h(24.0)
                .center()
                .radius(theme.border_radius_sm)
                .focusable(!self.disabled)
                .keyboard_focus_only()
                .child(
                    AntIcon::new(&crate::icons::MINUS_CIRCLE)
                        .size(15.0)
                        .color(if self.disabled {
                            theme.color_text_disabled
                        } else {
                            theme.color_text_tertiary
                        })
                        .group_color(theme.error.base)
                        .build(cx),
                );
            if !self.disabled {
                remove_btn = remove_btn
                    .hover_group_pointer()
                    .hover_fill(theme.color_fill_tertiary)
                    .cursor(Cursor::Pointer)
                    .on_press(TxHandler::from_erased(move |s, tx| rm_cb(s, idx, tx)));
            }

            let row_cx = cx.with_scope(&format!("{}/row-{}", self.key, entry.key));
            let row_el = (self.render_row)(
                &row_cx,
                FormListRowCtx {
                    index: idx,
                    total,
                    row_key: entry.key,
                    value: &entry.value,
                    drag_handle,
                    remove_button: remove_btn,
                },
            );

            let is_being_dragged = drag_preview.dragging == Some(idx);
            let mut row_wrap = el()
                .key(format!("{}/item-{}", self.key, entry.key))
                .w_full()
                .radius(theme.border_radius)
                .child(row_el);
            if is_being_dragged {
                row_wrap = row_wrap
                    .fill(theme.primary.bg)
                    .border(1.0, theme.primary.border)
                    .border_layout();
            } else {
                row_wrap = row_wrap.fill(Color::TRANSPARENT);
            }
            list_col = list_col.child(row_wrap);

            if show_indicator && drag_preview.target == Some(idx) && drag_preview.dragging.is_some_and(|d| d < idx) {
                list_col = list_col.child(
                    el().key(format!("{}/drop-indicator", self.key))
                        .w_full()
                        .h(2.0)
                        .radius(1.0)
                        .fill(theme.primary.base),
                );
            }
        }

        if self.show_add_button {
            let add_txt = self
                .add_label
                .unwrap_or_else(|| if is_zh { "添加字段" } else { "Add field" }.to_owned());
            let mut btn_row = row().w_full().gap(8.0).flex_wrap();
            let add_tail = emit_add.clone();
            let mut add_btn = Button::new(add_txt)
                .key(format!("{}/add", self.key))
                .variant(ButtonVariant::Dashed)
                .icon(&crate::icons::PLUS)
                .block(self.insert_at_head_label.is_none())
                .disabled(self.disabled);
            if !self.disabled {
                add_btn = add_btn.on_press_handler(TxHandler::from_erased(move |s, tx| {
                    add_tail(s, None, tx);
                }));
            }
            btn_row = btn_row.child(el().grow(1.0).min_w(0.0).child(add_btn.build(cx)));

            if let Some(head_lbl) = self.insert_at_head_label {
                let add_head = emit_add;
                let mut head_btn = Button::new(head_lbl)
                    .key(format!("{}/add-head", self.key))
                    .variant(ButtonVariant::Dashed)
                    .size(ComponentSize::Middle)
                    .icon(&crate::icons::PLUS)
                    .disabled(self.disabled);
                if !self.disabled {
                    head_btn = head_btn.on_press_handler(TxHandler::from_erased(move |s, tx| {
                        add_head(s, Some(0), tx);
                    }));
                }
                btn_row = btn_row.child(head_btn.build(cx));
            }
            list_col = list_col.child(btn_row);
        }

        let has_err = self.min_items.is_some_and(|min| total < min);
        if self.min_items.is_some() {
            let err_txt = self.min_error.unwrap_or_else(|| {
                if is_zh {
                    "请至少保留规定数量的字段".into()
                } else {
                    "Minimum item count not met".into()
                }
            });
            let msg_el = text(err_txt)
                .key(format!("{}/err-text", self.key))
                .font(theme.font_base())
                .color(theme.error.base)
                .pt(2.0);
            list_col = list_col.child(
                MotionPrimitives::animated_disclosure_box(msg_el, has_err, theme)
                    .key(format!("{}/err-disc", self.key)),
            );
        }

        list_col
    }
}
