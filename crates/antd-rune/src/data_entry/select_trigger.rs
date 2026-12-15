//! Keyboard loop and trigger/tag chip rendering helpers for [`Select`](super::Select).

use std::rc::Rc;

use rune::{Cursor, El, Key, KeyEvent, KeyHandler, el, row, text};
use rune_headless::StrHandler;

use super::select_chrome::clear_button;
use super::select_parts::{
    MaxTagCount, SelectLabelRender, SelectMaxTagPlaceholder, SelectOption, SelectPart,
    SelectTagProps, SelectTagRender, SelectTokenizerFn, SelectUiState,
    compute_responsive_visible_count, contains_any_separator, split_tokens, step_enabled,
};
use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{FieldChrome, IconSource, PartModifiers, PopupFrame, Slot};
use crate::types::{ComponentSize, ValidateStatus, Variant};

pub(crate) type SelectAddBatchHandler =
    Rc<dyn Fn(rune::StateAccess<'_>, &[String], &mut rune::Tx)>;

pub(crate) struct SelectKbConfig {
    pub(crate) key: String,
    pub(crate) values: Vec<String>,
    pub(crate) enabled: Vec<usize>,
    pub(crate) is_multi: bool,
    pub(crate) seps: Vec<String>,
    pub(crate) tokenizer: Option<SelectTokenizerFn>,
    pub(crate) cur_selected: Vec<String>,
    pub(crate) emit_choose: StrHandler,
    pub(crate) emit_add_batch: SelectAddBatchHandler,
    pub(crate) close_handler: rune::TxHandler,
    pub(crate) toggle_handler: Option<rune::TxHandler>,
    pub(crate) on_search: Option<StrHandler>,
}

pub(crate) fn build_select_key_handler(
    cx: &UiCtx,
    cfg: Rc<SelectKbConfig>,
    open_now: bool,
    capture_text: bool,
) -> KeyHandler {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| match &ev.key {
        Key::Down | Key::Up | Key::Home | Key::End => {
            if !open_now {
                if ev.key == Key::Down || ev.key == Key::Up {
                    if let Some(t) = &cfg.toggle_handler {
                        t.call(s, tx);
                    }
                    return true;
                }
                return false;
            }
            let mut chosen_idx = None;
            store.update(&scope, &cfg.key, SelectUiState::default, |st| {
                let next = match &ev.key {
                    Key::Home => cfg.enabled.first().copied(),
                    Key::End => cfg.enabled.last().copied(),
                    Key::Down => step_enabled(&cfg.enabled, st.active_idx, 1),
                    Key::Up => step_enabled(&cfg.enabled, st.active_idx, -1),
                    _ => st.active_idx,
                };
                st.active_idx = next;
                chosen_idx = next;
            });
            if let Some(idx) = chosen_idx {
                tx.scroll_into_view(&format!("{}/opt-{idx}", cfg.key));
            }
            true
        }
        Key::Enter => {
            if !open_now {
                if let Some(t) = &cfg.toggle_handler {
                    t.call(s, tx);
                }
                return true;
            }
            if capture_text && cfg.tokenizer.is_some() {
                let raw_q = store
                    .get::<SelectUiState>(&scope, &cfg.key)
                    .map(|st| st.query)
                    .unwrap_or_default();
                if !raw_q.trim().is_empty() {
                    let tokens = split_tokens(&raw_q, &cfg.seps, cfg.tokenizer.as_ref());
                    (cfg.emit_add_batch)(s.reborrow(), &tokens, tx);
                    store.update(&scope, &cfg.key, SelectUiState::default, |st| {
                        st.query.clear();
                        st.active_idx = None;
                    });
                    if let Some(cb) = &cfg.on_search {
                        cb(s, "", tx);
                    }
                    return true;
                }
            }
            let pick_i = store
                .get::<SelectUiState>(&scope, &cfg.key)
                .and_then(|st| st.active_idx)
                .filter(|i| cfg.enabled.contains(i))
                .or_else(|| cfg.enabled.first().copied());
            if let Some(idx) = pick_i
                && let Some(v) = cfg.values.get(idx)
            {
                (cfg.emit_choose)(s.reborrow(), v, tx);
                if !cfg.is_multi {
                    cfg.close_handler.call(s, tx);
                }
            }
            true
        }
        Key::Text(txt) if capture_text && open_now => {
            if !txt.chars().all(char::is_control) {
                let mut updated_q = String::new();
                store.update(&scope, &cfg.key, SelectUiState::default, |st| {
                    st.query.push_str(txt);
                    st.active_idx = None;
                    updated_q = st.query.clone();
                });
                let should_tokenize = (!cfg.seps.is_empty()
                    && contains_any_separator(txt, &cfg.seps))
                    || (cfg.is_multi && cfg.tokenizer.is_some() && txt.chars().count() > 1);
                if should_tokenize {
                    let tokens = split_tokens(&updated_q, &cfg.seps, cfg.tokenizer.as_ref());
                    (cfg.emit_add_batch)(s.reborrow(), &tokens, tx);
                    store.update(&scope, &cfg.key, SelectUiState::default, |st| {
                        st.query.clear();
                    });
                    if let Some(cb) = &cfg.on_search {
                        cb(s, "", tx);
                    }
                } else if let Some(cb) = &cfg.on_search {
                    cb(s, &updated_q, tx);
                }
                tx.instant();
                return true;
            }
            false
        }
        Key::Backspace if capture_text && open_now => {
            let was_empty = store
                .get::<SelectUiState>(&scope, &cfg.key)
                .is_none_or(|st| st.query.is_empty());
            if was_empty && cfg.is_multi {
                if let Some(last) = cfg.cur_selected.last() {
                    (cfg.emit_choose)(s, last, tx);
                }
                return true;
            }
            let mut next_q = String::new();
            store.update(&scope, &cfg.key, SelectUiState::default, |st| {
                st.query.pop();
                st.active_idx = None;
                next_q = st.query.clone();
            });
            if let Some(cb) = &cfg.on_search {
                cb(s, &next_q, tx);
            }
            tx.instant();
            true
        }
        _ => false,
    })
}

