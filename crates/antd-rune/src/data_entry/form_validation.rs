//! Ant Design `Form` validation engine: `FormFieldSpec`, `FormModel`, reactive
//! field `dependencies`, `warningOnly`, `validateTrigger`, and `useWatch` (`Data Entry`).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use rune::TextEdit;

pub use super::form_rules::{
    FormRule, FormRuleKind, FormRulePattern, FormValue, ValidateMessages, ValidateTrigger,
};
pub(crate) use super::form_scroll::{bind_form_viewport, register_form_item_target};
pub use super::form_scroll::{FormScrollOptions, scroll_form_to_field, submit_form_and_scroll};
use crate::locale::AntLocale;
use crate::types::ValidateStatus;

/// Per-field schema attached to [`FormModel`] or [`crate::FormItem`].
#[derive(Clone, Default)]
pub struct FormFieldSpec {
    pub label: Option<String>,
    pub rules: Vec<FormRule>,
    pub dependencies: Vec<String>,
    pub validate_trigger: Option<Vec<ValidateTrigger>>,
    pub validate_first: bool,
    pub normalize: Option<Rc<dyn Fn(FormValue) -> FormValue>>,
}

impl FormFieldSpec {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn rules(mut self, rules: Vec<FormRule>) -> Self {
        self.rules = rules;
        self
    }
    pub fn rule(mut self, rule: FormRule) -> Self {
        self.rules.push(rule);
        self
    }
    pub fn dependencies(mut self, deps: Vec<String>) -> Self {
        self.dependencies = deps;
        self
    }
    pub fn validate_trigger(mut self, triggers: Vec<ValidateTrigger>) -> Self {
        self.validate_trigger = Some(triggers);
        self
    }
    pub fn validate_first(mut self, first: bool) -> Self {
        self.validate_first = first;
        self
    }
    pub fn normalize(mut self, f: impl Fn(FormValue) -> FormValue + 'static) -> Self {
        self.normalize = Some(Rc::new(f));
        self
    }
}

/// Reactive form state store managing field values, `TextEdit` buffers, validation rules,
/// `dependencies` cascades, `warningOnly` diagnostics, and `useWatch`-style reads.
#[derive(Clone, Default)]
pub struct FormModel {
    values: BTreeMap<String, FormValue>,
    initial_values: BTreeMap<String, FormValue>,
    text_edits: BTreeMap<String, TextEdit>,
    errors: BTreeMap<String, Vec<String>>,
    warnings: BTreeMap<String, Vec<String>>,
    validating: BTreeSet<String>,
    touched: BTreeSet<String>,
    field_order: Vec<String>,
    fields: BTreeMap<String, FormFieldSpec>,
    form_triggers: Vec<ValidateTrigger>,
    messages: ValidateMessages,
    empty_edit: TextEdit,
}

impl FormModel {
    pub fn new() -> Self {
        Self {
            form_triggers: vec![ValidateTrigger::OnChange, ValidateTrigger::OnSubmit],
            ..Self::default()
        }
    }

    pub fn with_triggers(mut self, triggers: Vec<ValidateTrigger>) -> Self {
        self.form_triggers = triggers;
        self
    }

    pub fn with_messages(mut self, messages: ValidateMessages) -> Self {
        self.messages = messages;
        self
    }

    pub fn with_initial_text(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        let k = name.into();
        let txt = value.into();
        let fv = FormValue::Text(txt.clone());
        self.initial_values.insert(k.clone(), fv.clone());
        self.values.insert(k.clone(), fv);
        self.text_edits.insert(k, TextEdit::new(txt));
        self
    }

    pub fn with_initial_value(mut self, name: impl Into<String>, value: impl Into<FormValue>) -> Self {
        let k = name.into();
        let fv = value.into();
        self.initial_values.insert(k.clone(), fv.clone());
        if let FormValue::Text(ref s) = fv {
            self.text_edits.insert(k.clone(), TextEdit::new(s.clone()));
        }
        self.values.insert(k, fv);
        self
    }

    pub fn with_field(mut self, name: impl Into<String>, spec: FormFieldSpec) -> Self {
        self.register_field(name, spec);
        self
    }

    pub fn register_field(&mut self, name: impl Into<String>, spec: FormFieldSpec) {
        let k = name.into();
        if !self.field_order.contains(&k) {
            self.field_order.push(k.clone());
        }
        self.fields.insert(k, spec);
    }

    pub fn get_value(&self, name: &str) -> &FormValue {
        self.values.get(name).unwrap_or(&FormValue::Empty)
    }

    pub fn get_text(&self, name: &str) -> &str {
        if let Some(ed) = self.text_edits.get(name) {
            return &ed.text;
        }
        self.values.get(name).map_or("", FormValue::as_str)
    }

    /// Returns a `&TextEdit` bound to `name` (`Input::new(..., model.text_edit(name))`).
    pub fn text_edit(&self, name: &str) -> &TextEdit {
        self.text_edits.get(name).unwrap_or(&self.empty_edit)
    }

