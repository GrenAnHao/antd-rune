//! Declarative [`SchemaForm`] builder, typed field values ([`SchemaFormValues`], [`SchemaValue`]),
//! and field schema types ([`SchemaField`], [`SchemaFieldKind`]).

use std::any::{Any, TypeId};
use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;
use std::rc::Rc;

use antd_primitives::context::UiCtx;
use antd_primitives::primitives::{IconSource, Slot};
use antd_tokens::calendar::CalendarDate;
use antd_tokens::types::{ComponentSize, Variant};
use antd_widgets::data_entry::{
    Checkbox, CheckboxGroup, ChoiceOption, DatePicker, FormLabelAlign, FormLayout, FormRule,
    FormValue, Input, InputNumber, PasswordInput, PickerMode, RadioButtonStyle, RadioGroup,
    RadioOptionType, RequiredMark, Select, SelectOption, Switch, TextArea,
};
use antd_widgets::general::Button;
use rune::{El, Tx};

use crate::schema_form_render::render_schema_form;

/// Type-erased form value map callback (`(state_any, values, tx)`).
pub(crate) type SchemaValuesErasedFn = Rc<dyn Fn(&mut dyn Any, SchemaFormValues, &mut Tx)>;
/// Type-erased validation failure callback (`(state_any, errors, tx)`).
pub(crate) type SchemaSubmitFailedErasedFn =
    Rc<dyn Fn(&mut dyn Any, Vec<SchemaFieldError>, &mut Tx)>;
/// Type-erased reset callback (`(state_any, tx)`).
pub(crate) type SchemaResetErasedFn = Rc<dyn Fn(&mut dyn Any, &mut Tx)>;
/// Custom field validator receiving the full form values and the current field value.
pub type SchemaValidatorFn = Rc<dyn Fn(&SchemaFormValues, &SchemaValue) -> Result<(), String>>;

pub(crate) type AnyTxCb = Rc<dyn Fn(&mut dyn Any, &mut Tx)>;
pub(crate) type AnyStrTxCb = Rc<dyn Fn(&mut dyn Any, &str, &mut Tx)>;
pub(crate) type AnyVecTxCb = Rc<dyn Fn(&mut dyn Any, Vec<String>, &mut Tx)>;
pub(crate) type AnyOptNumTxCb = Rc<dyn Fn(&mut dyn Any, Option<f64>, &mut Tx)>;
pub(crate) type AnyOptDateTxCb = Rc<dyn Fn(&mut dyn Any, Option<CalendarDate>, &mut Tx)>;

pub(crate) trait SchemaWidgetBinder {
    fn state_type_id(&self) -> TypeId;
    fn input_change<'a>(&self, inp: Input<'a>, cb: AnyTxCb) -> Input<'a>;
    fn password_change<'a>(&self, inp: PasswordInput<'a>, cb: AnyTxCb) -> PasswordInput<'a>;
    fn textarea_change<'a>(&self, inp: TextArea<'a>, cb: AnyTxCb) -> TextArea<'a>;
    fn number_change(&self, num: InputNumber, cb: AnyOptNumTxCb) -> InputNumber;
    fn select_choose<'a>(&self, sel: Select<'a>, cb: AnyStrTxCb, clr: AnyTxCb) -> Select<'a>;
    fn select_values<'a>(&self, sel: Select<'a>, cb: AnyVecTxCb) -> Select<'a>;
    fn switch_change(&self, sw: Switch, cb: AnyTxCb) -> Switch;
    fn checkbox_change(&self, cb_el: Checkbox, cb: AnyTxCb) -> Checkbox;
    fn checkbox_group_toggle(&self, cg: CheckboxGroup, cb: AnyStrTxCb) -> CheckboxGroup;
    fn radio_change(&self, rg: RadioGroup, cb: AnyStrTxCb) -> RadioGroup;
    fn date_change(&self, dp: DatePicker, cb: AnyOptDateTxCb) -> DatePicker;
    fn button_press(&self, btn: Button, cb: AnyTxCb) -> Button;
}

struct TypedSchemaBinder<S: 'static>(PhantomData<fn(&mut S)>);

