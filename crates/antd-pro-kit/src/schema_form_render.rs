//! Rendering, `WidgetStore` state synchronization, responsive grid layout, and validation
//! execution for [`crate::SchemaForm`].

use std::any::Any;
use std::collections::BTreeSet;
use std::rc::Rc;

use antd_primitives::context::UiCtx;
use antd_primitives::store::WidgetStore;
use antd_tokens::locale::AntLocale;
use antd_tokens::types::ValidateStatus;
use antd_widgets::data_entry::{
    Form, FormItem, FormLayout, FormModel, FormRule, FormRuleKind, FormRulePattern,
    ValidateMessages, read_uncontrolled_input, write_uncontrolled_input,
};
use antd_widgets::general::Button;
use antd_widgets::layout::{Col, Row};
use rune::{El, Tx, TxHandler, col, row, text};

use crate::locale::ProLocale;
use crate::schema_form::{
    SchemaField, SchemaFieldError, SchemaFieldKind, SchemaForm, SchemaFormRtState,
    SchemaFormValues, SchemaValue,
};
use crate::schema_form_fields::build_field_control;

pub(crate) const RT_KEY: &str = "__schema_form_rt";

#[derive(Clone)]
struct FieldTextBinding {
    name: String,
    key: String,
    initial_text: String,
}

fn field_control_key(form_key: &str, name: &str) -> String {
    format!("{form_key}/field/{name}")
}

fn collect_seed_values(form: &SchemaForm) -> SchemaFormValues {
    let mut seed = form.initial_values.clone();
    for f in &form.fields {
        if seed.get(&f.name) == &SchemaValue::Empty
            && let Some(def) = &f.default_value
        {
            seed.set(&f.name, def.clone());
        }
    }
    seed
}

fn build_form_model_snapshot(values: &SchemaFormValues) -> FormModel {
    let mut model = FormModel::new();
    for (k, v) in values.iter() {
        model.set_value(k, v.to_form_value());
    }
    model
}

fn eval_form_rule(
    rule: &FormRule,
    field: &SchemaField,
    val: &SchemaValue,
    all_values: &SchemaFormValues,
    loc: &ProLocale,
    ant_loc: &AntLocale,
) -> Option<String> {
    let label = field.display_label();
    let pick_msg = |fallback: String| rule.message.clone().unwrap_or(fallback);
    match &rule.kind {
        FormRuleKind::Required => val.is_empty().then(|| {
            pick_msg(if field.is_selection_kind() {
                loc.form.format_required_select(label)
            } else {
                loc.form.format_required_input(label)
            })
        }),
        FormRuleKind::MinLen(min) => {
            let txt = val.as_str().trim();
            (!txt.is_empty() && txt.chars().count() < *min)
                .then(|| pick_msg(loc.form.format_min_length(label, *min)))
        }
        FormRuleKind::MaxLen(max) => {
            let txt = val.as_str();
            (txt.chars().count() > *max).then(|| pick_msg(loc.form.format_max_length(label, *max)))
        }
        FormRuleKind::MinNum(min) => val
            .as_f64()
            .is_some_and(|n| n < *min)
            .then(|| pick_msg(loc.form.format_min_number(label, *min))),
        FormRuleKind::MaxNum(max) => val
            .as_f64()
            .is_some_and(|n| n > *max)
            .then(|| pick_msg(loc.form.format_max_number(label, *max))),
        FormRuleKind::Pattern(pat) => {
            let txt = val.as_str().trim();
            if txt.is_empty() {
                return None;
            }
            let ok = match pat {
                FormRulePattern::Email => {
                    let parts: Vec<&str> = txt.split('@').collect();
                    parts.len() == 2 && !parts[0].is_empty() && parts[1].contains('.')
                }
                FormRulePattern::Url => {
                    txt.starts_with("http://") || txt.starts_with("https://")
                }
                FormRulePattern::AlphaNumeric => txt.chars().all(|c| c.is_ascii_alphanumeric()),
                FormRulePattern::Custom(f) => f(txt),
            };
            if ok {
                None
            } else {
                let msgs = ValidateMessages::default();
                let fb = match pat {
                    FormRulePattern::Email => msgs.resolve_email(label, ant_loc),
                    FormRulePattern::Url => msgs.resolve_url(label, ant_loc),
                    _ => loc.form.format_invalid_value(label),
                };
                Some(pick_msg(fb))
            }
        }
        FormRuleKind::Validator(f) => {
            let model = build_form_model_snapshot(all_values);
            match f(&model, &val.to_form_value()) {
                Ok(()) => None,
                Err(msg) => Some(rule.message.clone().unwrap_or(msg)),
            }
        }
    }
}

