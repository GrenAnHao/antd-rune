//! Widget binding traits and UI builder logic for [`crate::ProToolbar`].

use std::any::{Any, TypeId};
use std::marker::PhantomData;
use std::rc::Rc;

use antd_primitives::context::UiCtx;
use antd_primitives::primitives::Slot;
use antd_tokens::theme::DensityProfile;
use antd_tokens::types::ComponentSize;
use antd_widgets::data_display::{CheckableTag, Empty, Segmented, Tag, TagColor};
use antd_widgets::data_entry::{
    SearchInput, Select, read_uncontrolled_input, write_uncontrolled_input,
};
use antd_widgets::general::Button;
use antd_widgets::icons;
use antd_widgets::navigation::{Dropdown, DropdownItem, DropdownTrigger};
use rune::{El, TextEdit, Tx, TxHandler, col, row, text};

use crate::locale::ProLocale;
use crate::toolbar::{
    AnyStrTxCb, AnyTxCb, ProToolbar, ProToolbarSnapshot, ProToolbarViewOption, RT_KEY,
};

pub(crate) trait ToolbarWidgetBinder {
    fn state_type_id(&self) -> TypeId;
    fn search_hooks<'a>(
        &self,
        si: SearchInput<'a>,
        on_change: Option<AnyTxCb>,
        on_search: Option<AnyTxCb>,
        on_clear: Option<AnyTxCb>,
    ) -> SearchInput<'a>;
    fn segmented_change(&self, seg: Segmented, cb: AnyStrTxCb) -> Segmented;
    fn select_hooks<'a>(&self, sel: Select<'a>, choose: AnyStrTxCb, clear: AnyTxCb) -> Select<'a>;
    fn tag_change(&self, tag: CheckableTag, cb: Rc<dyn Fn(&mut dyn Any)>) -> CheckableTag;
    fn dropdown_select(&self, dd: Dropdown, cb: AnyStrTxCb) -> Dropdown;
    fn button_press(&self, btn: Button, cb: AnyTxCb) -> Button;
}

pub(crate) struct TypedToolbarBinder<S: 'static>(pub(crate) PhantomData<fn(&mut S)>);

impl<S: 'static> ToolbarWidgetBinder for TypedToolbarBinder<S> {
    fn state_type_id(&self) -> TypeId {
        TypeId::of::<S>()
    }

    fn search_hooks<'a>(
        &self,
        mut si: SearchInput<'a>,
        on_change: Option<AnyTxCb>,
        on_search: Option<AnyTxCb>,
        on_clear: Option<AnyTxCb>,
    ) -> SearchInput<'a> {
        if let Some(cb) = on_change {
            si = si.on_change::<S>(move |s, tx| cb(s, tx));
        }
        if let Some(cb) = on_search {
            si = si.on_search::<S>(move |s, tx| cb(s, tx));
        }
        if let Some(cb) = on_clear {
            si = si.on_clear::<S>(move |s, tx| cb(s, tx));
        }
        si
    }

    fn segmented_change(&self, seg: Segmented, cb: AnyStrTxCb) -> Segmented {
        seg.on_change::<S>(move |s, v, tx| cb(s, v, tx))
    }

    fn select_hooks<'a>(
        &self,
        sel: Select<'a>,
        choose: AnyStrTxCb,
        clear: AnyTxCb,
    ) -> Select<'a> {
        sel.on_choose::<S>(move |s, v, tx| choose(s, v, tx))
            .on_clear::<S>(move |s, tx| clear(s, tx))
    }

    fn tag_change(&self, tag: CheckableTag, cb: Rc<dyn Fn(&mut dyn Any)>) -> CheckableTag {
        tag.on_change::<S>(move |s| cb(s))
    }

    fn dropdown_select(&self, dd: Dropdown, cb: AnyStrTxCb) -> Dropdown {
        dd.on_select::<S>(move |s, k, tx| cb(s, k, tx))
    }

    fn button_press(&self, btn: Button, cb: AnyTxCb) -> Button {
        btn.on_press_tx::<S>(move |s, tx| cb(s, tx))
    }
}

fn density_to_key(d: DensityProfile) -> &'static str {
    match d {
        DensityProfile::Standard => "standard",
        DensityProfile::Compact => "compact",
        DensityProfile::DesktopCompact => "desktop-compact",
        DensityProfile::IdeDense => "ide-dense",
    }
}

