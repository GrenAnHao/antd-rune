//! Declarative `FormValue`, `ValidateTrigger`, `FormRule`, and `ValidateMessages`
//! shared by [`super::form_validation::FormModel`] (`Data Entry`).

use std::rc::Rc;

use super::form_validation::FormModel;
use crate::locale::{AntLocale, is_zh_cn_tag};

/// When a `Form` or `FormItem` runs validation rules.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ValidateTrigger {
    #[default]
    OnChange,
    OnBlur,
    OnSubmit,
}

/// Typed field value stored in [`FormModel`].
#[derive(Clone, Debug, Default, PartialEq)]
pub enum FormValue {
    #[default]
    Empty,
    Text(String),
    Number(Option<f64>),
    Bool(bool),
    List(Vec<String>),
}

impl FormValue {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Text(s) => s.as_str(),
            _ => "",
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(n) => *n,
            Self::Text(s) => s.trim().parse::<f64>().ok(),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> bool {
        match self {
            Self::Bool(b) => *b,
            Self::Text(s) => !s.trim().is_empty(),
            Self::Number(n) => n.is_some(),
            Self::List(v) => !v.is_empty(),
            Self::Empty => false,
        }
    }

    pub fn as_list(&self) -> &[String] {
        match self {
            Self::List(v) => v.as_slice(),
            _ => &[],
        }
    }

    pub fn is_empty(&self) -> bool {
        match self {
            Self::Empty => true,
            Self::Text(s) => s.trim().is_empty(),
            Self::Number(n) => n.is_none(),
            Self::Bool(b) => !*b,
            Self::List(v) => v.is_empty(),
        }
    }

    pub fn display_json(&self) -> String {
        match self {
            Self::Empty => "null".into(),
            Self::Text(s) => format!("\"{}\"", s.replace('"', "\\\"")),
            Self::Number(Some(n)) => {
                if (n.fract()).abs() < 1e-9 {
                    format!("{}", *n as i64)
                } else {
                    format!("{n}")
                }
            }
            Self::Number(None) => "null".into(),
            Self::Bool(b) => b.to_string(),
            Self::List(v) => {
                let parts: Vec<String> = v
                    .iter()
                    .map(|s| format!("\"{}\"", s.replace('"', "\\\"")))
                    .collect();
                format!("[{}]", parts.join(", "))
            }
        }
    }
}

impl From<&str> for FormValue {
    fn from(s: &str) -> Self {
        Self::Text(s.to_owned())
    }
}
impl From<String> for FormValue {
    fn from(s: String) -> Self {
        Self::Text(s)
    }
}
impl From<f64> for FormValue {
    fn from(n: f64) -> Self {
        Self::Number(Some(n))
    }
}
impl From<Option<f64>> for FormValue {
    fn from(n: Option<f64>) -> Self {
        Self::Number(n)
    }
}
impl From<bool> for FormValue {
    fn from(b: bool) -> Self {
        Self::Bool(b)
    }
}
impl From<Vec<String>> for FormValue {
    fn from(v: Vec<String>) -> Self {
        Self::List(v)
    }
}

/// Built-in or custom pattern matcher for [`FormRule`].
#[derive(Clone)]
pub enum FormRulePattern {
    Email,
    Url,
    AlphaNumeric,
    Custom(Rc<dyn Fn(&str) -> bool>),
}

impl std::fmt::Debug for FormRulePattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Email => f.write_str("Email"),
            Self::Url => f.write_str("Url"),
            Self::AlphaNumeric => f.write_str("AlphaNumeric"),
            Self::Custom(_) => f.write_str("Custom(<fn>)"),
        }
    }
}

/// Declarative validation rule kind for [`FormRule`].
#[derive(Clone)]
pub enum FormRuleKind {
    Required,
    MinLen(usize),
    MaxLen(usize),
    MinNum(f64),
    MaxNum(f64),
    Pattern(FormRulePattern),
    Validator(Rc<dyn Fn(&FormModel, &FormValue) -> Result<(), String>>),
}

impl std::fmt::Debug for FormRuleKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Required => f.write_str("Required"),
            Self::MinLen(n) => f.debug_tuple("MinLen").field(n).finish(),
            Self::MaxLen(n) => f.debug_tuple("MaxLen").field(n).finish(),
            Self::MinNum(n) => f.debug_tuple("MinNum").field(n).finish(),
            Self::MaxNum(n) => f.debug_tuple("MaxNum").field(n).finish(),
            Self::Pattern(p) => f.debug_tuple("Pattern").field(p).finish(),
            Self::Validator(_) => f.write_str("Validator(<fn>)"),
        }
    }
}

/// Validation rule supporting custom `message` and non-blocking `warning_only` mode.
#[derive(Clone, Debug)]
pub struct FormRule {
    pub kind: FormRuleKind,
    pub message: Option<String>,
    pub warning_only: bool,
}