impl<S: 'static> SchemaWidgetBinder for TypedSchemaBinder<S> {
    fn state_type_id(&self) -> TypeId {
        TypeId::of::<S>()
    }

    fn input_change<'a>(&self, inp: Input<'a>, cb: AnyTxCb) -> Input<'a> {
        inp.on_change::<S>(move |s, tx| cb(s, tx))
    }

    fn password_change<'a>(&self, inp: PasswordInput<'a>, cb: AnyTxCb) -> PasswordInput<'a> {
        inp.on_change::<S>(move |s, tx| cb(s, tx))
    }

    fn textarea_change<'a>(&self, inp: TextArea<'a>, cb: AnyTxCb) -> TextArea<'a> {
        inp.on_change::<S>(move |s, tx| cb(s, tx))
    }

    fn number_change(&self, num: InputNumber, cb: AnyOptNumTxCb) -> InputNumber {
        num.on_change_opt::<S>(move |s, v, tx| cb(s, v, tx))
    }

    fn select_choose<'a>(&self, sel: Select<'a>, cb: AnyStrTxCb, clr: AnyTxCb) -> Select<'a> {
        sel.on_choose::<S>(move |s, v, tx| cb(s, v, tx))
            .on_clear::<S>(move |s, tx| clr(s, tx))
    }

    fn select_values<'a>(&self, sel: Select<'a>, cb: AnyVecTxCb) -> Select<'a> {
        sel.on_change_values::<S>(move |s, v, tx| cb(s, v, tx))
    }

    fn switch_change(&self, sw: Switch, cb: AnyTxCb) -> Switch {
        sw.on_change_tx::<S>(move |s, tx| cb(s, tx))
    }

    fn checkbox_change(&self, cb_el: Checkbox, cb: AnyTxCb) -> Checkbox {
        cb_el.on_change_tx::<S>(move |s, tx| cb(s, tx))
    }

    fn checkbox_group_toggle(&self, cg: CheckboxGroup, cb: AnyStrTxCb) -> CheckboxGroup {
        cg.on_toggle::<S>(move |s, v, tx| cb(s, v, tx))
    }

    fn radio_change(&self, rg: RadioGroup, cb: AnyStrTxCb) -> RadioGroup {
        rg.on_change::<S>(move |s, v, tx| cb(s, v, tx))
    }

    fn date_change(&self, dp: DatePicker, cb: AnyOptDateTxCb) -> DatePicker {
        dp.on_change::<S>(move |s, d, tx| cb(s, d, tx))
    }

    fn button_press(&self, btn: Button, cb: AnyTxCb) -> Button {
        btn.on_press_tx::<S>(move |s, tx| cb(s, tx))
    }
}

/// Typed field value stored in [`SchemaFormValues`].
#[derive(Clone, Debug, Default, PartialEq)]
pub enum SchemaValue {
    #[default]
    Empty,
    Text(String),
    Number(Option<f64>),
    Bool(bool),
    List(Vec<String>),
    Date(Option<CalendarDate>),
}

impl SchemaValue {
    /// Returns the underlying string slice if [`Self::Text`], or `""` otherwise.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Text(s) => s.as_str(),
            _ => "",
        }
    }

    /// Returns the numeric value if [`Self::Number`] or parseable [`Self::Text`].
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(n) => *n,
            Self::Text(s) => s.trim().parse::<f64>().ok(),
            _ => None,
        }
    }

    /// Returns the boolean truthiness of this value.
    pub fn as_bool(&self) -> bool {
        match self {
            Self::Bool(b) => *b,
            Self::Text(s) => !s.trim().is_empty(),
            Self::Number(n) => n.is_some(),
            Self::List(v) => !v.is_empty(),
            Self::Date(d) => d.is_some(),
            Self::Empty => false,
        }
    }

    /// Returns the selected key list if [`Self::List`], or `&[]` otherwise.
    pub fn as_list(&self) -> &[String] {
        match self {
            Self::List(v) => v.as_slice(),
            _ => &[],
        }
    }

    /// Returns the selected calendar date if [`Self::Date`].
    pub fn as_date(&self) -> Option<CalendarDate> {
        match self {
            Self::Date(d) => *d,
            _ => None,
        }
    }

    /// Returns `true` when this value satisfies "empty" for `required` checks.
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Empty => true,
            Self::Text(s) => s.trim().is_empty(),
            Self::Number(n) => n.is_none(),
            Self::Bool(b) => !*b,
            Self::List(v) => v.is_empty(),
            Self::Date(d) => d.is_none(),
        }
    }

    /// Converts to [`FormValue`] for interoperability with [`FormRule`](antd_widgets::data_entry::FormRule).
    pub fn to_form_value(&self) -> FormValue {
        match self {
            Self::Empty => FormValue::Empty,
            Self::Text(s) => FormValue::Text(s.clone()),
            Self::Number(n) => FormValue::Number(*n),
            Self::Bool(b) => FormValue::Bool(*b),
            Self::List(v) => FormValue::List(v.clone()),
            Self::Date(Some(d)) => FormValue::Text(d.format_iso()),
            Self::Date(None) => FormValue::Empty,
        }
    }
}