pub(crate) fn validate_field(
    field: &SchemaField,
    all_values: &SchemaFormValues,
    loc: &ProLocale,
    ant_loc: &AntLocale,
) -> (Option<String>, Option<String>) {
    if field.hidden {
        return (None, None);
    }
    let val = all_values.get(&field.name);
    let label = field.display_label();
    let mut first_err = field.external_error.clone();
    let mut first_warn = field.external_warning.clone();

    let has_explicit_required = field
        .rules
        .iter()
        .any(|r| matches!(r.kind, FormRuleKind::Required));
    if field.required && !has_explicit_required && val.is_empty() && first_err.is_none() {
        first_err = Some(if field.is_selection_kind() {
            loc.form.format_required_select(label)
        } else {
            loc.form.format_required_input(label)
        });
    }

    for rule in &field.rules {
        if let Some(msg) = eval_form_rule(rule, field, val, all_values, loc, ant_loc) {
            if rule.warning_only {
                if first_warn.is_none() {
                    first_warn = Some(msg);
                }
            } else if first_err.is_none() {
                first_err = Some(msg);
            }
        }
    }

    if first_err.is_none() {
        for v in &field.validators {
            if let Err(msg) = v(all_values, val) {
                first_err = Some(msg);
                break;
            }
        }
    }

    (first_err, first_warn)
}

fn resolve_responsive_col(field: &SchemaField, form_columns: u8, item: El) -> Col {
    let cols = form_columns.clamp(1, 6);
    let lg_span = (24 / cols).max(4);
    let mut col = if let Some(explicit) = field.spans.span {
        Col::new(explicit, item)
    } else {
        match cols {
            1 => Col::new(24, item),
            2 => Col::new(24, item).xs(24).sm(24).md(12),
            3 => Col::new(24, item).xs(24).sm(12).md(8),
            _ => Col::new(24, item).xs(24).sm(12).md(8).lg(lg_span),
        }
    };
    if let Some(v) = field.spans.xs { col = col.xs(v); }
    if let Some(v) = field.spans.sm { col = col.sm(v); }
    if let Some(v) = field.spans.md { col = col.md(v); }
    if let Some(v) = field.spans.lg { col = col.lg(v); }
    if let Some(v) = field.spans.xl { col = col.xl(v); }
    if let Some(v) = field.spans.xxl { col = col.xxl(v); }
    col
}

fn merge_text_inputs(
    base: &SchemaFormValues,
    bindings: &[FieldTextBinding],
    has_binder: bool,
    store: &WidgetStore,
    scope: &str,
) -> SchemaFormValues {
    if has_binder {
        return base.clone();
    }
    let mut merged = base.clone();
    for tb in bindings {
        let txt = read_uncontrolled_input(store, scope, &tb.key);
        if !txt.is_empty() {
            merged.set(&tb.name, SchemaValue::Text(txt));
        }
    }
    merged
}