impl FormRule {
    pub fn required() -> Self {
        Self { kind: FormRuleKind::Required, message: None, warning_only: false }
    }
    pub fn min_len(min: usize) -> Self {
        Self { kind: FormRuleKind::MinLen(min), message: None, warning_only: false }
    }
    pub fn max_len(max: usize) -> Self {
        Self { kind: FormRuleKind::MaxLen(max), message: None, warning_only: false }
    }
    pub fn min(min: f64) -> Self {
        Self { kind: FormRuleKind::MinNum(min), message: None, warning_only: false }
    }
    pub fn max(max: f64) -> Self {
        Self { kind: FormRuleKind::MaxNum(max), message: None, warning_only: false }
    }
    pub fn email() -> Self {
        Self { kind: FormRuleKind::Pattern(FormRulePattern::Email), message: None, warning_only: false }
    }
    pub fn url() -> Self {
        Self { kind: FormRuleKind::Pattern(FormRulePattern::Url), message: None, warning_only: false }
    }
    pub fn alphanumeric() -> Self {
        Self {
            kind: FormRuleKind::Pattern(FormRulePattern::AlphaNumeric),
            message: None,
            warning_only: false,
        }
    }
    pub fn pattern(matcher: impl Fn(&str) -> bool + 'static) -> Self {
        Self {
            kind: FormRuleKind::Pattern(FormRulePattern::Custom(Rc::new(matcher))),
            message: None,
            warning_only: false,
        }
    }
    pub fn validator(f: impl Fn(&FormModel, &FormValue) -> Result<(), String> + 'static) -> Self {
        Self {
            kind: FormRuleKind::Validator(Rc::new(f)),
            message: None,
            warning_only: false,
        }
    }
    pub fn message(mut self, msg: impl Into<String>) -> Self {
        self.message = Some(msg.into());
        self
    }
    pub fn warning_only(mut self, warning_only: bool) -> Self {
        self.warning_only = warning_only;
        self
    }
}

/// Customizable validation template strings matching Ant Design `validateMessages`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ValidateMessages {
    pub required: Option<String>,
    pub email: Option<String>,
    pub url: Option<String>,
    pub min_len: Option<String>,
    pub max_len: Option<String>,
    pub number_min: Option<String>,
    pub number_max: Option<String>,
}

impl ValidateMessages {
    pub fn required(mut self, tpl: impl Into<String>) -> Self {
        self.required = Some(tpl.into());
        self
    }
    pub fn email(mut self, tpl: impl Into<String>) -> Self {
        self.email = Some(tpl.into());
        self
    }
    pub fn url(mut self, tpl: impl Into<String>) -> Self {
        self.url = Some(tpl.into());
        self
    }
    pub fn min_len(mut self, tpl: impl Into<String>) -> Self {
        self.min_len = Some(tpl.into());
        self
    }
    pub fn max_len(mut self, tpl: impl Into<String>) -> Self {
        self.max_len = Some(tpl.into());
        self
    }
    pub fn number_min(mut self, tpl: impl Into<String>) -> Self {
        self.number_min = Some(tpl.into());
        self
    }
    pub fn number_max(mut self, tpl: impl Into<String>) -> Self {
        self.number_max = Some(tpl.into());
        self
    }

    fn format_tpl(tpl: &str, label: &str, param: Option<&str>) -> String {
        let mut s = tpl.replace("${label}", label).replace("{label}", label);
        if let Some(p) = param {
            s = s
                .replace("${min}", p)
                .replace("${max}", p)
                .replace("${len}", p);
        }
        s.trim().to_owned()
    }

    pub fn resolve_required(&self, label: &str, locale: &AntLocale) -> String {
        match &self.required {
            Some(tpl) => Self::format_tpl(tpl, label, None),
            None => locale.form.format_required(label).trim().to_owned(),
        }
    }

    pub fn resolve_email(&self, label: &str, locale: &AntLocale) -> String {
        if let Some(tpl) = &self.email {
            return Self::format_tpl(tpl, label, None);
        }
        if is_zh_cn_tag(locale.lang_tag()) {
            format!("{label}不是有效的邮箱格式")
        } else {
            format!("{label} is not a valid email")
        }
    }

    pub fn resolve_url(&self, label: &str, locale: &AntLocale) -> String {
        if let Some(tpl) = &self.url {
            return Self::format_tpl(tpl, label, None);
        }
        if is_zh_cn_tag(locale.lang_tag()) {
            format!("{label}不是有效的 URL 地址")
        } else {
            format!("{label} is not a valid url")
        }
    }

    pub fn resolve_min_len(&self, label: &str, min: usize, locale: &AntLocale) -> String {
        if let Some(tpl) = &self.min_len {
            return Self::format_tpl(tpl, label, Some(&min.to_string()));
        }
        if is_zh_cn_tag(locale.lang_tag()) {
            format!("{label}至少需要 {min} 个字符")
        } else {
            format!("{label} must be at least {min} characters")
        }
    }

    pub fn resolve_max_len(&self, label: &str, max: usize, locale: &AntLocale) -> String {
        if let Some(tpl) = &self.max_len {
            return Self::format_tpl(tpl, label, Some(&max.to_string()));
        }
        if is_zh_cn_tag(locale.lang_tag()) {
            format!("{label}最多 {max} 个字符")
        } else {
            format!("{label} cannot be longer than {max} characters")
        }
    }

    pub fn resolve_num_min(&self, label: &str, min: f64, locale: &AntLocale) -> String {
        if let Some(tpl) = &self.number_min {
            return Self::format_tpl(tpl, label, Some(&format!("{min}")));
        }
        if is_zh_cn_tag(locale.lang_tag()) {
            format!("{label}不能小于 {min}")
        } else {
            format!("{label} must be at least {min}")
        }
    }

    pub fn resolve_num_max(&self, label: &str, max: f64, locale: &AntLocale) -> String {
        if let Some(tpl) = &self.number_max {
            return Self::format_tpl(tpl, label, Some(&format!("{max}")));
        }
        if is_zh_cn_tag(locale.lang_tag()) {
            format!("{label}不能大于 {max}")
        } else {
            format!("{label} cannot exceed {max}")
        }
    }
}