impl From<&str> for SchemaValue {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for SchemaValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<f64> for SchemaValue {
    fn from(value: f64) -> Self {
        Self::Number(Some(value))
    }
}

impl From<Option<f64>> for SchemaValue {
    fn from(value: Option<f64>) -> Self {
        Self::Number(value)
    }
}

impl From<bool> for SchemaValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<Vec<String>> for SchemaValue {
    fn from(value: Vec<String>) -> Self {
        Self::List(value)
    }
}

impl From<CalendarDate> for SchemaValue {
    fn from(value: CalendarDate) -> Self {
        Self::Date(Some(value))
    }
}

impl From<Option<CalendarDate>> for SchemaValue {
    fn from(value: Option<CalendarDate>) -> Self {
        Self::Date(value)
    }
}

/// Ordered dictionary of named [`SchemaValue`] entries backing [`SchemaForm`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SchemaFormValues {
    fields: BTreeMap<String, SchemaValue>,
}

impl SchemaFormValues {
    /// Creates an empty value map.
    pub fn new() -> Self {
        Self::default()
    }

    /// Builder-style insertion returning `Self`.
    pub fn with(mut self, name: impl Into<String>, value: impl Into<SchemaValue>) -> Self {
        self.fields.insert(name.into(), value.into());
        self
    }

    /// Inserts or replaces a named field value.
    pub fn set(&mut self, name: impl Into<String>, value: impl Into<SchemaValue>) {
        self.fields.insert(name.into(), value.into());
    }

    /// Reads a named value or returns `&SchemaValue::Empty`.
    pub fn get(&self, name: &str) -> &SchemaValue {
        self.fields.get(name).unwrap_or(&SchemaValue::Empty)
    }

    /// Convenience accessor returning `&str` (`""` if absent/non-text).
    pub fn text(&self, name: &str) -> &str {
        self.get(name).as_str()
    }

    /// Convenience accessor returning `Option<f64>`.
    pub fn number(&self, name: &str) -> Option<f64> {
        self.get(name).as_f64()
    }

    /// Convenience accessor returning `bool`.
    pub fn bool(&self, name: &str) -> bool {
        self.get(name).as_bool()
    }

    /// Convenience accessor returning `&[String]`.
    pub fn list(&self, name: &str) -> &[String] {
        self.get(name).as_list()
    }

    /// Convenience accessor returning `Option<CalendarDate>`.
    pub fn date(&self, name: &str) -> Option<CalendarDate> {
        self.get(name).as_date()
    }

    /// Iterates `(name, value)` pairs in sorted key order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &SchemaValue)> {
        self.fields.iter().map(|(k, v)| (k.as_str(), v))
    }

    /// Returns the number of populated entries.
    pub fn len(&self) -> usize {
        self.fields.len()
    }

    /// Returns `true` when no entries are stored.
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }
}

/// Validation failure entry emitted by [`SchemaForm::on_submit_failed`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaFieldError {
    pub name: String,
    pub message: String,
}