    /// Returns a mutable `&mut TextEdit` for `Input::on_edit(|s| s.form.text_edit_mut("name"))`.
    pub fn text_edit_mut(&mut self, name: &str) -> &mut TextEdit {
        let seed = self
            .values
            .get(name)
            .map_or_else(String::new, |v| v.as_str().to_owned());
        self.text_edits
            .entry(name.to_owned())
            .or_insert_with(|| TextEdit::new(seed))
    }

    pub fn set_value(&mut self, name: &str, value: impl Into<FormValue>) {
        let mut fv = value.into();
        if let Some(norm) = self.fields.get(name).and_then(|s| s.normalize.as_ref()) {
            fv = norm(fv);
        }
        if let FormValue::Text(ref s) = fv {
            self.text_edits.insert(name.to_owned(), TextEdit::new(s.clone()));
        }
        self.values.insert(name.to_owned(), fv);
    }

    pub fn set_text(&mut self, name: &str, text: impl Into<String>) {
        self.set_value(name, FormValue::Text(text.into()));
    }

    /// Syncs `text_edits[name]` into `values[name]` (applying `normalize` if configured), marks touched,
    /// validates `name` when `OnChange` trigger is active, and re-validates dependent fields.
    pub fn on_text_edit_change(&mut self, name: &str, locale: &AntLocale) {
        let txt = self
            .text_edits
            .get(name)
            .map_or_else(String::new, |e| e.text.clone());
        self.on_value_change(name, FormValue::Text(txt), locale);
    }

    /// Updates `values[name]` (applying `normalize`), validates if `OnChange` is active, and
    /// reactively re-validates all fields declaring `name` in `dependencies`.
    pub fn on_value_change(&mut self, name: &str, val: impl Into<FormValue>, locale: &AntLocale) {
        self.set_value(name, val);
        self.touched.insert(name.to_owned());
        if self.triggers_for(name).contains(&ValidateTrigger::OnChange) {
            let _ = self.validate_field(name, locale);
        }
        self.revalidate_dependents(name, locale);
    }

    /// Marks `name` touched and validates it if `ValidateTrigger::OnBlur` is configured.
    pub fn on_field_blur(&mut self, name: &str, locale: &AntLocale) {
        self.touched.insert(name.to_owned());
        if self.triggers_for(name).contains(&ValidateTrigger::OnBlur) {
            let _ = self.validate_field(name, locale);
        }
    }

    pub fn set_validating(&mut self, name: &str, active: bool) {
        if active {
            self.validating.insert(name.to_owned());
        } else {
            self.validating.remove(name);
        }
    }

    pub fn reset_fields(&mut self) {
        self.errors.clear();
        self.warnings.clear();
        self.validating.clear();
        self.touched.clear();
        self.values = self.initial_values.clone();
        self.text_edits.clear();
        for (k, v) in &self.values {
            if let FormValue::Text(s) = v {
                self.text_edits.insert(k.clone(), TextEdit::new(s.clone()));
            }
        }
    }

    fn triggers_for(&self, name: &str) -> &[ValidateTrigger] {
        self.fields
            .get(name)
            .and_then(|s| s.validate_trigger.as_deref())
            .unwrap_or(&self.form_triggers)
    }

    fn revalidate_dependents(&mut self, changed_name: &str, locale: &AntLocale) {
        let deps: Vec<String> = self
            .field_order
            .iter()
            .filter(|f| {
                self.fields
                    .get(*f)
                    .is_some_and(|spec| spec.dependencies.iter().any(|d| d == changed_name))
            })
            .cloned()
            .collect();
        for dep in deps {
            let should_validate = self.touched.contains(&dep)
                || !self.get_value(&dep).is_empty()
                || self.errors.contains_key(&dep)
                || self.warnings.contains_key(&dep);
            if should_validate {
                let _ = self.validate_field(&dep, locale);
            }
        }
    }

    /// Evaluates rules for `name`. Returns `true` if there are zero blocking errors.
    /// Rules marked `warning_only` record into `warnings` without failing validation.
    pub fn validate_field(&mut self, name: &str, locale: &AntLocale) -> bool {
        let Some(spec) = self.fields.get(name).cloned() else {
            self.errors.remove(name);
            self.warnings.remove(name);
            return true;
        };
        let label = spec.label.as_deref().unwrap_or(name);
        let val = self.get_value(name).clone();
        let mut errs = Vec::new();
        let mut warns = Vec::new();

        for rule in &spec.rules {
            let failure = self.eval_rule(rule, label, &val, locale);
            if let Some(msg) = failure {
                if rule.warning_only {
                    warns.push(msg);
                } else {
                    errs.push(msg);
                    if spec.validate_first {
                        break;
                    }
                }
            }
        }

        if errs.is_empty() {
            self.errors.remove(name);
        } else {
            self.errors.insert(name.to_owned(), errs);
        }
        if warns.is_empty() {
            self.warnings.remove(name);
        } else {
            self.warnings.insert(name.to_owned(), warns);
        }
        !self.errors.contains_key(name)
    }