pub(crate) struct SelectTriggerArgs<'a> {
    pub(crate) key: &'a str,
    pub(crate) trigger_key: String,
    pub(crate) options: &'a [SelectOption],
    pub(crate) labeled_fallbacks: &'a [(String, String)],
    pub(crate) cur_selected: &'a [String],
    pub(crate) placeholder: String,
    pub(crate) size: ComponentSize,
    pub(crate) variant: Variant,
    pub(crate) status: Option<ValidateStatus>,
    pub(crate) radius: f32,
    pub(crate) corners_override: Option<[f32; 4]>,
    pub(crate) border_sides_override: Option<[f32; 4]>,
    pub(crate) width: Option<f32>,
    pub(crate) measured_w: Option<f32>,
    pub(crate) disabled: bool,
    pub(crate) loading: bool,
    pub(crate) allow_clear: bool,
    pub(crate) is_open: bool,
    pub(crate) is_multi: bool,
    pub(crate) at_max: bool,
    pub(crate) has_search_active: bool,
    pub(crate) max_count: Option<usize>,
    pub(crate) max_tag_count: Option<MaxTagCount>,
    pub(crate) max_tag_placeholder: Option<SelectMaxTagPlaceholder>,
    pub(crate) label_render: Option<SelectLabelRender>,
    pub(crate) tag_render: Option<SelectTagRender>,
    pub(crate) prefix: Option<Slot>,
    pub(crate) suffix_icon: Option<IconSource>,
    pub(crate) suffix_slot: Option<Slot>,
    pub(crate) emit_choose: StrHandler,
    pub(crate) emit_clear: rune::TxHandler,
    pub(crate) close_handler: rune::TxHandler,
    pub(crate) toggle_handler: Option<rune::TxHandler>,
    pub(crate) key_handler: KeyHandler,
    pub(crate) parts: &'a PartModifiers<SelectPart>,
}

fn lookup_label<'a>(
    options: &'a [SelectOption],
    fallbacks: &'a [(String, String)],
    val: &'a str,
) -> &'a str {
    options
        .iter()
        .find(|o| o.value == val)
        .map(|o| o.label.as_str())
        .or_else(|| {
            fallbacks
                .iter()
                .find(|(v, _)| v == val)
                .map(|(_, l)| l.as_str())
        })
        .unwrap_or(val)
}