/// Control variant rendered by a [`SchemaField`].
#[derive(Clone)]
pub enum SchemaFieldKind {
    Text,
    Password,
    TextArea,
    Number,
    Select(Vec<SelectOption>),
    Switch,
    Checkbox,
    CheckboxGroup(Vec<ChoiceOption>),
    Radio(Vec<ChoiceOption>),
    Date,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SchemaFieldSpans {
    pub span: Option<u8>,
    pub xs: Option<u8>,
    pub sm: Option<u8>,
    pub md: Option<u8>,
    pub lg: Option<u8>,
    pub xl: Option<u8>,
    pub xxl: Option<u8>,
}

/// Declarative definition for a single field inside [`SchemaForm`].
#[derive(Clone)]
pub struct SchemaField {
    pub(crate) name: String,
    pub(crate) label: Option<String>,
    pub(crate) kind: SchemaFieldKind,
    pub(crate) placeholder: Option<String>,
    pub(crate) hint: Option<String>,
    pub(crate) tooltip: Option<String>,
    pub(crate) default_value: Option<SchemaValue>,
    pub(crate) required: bool,
    pub(crate) rules: Vec<FormRule>,
    pub(crate) validators: Vec<SchemaValidatorFn>,
    pub(crate) external_error: Option<String>,
    pub(crate) external_warning: Option<String>,
    pub(crate) disabled: bool,
    pub(crate) hidden: bool,
    pub(crate) allow_clear: bool,
    pub(crate) max_length: Option<usize>,
    pub(crate) show_count: bool,
    pub(crate) rows: Option<usize>,
    pub(crate) min: Option<f64>,
    pub(crate) max: Option<f64>,
    pub(crate) step: Option<f64>,
    pub(crate) precision: Option<usize>,
    pub(crate) prefix_icon: Option<IconSource>,
    pub(crate) searchable: bool,
    pub(crate) multiple: bool,
    pub(crate) checked_text: Option<String>,
    pub(crate) unchecked_text: Option<String>,
    pub(crate) checkbox_label: Option<String>,
    pub(crate) radio_option_type: RadioOptionType,
    pub(crate) radio_button_style: RadioButtonStyle,
    pub(crate) vertical: bool,
    pub(crate) picker_mode: PickerMode,
    pub(crate) show_today: bool,
    pub(crate) min_date: Option<CalendarDate>,
    pub(crate) max_date: Option<CalendarDate>,
    pub(crate) view_month: Option<CalendarDate>,
    pub(crate) spans: SchemaFieldSpans,
}

impl SchemaField {
    fn base(name: impl Into<String>, label: impl Into<String>, kind: SchemaFieldKind) -> Self {
        let lbl = label.into();
        Self {
            name: name.into(),
            label: (!lbl.is_empty()).then_some(lbl),
            kind,
            placeholder: None,
            hint: None,
            tooltip: None,
            default_value: None,
            required: false,
            rules: Vec::new(),
            validators: Vec::new(),
            external_error: None,
            external_warning: None,
            disabled: false,
            hidden: false,
            allow_clear: true,
            max_length: None,
            show_count: false,
            rows: None,
            min: None,
            max: None,
            step: None,
            precision: None,
            prefix_icon: None,
            searchable: false,
            multiple: false,
            checked_text: None,
            unchecked_text: None,
            checkbox_label: None,
            radio_option_type: RadioOptionType::Default,
            radio_button_style: RadioButtonStyle::Outline,
            vertical: false,
            picker_mode: PickerMode::Date,
            show_today: true,
            min_date: None,
            max_date: None,
            view_month: None,
            spans: SchemaFieldSpans::default(),
        }
    }