fn density_from_key(k: &str) -> DensityProfile {
    match k {
        "compact" => DensityProfile::Compact,
        "desktop-compact" => DensityProfile::DesktopCompact,
        "ide-dense" => DensityProfile::IdeDense,
        _ => DensityProfile::Standard,
    }
}

pub(crate) fn render_pro_toolbar(tb: ProToolbar, cx: &UiCtx) -> El {
    let scx = cx.with_scope(&tb.key);
    let theme = scx.theme();
    let loc = scx.locale_ext::<ProLocale>();
    let store = scx.store();
    let scope = scx.scope();
    let size = tb.size.unwrap_or(theme.component_size);

    let fallback_view = tb
        .default_view
        .clone()
        .or_else(|| tb.view_options.first().map(|o| o.value.clone()));
    let seed_snap = ProToolbarSnapshot {
        search: tb.default_search.clone(),
        view: fallback_view.clone(),
        filter: tb.default_filter.clone(),
        tags: tb.default_tags.clone(),
        density: tb.default_density,
    };
    let rt = store.get_or_insert_with(scope, RT_KEY, || seed_snap.clone());

    let cur_view = tb
        .active_view
        .clone()
        .or(rt.view.clone())
        .or(fallback_view.clone())
        .unwrap_or_default();
    let cur_filter = match &tb.filter_value {
        Some(v) => v.clone(),
        None => rt.filter.clone(),
    };
    let cur_tags = tb
        .selected_tags
        .clone()
        .unwrap_or_else(|| rt.tags.clone());
    let cur_density = tb.density.unwrap_or(rt.density);

    let mut left_items: Vec<El> = Vec::new();
    if let Some(title_slot) = tb.title {
        let title_el = match title_slot {
            Slot::Text(s) => text(s).font(theme.font_lg_strong()).color(theme.color_text),
            other => other.render_el(&scx),
        };
        let mut block = row().min_w(0.0).gap(6.0).center_y().child(title_el);
        if let Some(sub) = tb.sub_title {
            block = block.child(
                text(sub)
                    .font(theme.font_sm())
                    .color(theme.color_text_tertiary),
            );
        }
        left_items.push(block);
    }
    if let Some(total) = tb.total_count {
        left_items.push(
            Tag::new(loc.toolbar.format_total_count(total))
                .key(format!("{}/total", tb.key))
                .color(TagColor::Default)
                .build(&scx),
        );
    }

    let search_key = format!("{}/search", tb.key);
    if tb.show_search {
        let controlled_search = tb.search_value.is_some();
        let cur_search = tb.search_value.clone().unwrap_or(rt.search.clone());
        if controlled_search && read_uncontrolled_input(store, scope, &search_key) != cur_search {
            write_uncontrolled_input(store, scope, &search_key, &cur_search);
        }
        let seed_edit = TextEdit::new(&cur_search);
        let default_w = if theme.screens().width < 576.0 { 196.0 } else { 232.0 };
        let ph = tb
            .search_placeholder
            .clone()
            .unwrap_or_else(|| loc.toolbar.search_placeholder.clone());
        let mut si = SearchInput::new(&search_key, &seed_edit)
            .placeholder(ph)
            .size(size)
            .variant(tb.variant)
            .allow_clear(true)
            .width(tb.search_width.unwrap_or(default_w));
        if tb.search_enter_button {
            si = si.enter_button(loc.toolbar.search_action.clone());
        }
        if let Some(b) = &tb.binder {
            let (st_c, sc_c, sk_c) = (store.clone(), scope.to_owned(), search_key.clone());
            let cb_c = tb.on_search_change.clone();
            let (st_s, sc_s, sk_s) = (store.clone(), scope.to_owned(), search_key.clone());
            let cb_s = tb.on_search.clone();
            let (st_x, sc_x) = (store.clone(), scope.to_owned());
            let cb_x = tb.on_search_change.clone();
            si = b.search_hooks(
                si,
                Some(Rc::new(move |s, tx| {
                    let q = read_uncontrolled_input(&st_c, &sc_c, &sk_c);
                    if !controlled_search {
                        st_c.update(&sc_c, RT_KEY, ProToolbarSnapshot::default, |snap| {
                            snap.search = q.clone();
                        });
                    }
                    if let Some(cb) = &cb_c {
                        cb(s, &q, tx);
                    }
                })),
                Some(Rc::new(move |s, tx| {
                    let q = read_uncontrolled_input(&st_s, &sc_s, &sk_s);
                    if !controlled_search {
                        st_s.update(&sc_s, RT_KEY, ProToolbarSnapshot::default, |snap| {
                            snap.search = q.clone();
                        });
                    }
                    if let Some(cb) = &cb_s {
                        cb(s, &q, tx);
                    }
                })),
                Some(Rc::new(move |s, tx| {
                    if !controlled_search {
                        st_x.update(&sc_x, RT_KEY, ProToolbarSnapshot::default, |snap| {
                            snap.search.clear();
                        });
                    }
                    if let Some(cb) = &cb_x {
                        cb(s, "", tx);
                    }
                })),
            );
        }
        left_items.push(si.build(&scx));
    }

    if !tb.view_options.is_empty() {
        let seg_opts = tb
            .view_options
            .into_iter()
            .map(ProToolbarViewOption::into_segmented)
            .collect();
        let mut seg = Segmented::new(format!("{}/view", tb.key), seg_opts, cur_view)
            .size(size);
        if let Some(b) = &tb.binder {
            let controlled_view = tb.active_view.is_some();
            let (st_v, sc_v) = (store.clone(), scope.to_owned());
            let cb_v = tb.on_view_change.clone();
            seg = b.segmented_change(
                seg,
                Rc::new(move |s, v, tx| {
                    if !controlled_view {
                        st_v.update(&sc_v, RT_KEY, ProToolbarSnapshot::default, |snap| {
                            snap.view = Some(v.to_owned());
                        });
                    }
                    if let Some(cb) = &cb_v {
                        cb(s, v, tx);
                    }
                }),
            );
        }
        left_items.push(seg.build(&scx));
    }

    if !tb.filter_options.is_empty() {
        let fph = tb
            .filter_placeholder
            .clone()
            .unwrap_or_else(|| loc.toolbar.filter_placeholder.clone());
        let mut sel = Select::new(format!("{}/filter", tb.key), tb.filter_options)
            .placeholder(fph)
            .size(size)
            .variant(tb.variant)
            .allow_clear(true)
            .width(tb.filter_width.unwrap_or(160.0))
            .value(cur_filter.as_deref());
        if let Some(b) = &tb.binder {
            let controlled_f = tb.filter_value.is_some();
            let (st_f, sc_f) = (store.clone(), scope.to_owned());
            let cb_f = tb.on_filter_change.clone();
            let (st_fx, sc_fx) = (store.clone(), scope.to_owned());
            let cb_fx = tb.on_filter_change.clone();
            sel = b.select_hooks(
                sel,
                Rc::new(move |s, v, tx| {
                    if !controlled_f {
                        st_f.update(&sc_f, RT_KEY, ProToolbarSnapshot::default, |snap| {
                            snap.filter = Some(v.to_owned());
                        });
                    }
                    if let Some(cb) = &cb_f {
                        cb(s, Some(v), tx);
                    }
                }),
                Rc::new(move |s, tx| {
                    if !controlled_f {
                        st_fx.update(&sc_fx, RT_KEY, ProToolbarSnapshot::default, |snap| {
                            snap.filter = None;
                        });
                    }
                    if let Some(cb) = &cb_fx {
                        cb(s, None, tx);
                    }
                }),
            );
        }
        left_items.push(sel.build(&scx));
    }

    if !tb.filter_tags.is_empty() {
        let controlled_tags = tb.selected_tags.is_some();
        let mut tag_row = row()
            .key(format!("{}/tags", tb.key))
            .min_w(0.0)
            .flex_wrap()
            .gap(6.0)
            .center_y();
        for tg in tb.filter_tags {
            let checked = cur_tags.iter().any(|k| k == &tg.key);
            let mut ctag = CheckableTag::new(
                format!("{}/tag/{}", tb.key, tg.key),
                tg.label,
                checked,
            )
            .disabled(tg.disabled);
            if let Some(ic) = tg.icon {
                ctag = ctag.icon(ic);
            }
            if let Some(b) = &tb.binder {
                let t_key = tg.key;
                let (st_t, sc_t) = (store.clone(), scope.to_owned());
                let cb_t = tb.on_tags_change.clone();
                let cur_t_snap = cur_tags.clone();
                ctag = b.tag_change(
                    ctag,
                    Rc::new(move |s| {
                        let mut next = if controlled_tags {
                            cur_t_snap.clone()
                        } else {
                            st_t.get::<ProToolbarSnapshot>(&sc_t, RT_KEY)
                                .map_or_else(|| cur_t_snap.clone(), |snap| snap.tags)
                        };
                        if let Some(pos) = next.iter().position(|x| x == &t_key) {
                            next.remove(pos);
                        } else {
                            next.push(t_key.clone());
                        }
                        if !controlled_tags {
                            st_t.update(&sc_t, RT_KEY, ProToolbarSnapshot::default, |snap| {
                                snap.tags = next.clone();
                            });
                        }
                        if let Some(cb) = &cb_t {
                            cb(s, next);
                        }
                    }),
                );
            }
            tag_row = tag_row.child(ctag.build(&scx));
        }
        left_items.push(tag_row);
    }

    let mut right_items: Vec<El> = Vec::new();
    if tb.show_reset {
        let lbl = tb
            .reset_label
            .unwrap_or_else(|| loc.toolbar.reset.clone());
        let mut btn = Button::new(lbl)
            .key(format!("{}/reset", tb.key))
            .size(size)
            .icon(&icons::UNDO);
        let (st_r, sc_r, sk_r) = (store.clone(), scope.to_owned(), search_key.clone());
        let seed_r = seed_snap;
        let on_rst = tb.on_reset;
        let run_reset = move |s_opt: Option<&mut dyn Any>, tx: &mut Tx| {
            write_uncontrolled_input(&st_r, &sc_r, &sk_r, &seed_r.search);
            st_r.set(&sc_r, RT_KEY, seed_r.clone());
            if let Some(st_any) = s_opt
                && let Some(cb) = &on_rst
            {
                cb(st_any, tx);
            }
        };
        btn = if let Some(b) = &tb.binder {
            b.button_press(btn, Rc::new(move |s, tx| run_reset(Some(s), tx)))
        } else {
            btn.on_press_handler(TxHandler::from_erased(move |_, tx| run_reset(None, tx)))
        };
        right_items.push(btn.build(&scx));
    }

    if tb.show_density {
        let trig = if tb.compact_buttons {
            Button::icon_only(&icons::COMPRESS)
                .key(format!("{}/density-btn", tb.key))
                .size(size)
                .tooltip(loc.toolbar.density.clone())
                .build(&scx)
        } else {
            Button::new(format!(
                "{}: {}",
                loc.toolbar.density,
                loc.toolbar.density_label(cur_density)
            ))
            .key(format!("{}/density-btn", tb.key))
            .size(size)
            .icon(&icons::COMPRESS)
            .build(&scx)
        };
        let items = [
            DensityProfile::Standard,
            DensityProfile::Compact,
            DensityProfile::DesktopCompact,
            DensityProfile::IdeDense,
        ]
        .into_iter()
        .map(|p| {
            DropdownItem::new(density_to_key(p), loc.toolbar.density_label(p))
                .selected(cur_density == p)
        })
        .collect();
        let mut dd = Dropdown::new(format!("{}/density", tb.key), trig, items)
            .trigger(DropdownTrigger::Click);
        if let Some(b) = &tb.binder {
            let controlled_d = tb.density.is_some();
            let (st_d, sc_d) = (store.clone(), scope.to_owned());
            let cb_d = tb.on_density_change.clone();
            dd = b.dropdown_select(
                dd,
                Rc::new(move |s, k, tx| {
                    let picked = density_from_key(k);
                    if !controlled_d {
                        st_d.update(&sc_d, RT_KEY, ProToolbarSnapshot::default, |snap| {
                            snap.density = picked;
                        });
                    }
                    if let Some(cb) = &cb_d {
                        cb(s, picked, tx);
                    }
                }),
            );
        }
        right_items.push(dd.build(&scx));
    }

    if tb.show_columns {
        let lbl = tb
            .columns_label
            .unwrap_or_else(|| loc.toolbar.columns.clone());
        let mut btn = if tb.compact_buttons {
            Button::icon_only(&icons::MENU).tooltip(lbl)
        } else {
            Button::new(lbl).icon(&icons::MENU)
        }
        .key(format!("{}/columns", tb.key))
        .size(size);
        if let Some(b) = &tb.binder
            && let Some(cb) = tb.on_columns_press
        {
            btn = b.button_press(btn, cb);
        }
        right_items.push(btn.build(&scx));
    }

    if tb.show_reload {
        let lbl = tb
            .reload_label
            .unwrap_or_else(|| loc.toolbar.reload.clone());
        let mut btn = if tb.compact_buttons {
            Button::icon_only(&icons::RELOAD).tooltip(lbl)
        } else {
            Button::new(lbl).icon(&icons::RELOAD)
        }
        .key(format!("{}/reload", tb.key))
        .size(size)
        .loading(tb.loading);
        if let Some(b) = &tb.binder
            && let Some(cb) = tb.on_reload
        {
            btn = b.button_press(btn, cb);
        }
        right_items.push(btn.build(&scx));
    }

    right_items.extend(tb.actions);
    if let Some(extra) = tb.extra {
        right_items.push(extra.render_el(&scx));
    }

    let left_row = row()
        .key(format!("{}/left", tb.key))
        .min_w(0.0)
        .max_w_full()
        .flex_wrap()
        .gaps(8.0, 8.0)
        .center_y()
        .children(left_items);
    let right_row = row()
        .key(format!("{}/right", tb.key))
        .min_w(0.0)
        .max_w_full()
        .flex_wrap()
        .gaps(8.0, 8.0)
        .center_y()
        .children(right_items);
    let main_row = row()
        .key(format!("{}/row", tb.key))
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gaps(8.0, 12.0)
        .center_y()
        .justify_between()
        .child(left_row)
        .child(right_row);

    let mut root = col()
        .key(tb.key.clone())
        .w_full()
        .min_w(0.0)
        .gap(theme.padding_sm);
    if tb.bordered {
        root = root
            .padding(12.0)
            .radius(theme.border_radius_lg)
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border_secondary)
            .border_layout();
    }
    root = root.child(main_row);

    if tb.selected_count > 0 {
        let mut clear_btn = Button::new(loc.toolbar.clear_selection.clone())
            .key(format!("{}/clear-sel", tb.key))
            .size(ComponentSize::Small)
            .link_btn();
        if let Some(b) = &tb.binder
            && let Some(cb) = tb.on_clear_selection
        {
            clear_btn = b.button_press(clear_btn, cb);
        }
        let bulk_btns: Vec<El> = tb
            .bulk_actions
            .into_iter()
            .map(|act| {
                let mut b = Button::new(act.label)
                    .key(format!("{}/bulk/{}", tb.key, act.key))
                    .size(ComponentSize::Small)
                    .danger(act.danger)
                    .disabled(act.disabled);
                if let Some(ic) = act.icon {
                    b = b.icon(ic);
                }
                if let Some(h) = act.on_press {
                    b = b.on_press_handler(h);
                }
                b.build(&scx)
            })
            .collect();

        let sel_bar = row()
            .key(format!("{}/selection-bar", tb.key))
            .w_full()
            .min_w(0.0)
            .flex_wrap()
            .gaps(8.0, 8.0)
            .px(12.0)
            .py(6.0)
            .radius(theme.border_radius)
            .fill(theme.primary.bg)
            .border(1.0, theme.primary.border)
            .border_layout()
            .center_y()
            .justify_between()
            .child(
                row()
                    .min_w(0.0)
                    .max_w_full()
                    .flex_wrap()
                    .gap(6.0)
                    .center_y()
                    .child(
                        Tag::new(loc.toolbar.format_selected_count(tb.selected_count))
                            .color(TagColor::Processing)
                            .build(&scx),
                    )
                    .child(clear_btn.build(&scx)),
            )
            .child(
                row()
                    .min_w(0.0)
                    .max_w_full()
                    .flex_wrap()
                    .gaps(6.0, 8.0)
                    .center_y()
                    .children(bulk_btns),
            );
        root = root.child(sel_bar);
    }

    if tb.empty {
        let empty_msg = tb
            .empty_text
            .unwrap_or_else(|| loc.toolbar.empty_text.clone());
        root = root.child(
            Empty::new()
                .key(format!("{}/empty", tb.key))
                .simple(true)
                .description(empty_msg)
                .build(&scx),
        );
    }

    root
}