pub(crate) fn build_select_trigger(cx: &UiCtx, args: SelectTriggerArgs<'_>) -> El {
    let theme = cx.theme();
    let h = theme.size_height(args.size);
    let font = theme.size_font(args.size);
    let pad_x = if args.size == ComponentSize::Small { 7.0 } else { 11.0 };

    let tag_h = match args.size {
        ComponentSize::Small => (theme.control_height_sm - 6.0).max(16.0),
        ComponentSize::Middle => (theme.control_height - 8.0).max(20.0),
        ComponentSize::Large => (theme.control_height_lg - 8.0).max(28.0),
    };
    let tag_r = match args.size {
        ComponentSize::Small => theme.border_radius_xs,
        ComponentSize::Middle => theme.border_radius_sm,
        ComponentSize::Large => theme.border_radius,
    };
    let tag_font = if args.size == ComponentSize::Small {
        theme.font_sm()
    } else {
        theme.font_base()
    };

    let content_el = if args.cur_selected.is_empty() {
        text(args.placeholder.clone())
            .grow(1.0)
            .truncate()
            .font(font)
            .color(theme.color_text_placeholder)
    } else if !args.is_multi {
        let val = &args.cur_selected[0];
        if let Some(render_lbl) = &args.label_render {
            let matched_opt = args.options.iter().find(|o| &o.value == val);
            el().grow(1.0).min_w(0.0).child(render_lbl(cx, matched_opt, val))
        } else {
            let lbl = lookup_label(args.options, args.labeled_fallbacks, val);
            text(lbl.to_owned())
                .grow(1.0)
                .truncate()
                .font(font)
                .color(if args.disabled {
                    theme.color_text_disabled
                } else {
                    theme.color_text
                })
        }
    } else {
        let mut tags = row().grow(1.0).min_w(0.0).flex_wrap().gap(4.0).center_y();
        let filled_variant = args.variant == Variant::Filled && !args.disabled;
        let tag_bg = if filled_variant {
            theme.color_bg_container
        } else {
            theme.color_fill_secondary
        };
        let labels: Vec<String> = args
            .cur_selected
            .iter()
            .map(|v| lookup_label(args.options, args.labeled_fallbacks, v).to_owned())
            .collect();
        let visible_n = match args.max_tag_count {
            Some(MaxTagCount::Count(m)) => m.min(args.cur_selected.len()),
            Some(MaxTagCount::Responsive) => {
                let trigger_w = args.measured_w.or(args.width).unwrap_or(240.0);
                let avail = (trigger_w - 52.0).max(40.0);
                compute_responsive_visible_count(avail, &labels, tag_font.size)
            }
            None => args.cur_selected.len(),
        };
        for (idx, val) in args.cur_selected.iter().take(visible_n).enumerate() {
            let lbl = labels[idx].clone();
            let ch = args.emit_choose.clone();
            let v_close = val.clone();
            let close_h = rune::TxHandler::from_erased(move |s, tx| ch(s, &v_close, tx));
            let chip = if let Some(render_tag) = &args.tag_render {
                let custom = render_tag(
                    cx,
                    SelectTagProps {
                        label: lbl.clone(),
                        value: val.clone(),
                        disabled: args.disabled,
                        closable: !args.disabled,
                        on_close: close_h,
                    },
                );
                row().key(format!("{}/chip-{val}", args.key)).child(custom)
            } else {
                let mut c = row()
                    .key(format!("{}/chip-{val}", args.key))
                    .h(tag_h)
                    .pl(8.0)
                    .pr(if args.disabled { 8.0 } else { 4.0 })
                    .gap(4.0)
                    .center_y()
                    .radius(tag_r)
                    .fill(tag_bg)
                    .child(text(lbl.clone()).font(tag_font).color(if args.disabled {
                        theme.color_text_disabled
                    } else {
                        theme.color_text
                    }));
                if filled_variant {
                    c = c.border(1.0, theme.color_split).border_layout();
                }
                if !args.disabled {
                    let x = el()
                        .key(format!("{}/tag-x-{idx}", args.key))
                        .role("button")
                        .label(format!("Remove {lbl}"))
                        .w(14.0)
                        .h(14.0)
                        .center()
                        .hover_group_pointer()
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .preserve_focus_on_press(true)
                        .keyboard_focus_only()
                        .on_press(close_h)
                        .child(
                            AntIcon::new(&crate::icons::CLOSE)
                                .size(10.0)
                                .color(theme.color_text_tertiary)
                                .group_color(theme.color_text)
                                .build(cx),
                        );
                    c = c.child(x);
                }
                c
            };
            tags = tags.child(args.parts.apply_part(SelectPart::Tag, chip, theme));
        }
        if args.cur_selected.len() > visible_n {
            let extra = args.cur_selected.len() - visible_n;
            let omitted: Vec<SelectOption> = args.cur_selected[visible_n..]
                .iter()
                .map(|v| {
                    args.options
                        .iter()
                        .find(|o| &o.value == v)
                        .cloned()
                        .unwrap_or_else(|| {
                            SelectOption::new(
                                v.clone(),
                                lookup_label(args.options, args.labeled_fallbacks, v),
                            )
                        })
                })
                .collect();
            let rest_inner = if let Some(ph_fn) = &args.max_tag_placeholder {
                ph_fn(cx, &omitted)
            } else {
                text(format!("+{extra} ..."))
                    .font(tag_font)
                    .color(theme.color_text_secondary)
            };
            let rest = row()
                .key(format!("{}/tag-rest", args.key))
                .h(tag_h)
                .px(8.0)
                .center_y()
                .radius(tag_r)
                .fill(tag_bg)
                .child(rest_inner);
            tags = tags.child(args.parts.apply_part(SelectPart::Tag, rest, theme));
        }
        tags
    };

    let multi_py = ((h - tag_h) * 0.5 - 1.0).max(2.0);
    let mut trigger = row()
        .key(args.trigger_key.clone())
        .role("combobox")
        .label(args.placeholder)
        .expanded(args.is_open)
        .min_h(h)
        .pl(if args.is_multi && !args.cur_selected.is_empty() && args.prefix.is_none() {
            4.0
        } else {
            pad_x
        })
        .pr(pad_x)
        .py(if args.is_multi && !args.cur_selected.is_empty() {
            multi_py
        } else {
            0.0
        })
        .gap(6.0)
        .center_y()
        .corners(args.corners_override.unwrap_or([args.radius; 4]))
        .focusable(!args.disabled)
        .keyboard_focus_only();
    trigger =
        PopupFrame::attach_trigger_width_observer(trigger, cx, args.trigger_key.clone(), args.is_open);
    trigger = if let Some(w) = args.width {
        trigger.w(w)
    } else {
        trigger.w_full()
    };

    if let Some(pre) = args.prefix {
        let pre_c = if args.disabled {
            theme.color_text_disabled
        } else {
            theme.color_text_tertiary
        };
        let pre_el = el().color(pre_c).child(pre.render_styled(cx, font, pre_c));
        trigger = trigger.child(args.parts.apply_part(SelectPart::Prefix, pre_el, theme));
    }
    trigger = trigger.child(content_el);

    if args.is_multi && let Some(mc) = args.max_count {
        trigger = trigger.child(
            text(format!("{}/{mc}", args.cur_selected.len()))
                .font(theme.font_sm())
                .color(if args.at_max {
                    theme.warning.base
                } else {
                    theme.color_text_tertiary
                }),
        );
    }

    if args.allow_clear && !args.disabled && !args.cur_selected.is_empty() {
        let clr = clear_button(
            cx,
            format!("{}/clear", args.key),
            "Clear selection",
            Some(args.emit_clear),
        );
        trigger = trigger.child(args.parts.apply_part(SelectPart::ClearButton, clr, theme));
    }

    let suffix_c = if args.disabled {
        theme.color_text_disabled
    } else {
        theme.color_text_quaternary
    };
    let suffix_el = if args.loading {
        AntIcon::new(&crate::icons::LOADING)
            .size(12.0)
            .color(theme.color_text_quaternary)
            .spin(true)
            .build(cx)
    } else if let Some(slot) = args.suffix_slot {
        el().color(suffix_c).child(slot.render_styled(cx, font, suffix_c))
    } else if let Some(icon) = args.suffix_icon {
        AntIcon::new(icon).size(12.0).color(suffix_c).build(cx)
    } else {
        let glyph = if args.is_open && args.has_search_active {
            &crate::icons::SEARCH
        } else if args.is_open {
            &crate::icons::UP
        } else {
            &crate::icons::DOWN
        };
        AntIcon::new(glyph).size(12.0).color(suffix_c).build(cx)
    };
    let suffix_wrap = args
        .parts
        .apply_part(SelectPart::Suffix, el().w_fit().h(14.0).center().child(suffix_el), theme);
    trigger = trigger.child(suffix_wrap);

    let mut fc = FieldChrome::new(args.trigger_key)
        .variant(args.variant)
        .size(args.size)
        .status(args.status)
        .disabled(args.disabled)
        .focused(args.is_open)
        .track_focus_within(false)
        .corners(args.corners_override.unwrap_or([args.radius; 4]));
    if let Some(sides) = args.border_sides_override {
        fc = fc.border_sides(sides);
    }
    trigger = fc.apply(trigger, cx);
    if !args.disabled {
        trigger = trigger
            .cursor(Cursor::Pointer)
            .on_key_handler(args.key_handler);
        if let Some(t) = args.toggle_handler {
            trigger = trigger.on_press(t);
        }
        if args.is_open {
            trigger = trigger.on_escape_handler(args.close_handler);
        }
    } else {
        trigger = trigger.disabled(true).cursor(Cursor::NotAllowed);
    }
    args.parts.apply_part(SelectPart::Trigger, trigger, theme)
}