    pub fn text(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::base(name, label, SchemaFieldKind::Text)
    }
    pub fn password(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::base(name, label, SchemaFieldKind::Password)
    }
    pub fn textarea(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::base(name, label, SchemaFieldKind::TextArea)
    }
    pub fn number(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::base(name, label, SchemaFieldKind::Number)
    }
    pub fn select(name: impl Into<String>, label: impl Into<String>, options: Vec<SelectOption>) -> Self {
        Self::base(name, label, SchemaFieldKind::Select(options))
    }
    pub fn switch(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::base(name, label, SchemaFieldKind::Switch)
    }
    pub fn checkbox(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::base(name, label, SchemaFieldKind::Checkbox)
    }
    pub fn checkbox_group(
        name: impl Into<String>,
        label: impl Into<String>,
        options: Vec<ChoiceOption>,
    ) -> Self {
        Self::base(name, label, SchemaFieldKind::CheckboxGroup(options))
    }
    pub fn radio(name: impl Into<String>, label: impl Into<String>, options: Vec<ChoiceOption>) -> Self {
        Self::base(name, label, SchemaFieldKind::Radio(options))
    }
    pub fn date(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self::base(name, label, SchemaFieldKind::Date)
    }

    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = Some(ph.into()); self }
    pub fn hint(mut self, hint: impl Into<String>) -> Self { self.hint = Some(hint.into()); self }
    pub fn tooltip(mut self, tip: impl Into<String>) -> Self { self.tooltip = Some(tip.into()); self }
    pub fn default_value(mut self, val: impl Into<SchemaValue>) -> Self { self.default_value = Some(val.into()); self }
    pub fn required(mut self, required: bool) -> Self { self.required = required; self }
    pub fn rule(mut self, rule: FormRule) -> Self { self.rules.push(rule); self }
    pub fn rules(mut self, rules: Vec<FormRule>) -> Self { self.rules.extend(rules); self }
    pub fn validator(
        mut self,
        f: impl Fn(&SchemaFormValues, &SchemaValue) -> Result<(), String> + 'static,
    ) -> Self {
        self.validators.push(Rc::new(f));
        self
    }
    pub fn error(mut self, err: impl Into<String>) -> Self { self.external_error = Some(err.into()); self }
    pub fn warning(mut self, warn: impl Into<String>) -> Self { self.external_warning = Some(warn.into()); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn hidden(mut self, hidden: bool) -> Self { self.hidden = hidden; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn max_length(mut self, max: usize) -> Self { self.max_length = Some(max); self }
    pub fn show_count(mut self, show: bool) -> Self { self.show_count = show; self }
    pub fn rows(mut self, rows: usize) -> Self { self.rows = Some(rows.max(1)); self }
    pub fn min(mut self, min: f64) -> Self { self.min = Some(min); self }
    pub fn max(mut self, max: f64) -> Self { self.max = Some(max); self }
    pub fn step(mut self, step: f64) -> Self { self.step = Some(step); self }
    pub fn precision(mut self, precision: usize) -> Self { self.precision = Some(precision); self }
    pub fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.prefix_icon = Some(icon.into()); self }
    pub fn searchable(mut self, searchable: bool) -> Self { self.searchable = searchable; self }
    pub fn multiple(mut self, multiple: bool) -> Self { self.multiple = multiple; self }
    pub fn checked_text(mut self, txt: impl Into<String>) -> Self { self.checked_text = Some(txt.into()); self }
    pub fn unchecked_text(mut self, txt: impl Into<String>) -> Self { self.unchecked_text = Some(txt.into()); self }
    pub fn checkbox_label(mut self, txt: impl Into<String>) -> Self { self.checkbox_label = Some(txt.into()); self }
    pub fn radio_button(mut self, style: RadioButtonStyle) -> Self {
        self.radio_option_type = RadioOptionType::Button;
        self.radio_button_style = style;
        self
    }
    pub fn vertical(mut self, vertical: bool) -> Self { self.vertical = vertical; self }
    pub fn picker_mode(mut self, mode: PickerMode) -> Self { self.picker_mode = mode; self }
    pub fn show_today(mut self, show: bool) -> Self { self.show_today = show; self }
    pub fn min_date(mut self, min: CalendarDate) -> Self { self.min_date = Some(min); self }
    pub fn max_date(mut self, max: CalendarDate) -> Self { self.max_date = Some(max); self }
    pub fn view_month(mut self, month: CalendarDate) -> Self { self.view_month = Some(month); self }
    pub fn span(mut self, span: u8) -> Self { self.spans.span = Some(span.min(24)); self }
    pub fn xs(mut self, span: u8) -> Self { self.spans.xs = Some(span.min(24)); self }
    pub fn sm(mut self, span: u8) -> Self { self.spans.sm = Some(span.min(24)); self }
    pub fn md(mut self, span: u8) -> Self { self.spans.md = Some(span.min(24)); self }
    pub fn lg(mut self, span: u8) -> Self { self.spans.lg = Some(span.min(24)); self }
    pub fn xl(mut self, span: u8) -> Self { self.spans.xl = Some(span.min(24)); self }
    pub fn xxl(mut self, span: u8) -> Self { self.spans.xxl = Some(span.min(24)); self }

    pub(crate) fn display_label(&self) -> &str {
        self.label.as_deref().unwrap_or(&self.name)
    }

    pub(crate) fn is_selection_kind(&self) -> bool {
        matches!(
            self.kind,
            SchemaFieldKind::Select(_)
                | SchemaFieldKind::Radio(_)
                | SchemaFieldKind::Date
                | SchemaFieldKind::CheckboxGroup(_)
        )
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct SchemaFormRtState {
    pub(crate) values: SchemaFormValues,
    pub(crate) touched: BTreeSet<String>,
    pub(crate) submitted: bool,
}

/// Declarative enterprise form built over `antd-widgets` `Form`, `FormItem`, responsive
/// `Row`/`Col`, 4-variant input controls, `WidgetStore` state, and lazy [`ProLocale`](crate::ProLocale).
pub struct SchemaForm {
    pub(crate) key: String,
    pub(crate) fields: Vec<SchemaField>,
    pub(crate) controlled_values: Option<SchemaFormValues>,
    pub(crate) initial_values: SchemaFormValues,
    pub(crate) layout: FormLayout,
    pub(crate) variant: Variant,
    pub(crate) size: Option<ComponentSize>,
    pub(crate) required_mark: RequiredMark,
    pub(crate) colon: bool,
    pub(crate) label_align: FormLabelAlign,
    pub(crate) label_wrap: bool,
    pub(crate) label_width: f32,
    pub(crate) disabled: bool,
    pub(crate) columns: u8,
    pub(crate) gutter_x: f32,
    pub(crate) gutter_y: f32,
    pub(crate) viewport_width_override: Option<f32>,
    pub(crate) submit_text: Option<String>,
    pub(crate) reset_text: Option<String>,
    pub(crate) show_submit: bool,
    pub(crate) show_reset: bool,
    pub(crate) submitting: bool,
    pub(crate) validate_on_change: bool,
    pub(crate) extra_actions: Option<Slot>,
    pub(crate) binder: Option<Rc<dyn SchemaWidgetBinder>>,
    pub(crate) on_values_change: Option<SchemaValuesErasedFn>,
    pub(crate) on_submit: Option<SchemaValuesErasedFn>,
    pub(crate) on_submit_failed: Option<SchemaSubmitFailedErasedFn>,
    pub(crate) on_reset: Option<SchemaResetErasedFn>,
}

impl SchemaForm {
    /// Creates a [`SchemaForm`] with an explicit stable key and declarative field schemas.
    pub fn new(key: impl Into<String>, fields: Vec<SchemaField>) -> Self {
        Self {
            key: key.into(),
            fields,
            controlled_values: None,
            initial_values: SchemaFormValues::new(),
            layout: FormLayout::Vertical,
            variant: Variant::Outlined,
            size: None,
            required_mark: RequiredMark::Default,
            colon: true,
            label_align: FormLabelAlign::End,
            label_wrap: false,
            label_width: 120.0,
            disabled: false,
            columns: 1,
            gutter_x: 16.0,
            gutter_y: 0.0,
            viewport_width_override: None,
            submit_text: None,
            reset_text: None,
            show_submit: true,
            show_reset: true,
            submitting: false,
            validate_on_change: true,
            extra_actions: None,
            binder: None,
            on_values_change: None,
            on_submit: None,
            on_submit_failed: None,
            on_reset: None,
        }
    }

    fn ensure_binder<S: 'static>(&mut self) {
        if let Some(existing) = &self.binder {
            assert_eq!(
                existing.state_type_id(),
                TypeId::of::<S>(),
                "SchemaForm callbacks must use a consistent application state type S"
            );
        } else {
            self.binder = Some(Rc::new(TypedSchemaBinder::<S>(PhantomData)));
        }
    }

    /// Binds this form's uncontrolled field sync and actions to application state `S`
    /// even when no explicit callbacks (`on_submit`, `on_values_change`, `on_reset`) are registered.
    pub fn bind_state<S: 'static>(mut self) -> Self {
        self.ensure_binder::<S>();
        self
    }

    /// Sets controlled form values (caller truth overrides uncontrolled `WidgetStore` state).
    pub fn values(mut self, values: &SchemaFormValues) -> Self {
        self.controlled_values = Some(values.clone());
        self
    }

    /// Sets initial values used for uncontrolled initialization and `Reset`.
    pub fn initial_values(mut self, values: SchemaFormValues) -> Self {
        self.initial_values = values;
        self
    }

    pub fn layout(mut self, layout: FormLayout) -> Self { self.layout = layout; self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn required_mark(mut self, mark: RequiredMark) -> Self { self.required_mark = mark; self }
    pub fn colon(mut self, colon: bool) -> Self { self.colon = colon; self }
    pub fn label_align(mut self, align: FormLabelAlign) -> Self { self.label_align = align; self }
    pub fn label_wrap(mut self, wrap: bool) -> Self { self.label_wrap = wrap; self }
    pub fn label_width(mut self, width: f32) -> Self { self.label_width = width; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }

    /// Sets the target column count on desktop viewports (`1..=6`); collapses gracefully on narrow widths.
    pub fn columns(mut self, columns: u8) -> Self {
        self.columns = columns.clamp(1, 6);
        self
    }

    /// Sets horizontal and vertical grid spacing between schema fields.
    pub fn gutter(mut self, x: f32, y: f32) -> Self {
        self.gutter_x = x.max(0.0);
        self.gutter_y = y.max(0.0);
        self
    }

    /// Overrides the viewport width read from `cx.theme().screens().width` (from `cx.window_size().0`).
    pub fn viewport_width(mut self, width: f32) -> Self {
        self.viewport_width_override = Some(width);
        self
    }

    pub fn submit_text(mut self, label: impl Into<String>) -> Self { self.submit_text = Some(label.into()); self }
    pub fn reset_text(mut self, label: impl Into<String>) -> Self { self.reset_text = Some(label.into()); self }
    pub fn show_submit(mut self, show: bool) -> Self { self.show_submit = show; self }
    pub fn show_reset(mut self, show: bool) -> Self { self.show_reset = show; self }
    pub fn submitting(mut self, submitting: bool) -> Self { self.submitting = submitting; self }
    pub fn validate_on_change(mut self, enabled: bool) -> Self { self.validate_on_change = enabled; self }
    pub fn extra_actions(mut self, slot: impl Into<Slot>) -> Self { self.extra_actions = Some(slot.into()); self }

    pub fn on_values_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, SchemaFormValues, &mut Tx) + 'static,
    ) -> Self {
        self.ensure_binder::<S>();
        self.on_values_change = Some(Rc::new(move |any, vals, tx| {
            let st = any.downcast_mut::<S>().expect("SchemaForm state type mismatch");
            f(st, vals, tx);
        }));
        self
    }

