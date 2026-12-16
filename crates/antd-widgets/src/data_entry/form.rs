//! Ant Design `Form` and `FormItem` layout, `FieldScope` status/disabled/size cascade,
//! animated alert disclosure (`animated_disclosure_box`), `RequiredMark`, `hasFeedback`,
//! `tooltip`, `scrollToFirstError` viewport tracking, and `PartModifiers` (`Data Entry`).

use rune::{Anim, Curve, El, LiveRegion, col, el, row, text};

use crate::context::{FieldScope, UiCtx};
use crate::data_entry::form_validation::{FormModel, register_form_item_target};
use crate::icons::AntIcon;
use crate::locale::is_zh_cn_tag;
use crate::primitives::motion::{DISCLOSURE_DURATION, SLIDE_EASING};
use crate::primitives::{MotionPrimitives, PartModifiers, Slot};
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus};

pub use super::form_container::{Form, FormPart};

pub(crate) const FORM_INHERITED_CTX_KEY: &str = "__antd_active_form_cfg";

/// Semantic sub-parts of [`FormItem`] customizable via [`PartModifiers<FormItemPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FormItemPart {
    Root,
    Label,
    Control,
    Feedback,
    Help,
    Extra,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FormLayout {
    #[default]
    Horizontal,
    Vertical,
    Inline,
}

/// Official Ant Design `Form.requiredMark` presentation modes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RequiredMark {
    /// Classic red `*` prefix before required labels.
    #[default]
    Default,
    /// Displays muted `(optional)` suffix on non-required fields instead of red `*`.
    Optional,
    /// Hides all required and optional indicators.
    Hidden,
    /// Displays Ant Design `Required` / `optional` semantic badge tags before labels.
    Customize,
}

/// Official Ant Design 6.7.0 `labelAlign` (`start` | `end`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FormLabelAlign {
    Start,
    #[default]
    End,
}

#[derive(Clone, Debug)]
pub(crate) struct FormInheritedCfg {
    pub(crate) form_key: Option<String>,
    pub(crate) layout: FormLayout,
    pub(crate) required_mark: RequiredMark,
    pub(crate) colon: bool,
    pub(crate) label_align: FormLabelAlign,
    pub(crate) label_wrap: bool,
    pub(crate) label_width: f32,
    pub(crate) disabled: bool,
    pub(crate) size: Option<ComponentSize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FormHelpCache {
    text: String,
    status: Option<ValidateStatus>,
}

enum FormItemControl {
    Static(El),
    Render(Box<dyn FnOnce(&UiCtx) -> El>),
    Slot(Slot),
}

/// One labeled field row (`Form.Item`) with `FieldScope` cascade (`status`, `disabled`, `size`),
/// animated alert disclosure, `RequiredMark`, `tooltip`, `hasFeedback`, `FormModel` binding,
/// scroll-to-field registration, and [`PartModifiers<FormItemPart>`].
pub struct FormItem {
    key: String,
    name: Option<String>,
    control_key: Option<String>,
    form_key: Option<String>,
    label: Option<String>,
    required: Option<bool>,
    required_mark: Option<RequiredMark>,
    optional_text: Option<String>,
    colon: Option<bool>,
    layout: Option<FormLayout>,
    label_align: Option<FormLabelAlign>,
    label_wrap: Option<bool>,
    size: Option<ComponentSize>,
    label_width: Option<f32>,
    tooltip: Option<String>,
    has_feedback: bool,
    disabled: bool,
    no_style: bool,
    margin_bottom: Option<f32>,
    status: Option<ValidateStatus>,
    help: Option<String>,
    extra: Option<String>,
    control: FormItemControl,
    parts: PartModifiers<FormItemPart>,
}

impl FormItem {
    /// Creates a `FormItem` wrapping a pre-built control `El`.
    pub fn new(key: impl Into<String>, control: El) -> Self {
        Self::with_control(key, FormItemControl::Static(control))
    }