    fn eval_rule(
        &self,
        rule: &FormRule,
        label: &str,
        val: &FormValue,
        locale: &AntLocale,
    ) -> Option<String> {
        let pick_msg = |fallback: String| rule.message.clone().unwrap_or(fallback);
        match &rule.kind {
            FormRuleKind::Required => val
                .is_empty()
                .then(|| pick_msg(self.messages.resolve_required(label, locale))),
            FormRuleKind::MinLen(min) => {
                let txt = val.as_str().trim();
                (!txt.is_empty() && txt.chars().count() < *min)
                    .then(|| pick_msg(self.messages.resolve_min_len(label, *min, locale)))
            }
            FormRuleKind::MaxLen(max) => {
                let txt = val.as_str();
                (txt.chars().count() > *max)
                    .then(|| pick_msg(self.messages.resolve_max_len(label, *max, locale)))
            }
            FormRuleKind::MinNum(min) => val
                .as_f64()
                .is_some_and(|n| n < *min)
                .then(|| pick_msg(self.messages.resolve_num_min(label, *min, locale))),
            FormRuleKind::MaxNum(max) => val
                .as_f64()
                .is_some_and(|n| n > *max)
                .then(|| pick_msg(self.messages.resolve_num_max(label, *max, locale))),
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
                    let fb = match pat {
                        FormRulePattern::Email => self.messages.resolve_email(label, locale),
                        FormRulePattern::Url => self.messages.resolve_url(label, locale),
                        _ => format!("{label} format is invalid"),
                    };
                    Some(pick_msg(fb))
                }
            }
            FormRuleKind::Validator(f) => match f(self, val) {
                Ok(()) => None,
                Err(msg) => Some(rule.message.clone().unwrap_or(msg)),
            },
        }
    }

    /// Validates all registered fields in registration order.
    pub fn validate_all(&mut self, locale: &AntLocale) -> Result<(), Vec<(String, String)>> {
        let names = self.field_order.clone();
        let mut first_errs = Vec::new();
        for name in names {
            self.touched.insert(name.clone());
            if !self.validate_field(&name, locale)
                && let Some(msg) = self.errors.get(&name).and_then(|v| v.first())
            {
                first_errs.push((name, msg.clone()));
            }
        }
        if first_errs.is_empty() {
            Ok(())
        } else {
            Err(first_errs)
        }
    }

    /// Pure check (without mutating visible error state) for `validate-only` Submit button enabling.
    pub fn is_submittable(&self, locale: &AntLocale) -> bool {
        self.field_order.iter().all(|name| {
            let Some(spec) = self.fields.get(name) else {
                return true;
            };
            let label = spec.label.as_deref().unwrap_or(name);
            let val = self.get_value(name);
            spec.rules.iter().all(|rule| {
                rule.warning_only || self.eval_rule(rule, label, val, locale).is_none()
            })
        })
    }

    pub fn errors_for(&self, name: &str) -> &[String] {
        self.errors.get(name).map_or(&[], Vec::as_slice)
    }

    pub fn warnings_for(&self, name: &str) -> &[String] {
        self.warnings.get(name).map_or(&[], Vec::as_slice)
    }

    pub fn first_error_field(&self) -> Option<String> {
        self.field_order
            .iter()
            .find(|name| self.errors.get(*name).is_some_and(|e| !e.is_empty()))
            .cloned()
    }

    pub fn status_for(&self, name: &str) -> Option<ValidateStatus> {
        if self.validating.contains(name) {
            return Some(ValidateStatus::Validating);
        }
        if self.errors.get(name).is_some_and(|e| !e.is_empty()) {
            return Some(ValidateStatus::Error);
        }
        if self.warnings.get(name).is_some_and(|w| !w.is_empty()) {
            return Some(ValidateStatus::Warning);
        }
        if self.touched.contains(name)
            && self.fields.get(name).is_some_and(|s| !s.rules.is_empty())
        {
            return Some(ValidateStatus::Success);
        }
        None
    }

    pub fn help_for(&self, name: &str) -> Option<(ValidateStatus, String)> {
        if let Some(msg) = self.errors.get(name).and_then(|v| v.first()) {
            return Some((ValidateStatus::Error, msg.clone()));
        }
        if let Some(msg) = self.warnings.get(name).and_then(|v| v.first()) {
            return Some((ValidateStatus::Warning, msg.clone()));
        }
        None
    }

    pub fn snapshot_json_pretty(&self) -> String {
        let mut lines = Vec::with_capacity(self.values.len() + 2);
        lines.push("{".to_owned());
        let len = self.values.len();
        for (i, (k, v)) in self.values.iter().enumerate() {
            let comma = if i + 1 < len { "," } else { "" };
            lines.push(format!("  \"{k}\": {}{comma}", v.display_json()));
        }
        lines.push("}".to_owned());
        lines.join("\n")
    }
}