    pub fn on_submit<S: 'static>(
        mut self,
        f: impl Fn(&mut S, SchemaFormValues, &mut Tx) + 'static,
    ) -> Self {
        self.ensure_binder::<S>();
        self.on_submit = Some(Rc::new(move |any, vals, tx| {
            let st = any.downcast_mut::<S>().expect("SchemaForm state type mismatch");
            f(st, vals, tx);
        }));
        self
    }

    pub fn on_submit_failed<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<SchemaFieldError>, &mut Tx) + 'static,
    ) -> Self {
        self.ensure_binder::<S>();
        self.on_submit_failed = Some(Rc::new(move |any, errs, tx| {
            let st = any.downcast_mut::<S>().expect("SchemaForm state type mismatch");
            f(st, errs, tx);
        }));
        self
    }

    pub fn on_reset<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.ensure_binder::<S>();
        self.on_reset = Some(Rc::new(move |any, tx| {
            let st = any.downcast_mut::<S>().expect("SchemaForm state type mismatch");
            f(st, tx);
        }));
        self
    }

    /// Computes how many columns `columns` resolves to for a given viewport width (`cx.window_size().0`).
    pub fn effective_columns_for_width(columns: u8, viewport_width: f32) -> u8 {
        let cols = columns.clamp(1, 6);
        let w = if viewport_width <= 0.0 { 1280.0 } else { viewport_width };
        if w < 576.0 {
            1
        } else if w < 768.0 {
            cols.min(2)
        } else if w < 992.0 {
            cols.min(3)
        } else {
            cols
        }
    }

    /// Reads the current uncontrolled [`SchemaFormValues`] stored in `store` for `scope` and `form_key`.
    pub fn read_values(
        store: &antd_primitives::store::WidgetStore,
        scope: &str,
        form_key: &str,
    ) -> Option<SchemaFormValues> {
        let nested = if scope.is_empty() {
            form_key.to_owned()
        } else {
            format!("{}/{form_key}", scope.trim_matches('/'))
        };
        store
            .get::<SchemaFormRtState>(&nested, "__schema_form_rt")
            .map(|rt| rt.values)
    }

    /// Builds the declarative form UI against the unified [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        render_schema_form(self, cx)
    }
}