    /// Creates a `FormItem` whose control is built lazily with the derived child `&UiCtx`
    /// (receiving cascaded `FieldScope` `status`, `disabled`, and `size` automatically).
    pub fn render(
        key: impl Into<String>,
        render_control: impl FnOnce(&UiCtx) -> El + 'static,
    ) -> Self {
        Self::with_control(key, FormItemControl::Render(Box::new(render_control)))
    }

    /// Creates a `FormItem` whose control is rendered from a [`Slot`] under the derived child `&UiCtx`.
    pub fn slot(key: impl Into<String>, slot: impl Into<Slot>) -> Self {
        Self::with_control(key, FormItemControl::Slot(slot.into()))
    }

    fn with_control(key: impl Into<String>, control: FormItemControl) -> Self {
        Self {
            key: key.into(),
            name: None,
            control_key: None,
            form_key: None,
            label: None,
            required: None,
            required_mark: None,
            optional_text: None,
            colon: None,
            layout: None,
            label_align: None,
            label_wrap: None,
            size: None,
            label_width: None,
            tooltip: None,
            has_feedback: false,
            disabled: false,
            no_style: false,
            margin_bottom: None,
            status: None,
            help: None,
            extra: None,
            control,
            parts: PartModifiers::new(),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self { self.name = Some(name.into()); self }
    pub fn control_key(mut self, key: impl Into<String>) -> Self { self.control_key = Some(key.into()); self }
    pub fn form_key(mut self, key: impl Into<String>) -> Self { self.form_key = Some(key.into()); self }
    pub fn label(mut self, label: impl Into<String>) -> Self { self.label = Some(label.into()); self }
    pub fn required(mut self, required: bool) -> Self { self.required = Some(required); self }
    pub fn required_mark(mut self, mark: RequiredMark) -> Self { self.required_mark = Some(mark); self }
    pub fn optional_label(mut self, label: impl Into<String>) -> Self { self.optional_text = Some(label.into()); self }
    pub fn colon(mut self, colon: bool) -> Self { self.colon = Some(colon); self }
    pub fn layout(mut self, layout: FormLayout) -> Self { self.layout = Some(layout); self }
    pub fn label_align(mut self, align: FormLabelAlign) -> Self { self.label_align = Some(align); self }
    pub fn label_wrap(mut self, wrap: bool) -> Self { self.label_wrap = Some(wrap); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn label_width(mut self, w: f32) -> Self { self.label_width = Some(w); self }
    pub fn tooltip(mut self, tip: impl Into<String>) -> Self { self.tooltip = Some(tip.into()); self }
    pub fn has_feedback(mut self, show: bool) -> Self { self.has_feedback = show; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn no_style(mut self, no_style: bool) -> Self { self.no_style = no_style; self }
    pub fn margin_bottom(mut self, mb: f32) -> Self { self.margin_bottom = Some(mb); self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn help(mut self, help: impl Into<String>) -> Self { self.help = Some(help.into()); self }

    pub fn error(mut self, err: Option<&str>) -> Self {
        if let Some(msg) = err {
            self.status = Some(ValidateStatus::Error);
            self.help = Some(msg.to_owned());
        }
        self
    }

    /// Flags `Error` with `cx.locale().form.format_required(...)` when `missing` is true
    /// and no explicit error message was supplied.
    pub fn required_error(mut self, missing: bool) -> Self {
        if missing && self.status.is_none() {
            self.status = Some(ValidateStatus::Error);
        }
        self
    }

    pub fn warning(mut self, warn: Option<&str>) -> Self {
        if let Some(msg) = warn {
            self.status = Some(ValidateStatus::Warning);
            self.help = Some(msg.to_owned());
        }
        self
    }

    pub fn success(mut self, msg: Option<&str>) -> Self {
        self.status = Some(ValidateStatus::Success);
        if let Some(m) = msg {
            self.help = Some(m.to_owned());
        }
        self
    }

    pub fn validating(mut self, msg: Option<&str>) -> Self {
        self.status = Some(ValidateStatus::Validating);
        if let Some(m) = msg {
            self.help = Some(m.to_owned());
        }
        self
    }

    pub fn extra(mut self, extra: impl Into<String>) -> Self { self.extra = Some(extra.into()); self }

    /// Binds validation status & error/warning help text from `model` for `self.name` (or `self.key`).
    pub fn bind_model(mut self, model: &FormModel) -> Self {
        let field_name = self.name.as_deref().unwrap_or(&self.key);
        if self.status.is_none() {
            self.status = model.status_for(field_name);
        }
        if self.help.is_none()
            && let Some((st, msg)) = model.help_for(field_name)
        {
            if self.status.is_none() {
                self.status = Some(st);
            }
            self.help = Some(msg);
        }
        self
    }

    pub fn parts(mut self, parts: PartModifiers<FormItemPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }
    pub fn map_part(
        mut self,
        part: FormItemPart,
        f: impl Fn(El, &AntTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let inherited = cx
            .store()
            .get::<FormInheritedCfg>(cx.scope(), FORM_INHERITED_CTX_KEY);

        let eff_disabled = self.disabled
            || inherited.as_ref().is_some_and(|c| c.disabled)
            || cx.field_disabled();
        let eff_size = self
            .size
            .or_else(|| inherited.as_ref().and_then(|c| c.size))
            .or(cx.field_size());
        let eff_status = self.status.or(cx.field_status());

        let child_cx = cx.with_field_context(FieldScope {
            status: eff_status,
            disabled: eff_disabled,
            size: eff_size,
        });
        let built_control = match self.control {
            FormItemControl::Static(el) => el,
            FormItemControl::Render(f) => f(&child_cx),
            FormItemControl::Slot(slot) => slot.render_el(&child_cx),
        };
        if self.no_style {
            return built_control;
        }

        let theme = cx.theme();
        let locale = cx.locale();
        let size = eff_size.unwrap_or(theme.component_size);
        let control_h = theme.size_height(size);
        let base_layout = self
            .layout
            .or_else(|| inherited.as_ref().map(|c| c.layout))
            .unwrap_or(FormLayout::Vertical);
        let eff_required_mark = self
            .required_mark
            .or_else(|| inherited.as_ref().map(|c| c.required_mark))
            .unwrap_or(RequiredMark::Default);
        let eff_colon = self
            .colon
            .or_else(|| inherited.as_ref().map(|c| c.colon))
            .unwrap_or(true);
        let eff_label_align = self
            .label_align
            .or_else(|| inherited.as_ref().map(|c| c.label_align))
            .unwrap_or(FormLabelAlign::End);
        let eff_label_wrap = self
            .label_wrap
            .or_else(|| inherited.as_ref().map(|c| c.label_wrap))
            .unwrap_or(false);
        let eff_label_width = self
            .label_width
            .or_else(|| inherited.as_ref().map(|c| c.label_width))
            .unwrap_or(110.0);
        let eff_required = self.required.unwrap_or(false);

        // Official Ant Design v6: horizontal layout stacks vertically at viewport width < 576px.
        let effective_layout =
            if base_layout == FormLayout::Horizontal && theme.screens().width < 576.0 {
                FormLayout::Vertical
            } else {
                base_layout
            };
        let show_colon = eff_colon && effective_layout != FormLayout::Vertical;
        let lbl_color = if eff_disabled {
            theme.color_text_disabled
        } else {
            theme.color_text
        };

        let resolved_help = if self.help.is_none()
            && eff_required
            && eff_status == Some(ValidateStatus::Error)
        {
            Some(
                locale
                    .form
                    .format_required(self.label.as_deref().unwrap_or(""))
                    .trim()
                    .to_owned(),
            )
        } else {
            self.help
        };

        let label_el = self.label.map(|lbl| {
            let mut r = row().center_y().gap(0.0);
            match eff_required_mark {
                RequiredMark::Default if eff_required => {
                    r = r.child(
                        text("*")
                            .font(theme.font_base())
                            .color(theme.error.base)
                            .pr(theme.margin_xxs),
                    );
                }
                RequiredMark::Customize => {
                    let is_zh = is_zh_cn_tag(locale.lang_tag());
                    let (tag_txt, tag_bg, tag_border, tag_fg) = if eff_required {
                        (
                            if is_zh { "必填" } else { "Required" },
                            theme.error.bg,
                            theme.error.border,
                            theme.error.base,
                        )
                    } else {
                        (
                            if is_zh { "可选" } else { "optional" },
                            theme.warning.bg,
                            theme.warning.border,
                            theme.warning.base,
                        )
                    };
                    r = r.child(
                        el().px(6.0).h(20.0).center().mr(6.0)
                            .radius(theme.border_radius_sm)
                            .fill(tag_bg).border(1.0, tag_border).border_layout()
                            .child(text(tag_txt).font(theme.font_sm()).color(tag_fg)),
                    );
                }
                _ => {}
            }
            let mut lbl_txt = text(lbl).font(theme.font_base()).color(lbl_color);
            if eff_label_wrap {
                lbl_txt = lbl_txt.shrink_by(1.0).wrap();
            }
            r = r.child(lbl_txt);
            if eff_required_mark == RequiredMark::Optional && !eff_required {
                let opt_lbl = self.optional_text.unwrap_or_else(|| locale.form.optional.clone());
                r = r.child(
                    text(opt_lbl)
                        .font(theme.font_sm())
                        .color(theme.color_text_tertiary)
                        .pl(theme.margin_xxs),
                );
            }
            if let Some(tip) = self.tooltip {
                r = r.child(
                    el().key(format!("{}/tooltip", self.key)).help(tip).pl(theme.margin_xxs).center().child(
                        AntIcon::new(&crate::icons::QUESTION_CIRCLE)
                            .size(13.0)
                            .color(theme.color_text_tertiary)
                            .build(cx),
                    ),
                );
            }
            if show_colon {
                r = r.child(
                    text(":")
                        .font(theme.font_base())
                        .color(lbl_color)
                        .pl(theme.margin_xxs * 0.5),
                );
            }
            let laid_label = match effective_layout {
                FormLayout::Horizontal => {
                    let mut hr = r.w(eff_label_width).pr(theme.margin_xs);
                    hr = if eff_label_wrap { hr.min_h(control_h) } else { hr.h(control_h).clip_x() };
                    hr = match eff_label_align {
                        FormLabelAlign::Start => hr.justify_start(),
                        FormLabelAlign::End => hr.justify_end(),
                    };
                    hr
                }
                FormLayout::Vertical => r.pb(theme.padding_xs),
                FormLayout::Inline => r.pr(theme.margin_xs).h(control_h),
            };
            self.parts.apply_part(FormItemPart::Label, laid_label, theme)
        });

        let feedback_icon = if self.has_feedback {
            eff_status.map(|st| {
                let (glyph, color, spin) = match st {
                    ValidateStatus::Success => (&crate::icons::CHECK_CIRCLE_FILLED, theme.success.base, false),
                    ValidateStatus::Warning => (&crate::icons::EXCLAMATION_CIRCLE_FILLED, theme.warning.base, false),
                    ValidateStatus::Error => (&crate::icons::CLOSE_CIRCLE_FILLED, theme.error.base, false),
                    ValidateStatus::Validating => (&crate::icons::LOADING, theme.primary.base, true),
                };
                let fb = el()
                    .key(format!("{}/feedback", self.key))
                    .w(20.0)
                    .h(control_h)
                    .center()
                    .child(AntIcon::new(glyph).size(14.0).color(color).spin(spin).build(cx));
                self.parts.apply_part(FormItemPart::Feedback, fb, theme)
            })
        } else {
            None
        };

        let control_wrap = self
            .parts
            .apply_part(FormItemPart::Control, built_control, theme);
        let control_row = if let Some(fb) = feedback_icon {
            row()
                .w_full()
                .center_y()
                .gap(theme.padding_xs)
                .child(el().grow(1.0).min_w(0.0).child(control_wrap))
                .child(fb)
        } else {
            control_wrap
        };

        // Fixed-topology animated help/error disclosure (zero layout bounce + smooth collapse).
        let help_cache_key = format!("{}/help_cache", self.key);
        let has_help = resolved_help.is_some();
        let help_payload = if let Some(ref msg) = resolved_help {
            let entry = FormHelpCache {
                text: msg.clone(),
                status: eff_status,
            };
            cx.store().set(cx.scope(), &help_cache_key, entry.clone());
            Some(entry)
        } else {
            cx.store().get::<FormHelpCache>(cx.scope(), &help_cache_key)
        };

        let help_inner = if let Some(payload) = help_payload {
            let help_c = match payload.status {
                Some(ValidateStatus::Error) => theme.error.base,
                Some(ValidateStatus::Warning) => theme.warning.base,
                Some(ValidateStatus::Success) => theme.success.base,
                _ => theme.color_text_tertiary,
            };
            let mut msg = text(payload.text)
                .key(format!("{}/help", self.key))
                .font(theme.font_base())
                .color(help_c)
                .pt(2.0)
                .wrap();
            if has_help && payload.status == Some(ValidateStatus::Error) {
                msg = msg.role("alert").live_region(LiveRegion::Assertive);
            }
            self.parts.apply_part(FormItemPart::Help, msg, theme)
        } else {
            el().key(format!("{}/help-empty", self.key)).w_full().h(0.0)
        };
        let help_disclosure = MotionPrimitives::animated_disclosure_box(help_inner, has_help, theme)
            .key(format!("{}/help-box", self.key))
            .w_full();

        let mut field_col = col()
            .grow(1.0)
            .min_w(0.0)
            .items_start()
            .gap(2.0)
            .child(control_row)
            .child(help_disclosure);
        if let Some(extra) = self.extra {
            let ex_el = text(extra)
                .w_full()
                .font(theme.font_base())
                .color(theme.color_text_tertiary)
                .pt(2.0)
                .wrap();
            field_col = field_col.child(self.parts.apply_part(FormItemPart::Extra, ex_el, theme));
        }

        let item_mb = self.margin_bottom.unwrap_or(theme.margin_lg);
        let target_spacer_h = if effective_layout == FormLayout::Inline {
            0.0
        } else if has_help {
            (item_mb - 20.0).max(2.0)
        } else {
            item_mb
        };
        let mut spacer = el().w_full().h(target_spacer_h);
        if theme.motion && effective_layout != FormLayout::Inline {
            spacer = spacer
                .animated_changes()
                .frame_motion(Curve::tween_proportional(DISCLOSURE_DURATION, SLIDE_EASING));
        } else {
            spacer = spacer.frame_motion(Anim::INSTANT);
        }

        let body_row = match effective_layout {
            FormLayout::Horizontal => row()
                .w_full()
                .items_start()
                .children(label_el)
                .child(field_col),
            FormLayout::Vertical => col()
                .w_full()
                .children(label_el)
                .child(field_col),
            FormLayout::Inline => row()
                .items_start()
                .children(label_el)
                .child(field_col),
        };
        let mut root = if effective_layout == FormLayout::Inline {
            body_row.key(self.key.clone())
        } else {
            col()
                .key(self.key.clone())
                .w_full()
                .child(body_row)
                .child(spacer)
        };
        if let Some(fk) = self
            .form_key
            .or_else(|| inherited.and_then(|c| c.form_key))
        {
            let field_name = self.name.as_deref().unwrap_or(&self.key);
            root = register_form_item_target(
                cx.store(),
                cx.scope(),
                &fk,
                field_name,
                &self.key,
                self.control_key.as_deref(),
                root,
            );
        }
        let root = self.parts.apply_part(FormItemPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}