pub(crate) fn render_schema_form(form: SchemaForm, cx: &UiCtx) -> El {
    let mut scx = cx.with_scope(&form.key);
    if let Some(vw) = form.viewport_width_override {
        scx = scx.with_theme(scx.theme().clone().with_viewport(vw));
    }
    let store = scx.store().clone();
    let scope = scx.scope().to_owned();
    let theme = scx.theme().clone();
    let loc = scx.locale_ext::<ProLocale>();
    let ant_loc = scx.locale().clone();

    let seed_values = collect_seed_values(&form);
    let is_controlled = form.controlled_values.is_some();
    let rt = store.get_or_insert_with(&scope, RT_KEY, || SchemaFormRtState {
        values: seed_values.clone(),
        touched: BTreeSet::new(),
        submitted: false,
    });
    let effective_values = form.controlled_values.clone().unwrap_or(rt.values);

    let mut text_bindings = Vec::new();
    for f in &form.fields {
        if matches!(
            f.kind,
            SchemaFieldKind::Text | SchemaFieldKind::Password | SchemaFieldKind::TextArea
        ) {
            text_bindings.push(FieldTextBinding {
                name: f.name.clone(),
                key: field_control_key(&form.key, &f.name),
                initial_text: seed_values.text(&f.name).to_owned(),
            });
        }
    }

    let visible_fields: Vec<SchemaField> = form.fields.into_iter().filter(|f| !f.hidden).collect();
    let fields_for_submit = visible_fields.clone();

    let form_key = form.key.clone();
    let layout = form.layout;
    let variant = form.variant;
    let size_opt = form.size;
    let disabled = form.disabled;
    let columns = form.columns;
    let gx = form.gutter_x;
    let gy = form.gutter_y;
    let validate_on_change = form.validate_on_change;
    let touched = rt.touched;
    let submitted = rt.submitted;
    let binder = form.binder.clone();
    let on_values_change = form.on_values_change.clone();
    let base_values_for_fields = effective_values.clone();

    let mut ant_form = Form::new()
        .key(form.key.clone())
        .layout(layout)
        .required_mark(form.required_mark)
        .colon(form.colon)
        .label_align(form.label_align)
        .label_wrap(form.label_wrap)
        .label_width(form.label_width)
        .disabled(disabled);
    if let Some(sz) = size_opt {
        ant_form = ant_form.size(sz);
    }

    if visible_fields.is_empty() {
        ant_form = ant_form.item(
            text(loc.form.empty_schema.clone())
                .font(theme.font_base())
                .color(theme.color_text_tertiary),
        );
    } else {
        let loc_f = loc.clone();
        let ant_loc_f = ant_loc.clone();
        let st_f = store.clone();
        let sc_f = scope.clone();
        let fk_f = form_key.clone();
        let binder_f = binder.clone();
        let ov_f = on_values_change.clone();
        ant_form = ant_form.item_fn(move |form_cx| {
            let inline_single = layout == FormLayout::Inline && columns == 1;
            let mut cols = Vec::with_capacity(visible_fields.len());
            let mut inline_items = Vec::with_capacity(visible_fields.len());
            for field in &visible_fields {
                let fkey = field_control_key(&fk_f, &field.name);
                let cur_val = base_values_for_fields.get(&field.name);
                let should_validate = submitted
                    || (validate_on_change && touched.contains(&field.name))
                    || field.external_error.is_some()
                    || field.external_warning.is_some();
                let (err_opt, warn_opt) = if should_validate {
                    validate_field(field, &base_values_for_fields, &loc_f, &ant_loc_f)
                } else {
                    (None, None)
                };
                let status_opt = if err_opt.is_some() {
                    Some(ValidateStatus::Error)
                } else if warn_opt.is_some() {
                    Some(ValidateStatus::Warning)
                } else {
                    None
                };

                let ctrl = build_field_control(
                    field,
                    &fkey,
                    cur_val,
                    status_opt,
                    variant,
                    disabled,
                    is_controlled,
                    binder_f.as_ref(),
                    &st_f,
                    &sc_f,
                    &loc_f,
                    &base_values_for_fields,
                    &ov_f,
                    form_cx,
                );

                let mut item = FormItem::new(format!("{fk_f}/item/{}", field.name), ctrl)
                    .name(field.name.clone())
                    .control_key(fkey)
                    .required(field.required)
                    .disabled(disabled || field.disabled);
                if let Some(lbl) = &field.label {
                    item = item.label(lbl.clone());
                }
                if let Some(tip) = &field.tooltip {
                    item = item.tooltip(tip.clone());
                }
                if let Some(hint) = &field.hint {
                    item = item.extra(hint.clone());
                }
                if let Some(err) = err_opt.as_deref() {
                    item = item.error(Some(err));
                } else if let Some(warn) = warn_opt.as_deref() {
                    item = item.warning(Some(warn));
                }

                let item_el = item.build(form_cx);
                if inline_single {
                    inline_items.push(item_el);
                } else {
                    cols.push(resolve_responsive_col(field, columns, item_el));
                }
            }
            if inline_single {
                row()
                    .key(format!("{fk_f}/grid"))
                    .w_full()
                    .min_w(0.0)
                    .flex_wrap()
                    .gaps(gy, gx)
                    .items_start()
                    .children(inline_items)
            } else {
                Row::new()
                    .key(format!("{fk_f}/grid"))
                    .gutter(gx, gy)
                    .cols(cols)
                    .build(form_cx)
            }
        });
    }

    if form.show_submit || form.show_reset || form.extra_actions.is_some() {
        let mut action_items: Vec<El> = Vec::new();
        if form.show_submit {
            let submit_label = form
                .submit_text
                .unwrap_or_else(|| loc.form.submit.clone());
            let mut btn = Button::new(submit_label)
                .key(format!("{form_key}/submit"))
                .primary()
                .loading(form.submitting)
                .disabled(disabled);
            if let Some(sz) = size_opt {
                btn = btn.size(sz);
            }
            let st_s = store.clone();
            let sc_s = scope.clone();
            let tb_s = text_bindings.clone();
            let fields_s = fields_for_submit;
            let eff_s = effective_values;
            let loc_s = loc.clone();
            let ant_s = ant_loc;
            let on_sub = form.on_submit;
            let on_fail = form.on_submit_failed;

            let has_binder_s = binder.is_some();

            let run_submit = move |s_opt: Option<&mut dyn Any>, tx: &mut Tx| {
                let base = if is_controlled {
                    eff_s.clone()
                } else {
                    st_s.get::<SchemaFormRtState>(&sc_s, RT_KEY)
                        .map_or_else(|| eff_s.clone(), |rt| rt.values)
                };
                let final_vals = merge_text_inputs(&base, &tb_s, has_binder_s, &st_s, &sc_s);
                st_s.update(&sc_s, RT_KEY, SchemaFormRtState::default, |rt| {
                    rt.submitted = true;
                    for f in &fields_s {
                        rt.touched.insert(f.name.clone());
                    }
                    if !is_controlled {
                        rt.values = final_vals.clone();
                    }
                });
                let mut errs = Vec::new();
                for f in &fields_s {
                    let (e, _) = validate_field(f, &final_vals, &loc_s, &ant_s);
                    if let Some(msg) = e {
                        errs.push(SchemaFieldError {
                            name: f.name.clone(),
                            message: msg,
                        });
                    }
                }
                if let Some(st_any) = s_opt {
                    if errs.is_empty() {
                        if let Some(cb) = &on_sub {
                            cb(st_any, final_vals, tx);
                        }
                    } else if let Some(cb) = &on_fail {
                        cb(st_any, errs, tx);
                    }
                }
            };

            btn = if let Some(b) = &binder {
                b.button_press(btn, Rc::new(move |s, tx| run_submit(Some(s), tx)))
            } else {
                btn.on_press_handler(TxHandler::from_erased(move |_, tx| run_submit(None, tx)))
            };
            action_items.push(btn.build(&scx));
        }

        if form.show_reset {
            let reset_label = form
                .reset_text
                .unwrap_or_else(|| loc.form.reset.clone());
            let mut btn = Button::new(reset_label)
                .key(format!("{form_key}/reset"))
                .disabled(disabled);
            if let Some(sz) = size_opt {
                btn = btn.size(sz);
            }
            let st_r = store;
            let sc_r = scope;
            let tb_r = text_bindings;
            let seed_r = seed_values;
            let on_rst = form.on_reset;
            let on_chg = on_values_change;

            let run_reset = move |s_opt: Option<&mut dyn Any>, tx: &mut Tx| {
                for tb in &tb_r {
                    write_uncontrolled_input(&st_r, &sc_r, &tb.key, &tb.initial_text);
                }
                st_r.set(
                    &sc_r,
                    RT_KEY,
                    SchemaFormRtState {
                        values: seed_r.clone(),
                        touched: BTreeSet::new(),
                        submitted: false,
                    },
                );
                if let Some(st_any) = s_opt {
                    if let Some(cb) = &on_rst {
                        cb(st_any, tx);
                    } else if is_controlled && let Some(cb) = &on_chg {
                        cb(st_any, seed_r.clone(), tx);
                    }
                }
            };

            btn = if let Some(b) = &binder {
                b.button_press(btn, Rc::new(move |s, tx| run_reset(Some(s), tx)))
            } else {
                btn.on_press_handler(TxHandler::from_erased(move |_, tx| run_reset(None, tx)))
            };
            action_items.push(btn.build(&scx));
        }

        if let Some(extra) = form.extra_actions {
            action_items.push(extra.render_el(&scx));
        }

        let actions_row = row()
            .key(format!("{form_key}/actions"))
            .w_full()
            .min_w(0.0)
            .flex_wrap()
            .gaps(8.0, 8.0)
            .pt(4.0)
            .center_y()
            .children(action_items);
        ant_form = ant_form.item(actions_row);
    }

    col()
        .key(format!("{}/root", form_key))
        .w_full()
        .min_w(0.0)
        .child(ant_form.build(&scx))
}
