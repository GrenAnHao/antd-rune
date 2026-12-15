//! Per-field control builders and state synchronization for [`crate::SchemaForm`].

use std::any::Any;
use std::rc::Rc;

use antd_primitives::context::UiCtx;
use antd_primitives::store::WidgetStore;
use antd_tokens::calendar::CalendarDate;
use antd_tokens::types::{ValidateStatus, Variant};
use antd_widgets::data_entry::{
    Checkbox, CheckboxGroup, DatePicker, Input, InputNumber, PasswordInput, RadioGroup, Select,
    SelectMode, Switch, TextArea, read_uncontrolled_input, write_uncontrolled_input,
};
use rune::{El, TextEdit, Tx};

use crate::locale::ProLocale;
use crate::schema_form::{
    SchemaField, SchemaFieldKind, SchemaFormRtState, SchemaFormValues, SchemaValue,
    SchemaValuesErasedFn, SchemaWidgetBinder,
};
use crate::schema_form_render::RT_KEY;

#[allow(clippy::too_many_arguments)]
fn apply_field_value_update(
    s: &mut dyn Any,
    tx: &mut Tx,
    store: &WidgetStore,
    scope: &str,
    fname: &str,
    next_val: SchemaValue,
    is_controlled: bool,
    base_values: &SchemaFormValues,
    on_values_change: &Option<SchemaValuesErasedFn>,
) {
    let updated_rt = store.update(scope, RT_KEY, SchemaFormRtState::default, |rt| {
        rt.touched.insert(fname.to_owned());
        if !is_controlled {
            rt.values.set(fname, next_val.clone());
        }
    });
    if let Some(cb) = on_values_change {
        let mut next_vals = if is_controlled {
            base_values.clone()
        } else {
            updated_rt.values
        };
        next_vals.set(fname, next_val);
        cb(s, next_vals, tx);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_field_control(
    field: &SchemaField,
    field_key: &str,
    cur_val: &SchemaValue,
    status_opt: Option<ValidateStatus>,
    variant: Variant,
    form_disabled: bool,
    is_controlled: bool,
    binder: Option<&Rc<dyn SchemaWidgetBinder>>,
    store: &WidgetStore,
    scope: &str,
    loc: &ProLocale,
    base_values: &SchemaFormValues,
    on_values_change: &Option<SchemaValuesErasedFn>,
    cx: &UiCtx,
) -> El {
    let disabled = form_disabled || field.disabled;
    let label = field.display_label();

    let make_emit_val = || {
        let fname = field.name.clone();
        let st = store.clone();
        let sc = scope.to_owned();
        let bv = base_values.clone();
        let ov_cb = on_values_change.clone();
        Rc::new(move |s: &mut dyn Any, next_val: SchemaValue, tx: &mut Tx| {
            apply_field_value_update(s, tx, &st, &sc, &fname, next_val, is_controlled, &bv, &ov_cb);
        })
    };

    match &field.kind {
        SchemaFieldKind::Text => {
            let cur_txt = cur_val.as_str().to_owned();
            if is_controlled && read_uncontrolled_input(store, scope, field_key) != cur_txt {
                write_uncontrolled_input(store, scope, field_key, &cur_txt);
            }
            let seed = TextEdit::new(&cur_txt);
            let ph = field
                .placeholder
                .clone()
                .unwrap_or_else(|| loc.form.format_input_placeholder(label));
            let mut inp = Input::new(field_key, &seed)
                .placeholder(ph)
                .variant(variant)
                .status_opt(status_opt)
                .disabled(disabled)
                .allow_clear(field.allow_clear)
                .show_count(field.show_count);
            if let Some(max) = field.max_length {
                inp = inp.max_length(max);
            }
            if let Some(ic) = &field.prefix_icon {
                inp = inp.prefix_icon(ic.clone());
            }
            if let Some(b) = binder {
                let emit = make_emit_val();
                let (st, sc, fk) = (store.clone(), scope.to_owned(), field_key.to_owned());
                inp = b.input_change(
                    inp,
                    Rc::new(move |s, tx| {
                        let txt = read_uncontrolled_input(&st, &sc, &fk);
                        emit(s, SchemaValue::Text(txt), tx);
                    }),
                );
            }
            inp.build(cx)
        }
        SchemaFieldKind::Password => {
            let cur_txt = cur_val.as_str().to_owned();
            if is_controlled && read_uncontrolled_input(store, scope, field_key) != cur_txt {
                write_uncontrolled_input(store, scope, field_key, &cur_txt);
            }
            let seed = TextEdit::new(&cur_txt);
            let ph = field
                .placeholder
                .clone()
                .unwrap_or_else(|| loc.form.format_input_placeholder(label));
            let mut inp = PasswordInput::new(field_key, &seed, false)
                .placeholder(ph)
                .variant(variant)
                .status_opt(status_opt)
                .disabled(disabled)
                .allow_clear(field.allow_clear);
            if let Some(ic) = &field.prefix_icon {
                inp = inp.prefix_icon(ic.clone());
            }
            if let Some(b) = binder {
                let emit = make_emit_val();
                let (st, sc, fk) = (store.clone(), scope.to_owned(), field_key.to_owned());
                inp = b.password_change(
                    inp,
                    Rc::new(move |s, tx| {
                        let txt = read_uncontrolled_input(&st, &sc, &fk);
                        emit(s, SchemaValue::Text(txt), tx);
                    }),
                );
            }
            inp.build(cx)
        }
        SchemaFieldKind::TextArea => {
            let cur_txt = cur_val.as_str().to_owned();
            if is_controlled && read_uncontrolled_input(store, scope, field_key) != cur_txt {
                write_uncontrolled_input(store, scope, field_key, &cur_txt);
            }
            let seed = TextEdit::new(&cur_txt);
            let ph = field
                .placeholder
                .clone()
                .unwrap_or_else(|| loc.form.format_input_placeholder(label));
            let mut ta = TextArea::new(field_key, &seed)
                .placeholder(ph)
                .variant(variant)
                .status_opt(status_opt)
                .disabled(disabled)
                .allow_clear(field.allow_clear)
                .show_count(field.show_count);
            if let Some(r) = field.rows {
                ta = ta.rows(r);
            }
            if let Some(max) = field.max_length {
                ta = ta.max_length(max);
            }
            if let Some(b) = binder {
                let emit = make_emit_val();
                let (st, sc, fk) = (store.clone(), scope.to_owned(), field_key.to_owned());
                ta = b.textarea_change(
                    ta,
                    Rc::new(move |s, tx| {
                        let txt = read_uncontrolled_input(&st, &sc, &fk);
                        emit(s, SchemaValue::Text(txt), tx);
                    }),
                );
            }
            ta.build(cx)
        }
        SchemaFieldKind::Number => {
            let mut num = InputNumber::new_opt(field_key, cur_val.as_f64())
                .variant(variant)
                .status_opt(status_opt)
                .disabled(disabled)
                .allow_clear(field.allow_clear)
                .block(true);
            if let Some(ph) = &field.placeholder {
                num = num.placeholder(ph);
            } else {
                num = num.placeholder(loc.form.format_input_placeholder(label));
            }
            if let Some(min) = field.min { num = num.min(min); }
            if let Some(max) = field.max { num = num.max(max); }
            if let Some(step) = field.step { num = num.step(step); }
            if let Some(prec) = field.precision { num = num.precision(prec); }
            if let Some(ic) = &field.prefix_icon {
                num = num.prefix_icon(ic.clone());
            }
            if let Some(b) = binder {
                let emit = make_emit_val();
                num = b.number_change(
                    num,
                    Rc::new(move |s, opt, tx| emit(s, SchemaValue::Number(opt), tx)),
                );
            }
            num.build(cx)
        }
        SchemaFieldKind::Select(options) => {
            let ph = field
                .placeholder
                .clone()
                .unwrap_or_else(|| loc.form.format_select_placeholder(label));
            let mut sel = Select::new(field_key, options.clone())
                .placeholder(ph)
                .variant(variant)
                .disabled(disabled)
                .allow_clear(field.allow_clear)
                .searchable(field.searchable);
            if let Some(st) = status_opt {
                sel = sel.status(st);
            }
            if field.multiple {
                sel = sel
                    .mode(SelectMode::Multiple)
                    .values(cur_val.as_list().to_vec());
            } else {
                let v_opt = (!cur_val.as_str().is_empty()).then(|| cur_val.as_str());
                sel = sel.value(v_opt);
            }
            if let Some(b) = binder {
                if field.multiple {
                    let emit = make_emit_val();
                    sel = b.select_values(
                        sel,
                        Rc::new(move |s, vals, tx| emit(s, SchemaValue::List(vals), tx)),
                    );
                } else {
                    let emit_c = make_emit_val();
                    let emit_x = make_emit_val();
                    sel = b.select_choose(
                        sel,
                        Rc::new(move |s, val, tx| emit_c(s, SchemaValue::Text(val.to_owned()), tx)),
                        Rc::new(move |s, tx| emit_x(s, SchemaValue::Empty, tx)),
                    );
                }
            }
            sel.build(cx)
        }
        SchemaFieldKind::Switch => {
            let cur_bool = cur_val.as_bool();
            let mut sw = Switch::new(field_key, cur_bool)
                .label(label.to_owned())
                .disabled(disabled);
            if let Some(ct) = &field.checked_text {
                sw = sw.checked_children(ct);
            }
            if let Some(ut) = &field.unchecked_text {
                sw = sw.unchecked_children(ut);
            }
            if let Some(b) = binder {
                let fname = field.name.clone();
                let (st, sc) = (store.clone(), scope.to_owned());
                let bv = base_values.clone();
                let ov_cb = on_values_change.clone();
                sw = b.switch_change(
                    sw,
                    Rc::new(move |s, tx| {
                        let next = if is_controlled {
                            !bv.bool(&fname)
                        } else {
                            !st.get::<SchemaFormRtState>(&sc, RT_KEY)
                                .map_or(cur_bool, |rt| rt.values.bool(&fname))
                        };
                        apply_field_value_update(
                            s,
                            tx,
                            &st,
                            &sc,
                            &fname,
                            SchemaValue::Bool(next),
                            is_controlled,
                            &bv,
                            &ov_cb,
                        );
                    }),
                );
            }
            sw.build(cx)
        }
        SchemaFieldKind::Checkbox => {
            let cur_bool = cur_val.as_bool();
            let cb_lbl = field
                .checkbox_label
                .as_deref()
                .unwrap_or(label)
                .to_owned();
            let mut cb = Checkbox::new(field_key, cur_bool)
                .label(cb_lbl)
                .disabled(disabled);
            if let Some(b) = binder {
                let fname = field.name.clone();
                let (st, sc) = (store.clone(), scope.to_owned());
                let bv = base_values.clone();
                let ov_cb = on_values_change.clone();
                cb = b.checkbox_change(
                    cb,
                    Rc::new(move |s, tx| {
                        let next = if is_controlled {
                            !bv.bool(&fname)
                        } else {
                            !st.get::<SchemaFormRtState>(&sc, RT_KEY)
                                .map_or(cur_bool, |rt| rt.values.bool(&fname))
                        };
                        apply_field_value_update(
                            s,
                            tx,
                            &st,
                            &sc,
                            &fname,
                            SchemaValue::Bool(next),
                            is_controlled,
                            &bv,
                            &ov_cb,
                        );
                    }),
                );
            }
            cb.build(cx)
        }
        SchemaFieldKind::CheckboxGroup(options) => {
            let cur_list = cur_val.as_list().to_vec();
            let mut cg = CheckboxGroup::new(field_key, options.clone(), cur_list)
                .vertical(field.vertical)
                .disabled(disabled);
            if let Some(b) = binder {
                let fname = field.name.clone();
                let (st, sc) = (store.clone(), scope.to_owned());
                let bv = base_values.clone();
                let ov_cb = on_values_change.clone();
                cg = b.checkbox_group_toggle(
                    cg,
                    Rc::new(move |s, opt_val, tx| {
                        let mut next_list = if is_controlled {
                            bv.list(&fname).to_vec()
                        } else {
                            st.get::<SchemaFormRtState>(&sc, RT_KEY)
                                .map_or_else(Vec::new, |rt| rt.values.list(&fname).to_vec())
                        };
                        if let Some(pos) = next_list.iter().position(|x| x == opt_val) {
                            next_list.remove(pos);
                        } else {
                            next_list.push(opt_val.to_owned());
                        }
                        apply_field_value_update(
                            s,
                            tx,
                            &st,
                            &sc,
                            &fname,
                            SchemaValue::List(next_list),
                            is_controlled,
                            &bv,
                            &ov_cb,
                        );
                    }),
                );
            }
            cg.build(cx)
        }
        SchemaFieldKind::Radio(options) => {
            let mut rg = RadioGroup::new(field_key, options.clone(), cur_val.as_str())
                .option_type(field.radio_option_type)
                .button_style(field.radio_button_style)
                .vertical(field.vertical)
                .disabled(disabled);
            if let Some(b) = binder {
                let emit = make_emit_val();
                rg = b.radio_change(
                    rg,
                    Rc::new(move |s, v, tx| emit(s, SchemaValue::Text(v.to_owned()), tx)),
                );
            }
            rg.build(cx)
        }
        SchemaFieldKind::Date => {
            let cur_date = cur_val.as_date();
            let view_month = field
                .view_month
                .or(cur_date)
                .unwrap_or_else(|| CalendarDate::new(2026, 12, 1));
            let mut dp = DatePicker::new(field_key, cur_date, view_month)
                .picker(field.picker_mode)
                .variant(variant)
                .status_opt(status_opt)
                .disabled(disabled)
                .allow_clear(field.allow_clear)
                .show_today(field.show_today)
                .block(true);
            if let Some(ph) = &field.placeholder {
                dp = dp.placeholder(ph);
            }
            if let Some(min_d) = field.min_date {
                dp = dp.min_date(min_d);
            }
            if let Some(max_d) = field.max_date {
                dp = dp.max_date(max_d);
            }
            if let Some(b) = binder {
                let emit = make_emit_val();
                dp = b.date_change(
                    dp,
                    Rc::new(move |s, d, tx| emit(s, SchemaValue::Date(d), tx)),
                );
            }
            dp.build(cx)
        }
    }
}
