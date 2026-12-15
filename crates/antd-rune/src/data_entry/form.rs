//! Ant Design `Form` and `FormItem` layout, `RequiredMark`, `hasFeedback`, `tooltip`,
//! responsive horizontal-to-vertical wrap (`< 576px`), and live-region validation (`Data Entry`).

use rune::{El, LiveRegion, col, el, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::locale::is_zh_cn_tag;
use crate::types::{ComponentSize, ValidateStatus};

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

/// One labeled field row (`Form.Item`) with required mark modes, optional tooltip icon,
/// `has_feedback` status icon, validation message, and live-region error alert.
pub struct FormItem {
    key: String,
    label: Option<String>,
    required: bool,
    required_mark: RequiredMark,
    optional_text: Option<String>,
    colon: bool,
    layout: FormLayout,
    label_align: FormLabelAlign,
    size: Option<ComponentSize>,
    label_width: f32,
    tooltip: Option<String>,
    has_feedback: bool,
    disabled: bool,
    no_style: bool,
    margin_bottom: Option<f32>,
    status: Option<ValidateStatus>,
    help: Option<String>,
    extra: Option<String>,
    control: El,
}

impl FormItem {
    pub fn new(key: impl Into<String>, control: El) -> Self {
        Self {
            key: key.into(),
            label: None,
            required: false,
            required_mark: RequiredMark::Default,
            optional_text: None,
            colon: true,
            layout: FormLayout::Vertical,
            label_align: FormLabelAlign::End,
            size: None,
            label_width: 110.0,
            tooltip: None,
            has_feedback: false,
            disabled: false,
            no_style: false,
            margin_bottom: None,
            status: None,
            help: None,
            extra: None,
            control,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self { self.label = Some(label.into()); self }
    pub fn required(mut self, required: bool) -> Self { self.required = required; self }
    pub fn required_mark(mut self, mark: RequiredMark) -> Self { self.required_mark = mark; self }
    pub fn optional_label(mut self, label: impl Into<String>) -> Self { self.optional_text = Some(label.into()); self }
    pub fn colon(mut self, colon: bool) -> Self { self.colon = colon; self }
    pub fn layout(mut self, layout: FormLayout) -> Self { self.layout = layout; self }
    pub fn label_align(mut self, align: FormLabelAlign) -> Self { self.label_align = align; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn label_width(mut self, w: f32) -> Self { self.label_width = w; self }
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

    pub fn build(self, cx: &UiCtx) -> El {
        if self.no_style {
            return self.control;
        }
        let theme = cx.theme();
        let locale = cx.locale();
        let size = self.size.unwrap_or(theme.component_size);
        let control_h = theme.size_height(size);
        // Official Ant Design v6: horizontal layout stacks vertically at viewport width < 576px.
        let effective_layout = if self.layout == FormLayout::Horizontal && theme.screens().width < 576.0 {
            FormLayout::Vertical
        } else {
            self.layout
        };
        let show_colon = self.colon && effective_layout != FormLayout::Vertical;
        let lbl_color = if self.disabled { theme.color_text_disabled } else { theme.color_text };

        let resolved_help = if self.help.is_none()
            && self.required
            && self.status == Some(ValidateStatus::Error)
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
            match self.required_mark {
                RequiredMark::Default if self.required => {
                    r = r.child(
                        text("*")
                            .font(theme.font_base())
                            .color(theme.error.base)
                            .pr(theme.margin_xxs),
                    );
                }
                RequiredMark::Customize => {
                    let is_zh = is_zh_cn_tag(locale.lang_tag());
                    let (tag_txt, tag_bg, tag_border, tag_fg) = if self.required {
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
            r = r.child(text(lbl).font(theme.font_base()).color(lbl_color));
            if self.required_mark == RequiredMark::Optional && !self.required {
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
            match effective_layout {
                FormLayout::Horizontal => {
                    let mut hr = r.w(self.label_width).pr(theme.margin_xs).h(control_h);
                    hr = match self.label_align {
                        FormLabelAlign::Start => hr.justify_start(),
                        FormLabelAlign::End => hr.justify_end(),
                    };
                    hr
                }
                FormLayout::Vertical => r.pb(theme.padding_xs),
                FormLayout::Inline => r.pr(theme.margin_xs).h(control_h),
            }
        });

        let feedback_icon = if self.has_feedback {
            self.status.map(|st| {
                let (glyph, color, spin) = match st {
                    ValidateStatus::Success => (&crate::icons::CHECK_CIRCLE_FILLED, theme.success.base, false),
                    ValidateStatus::Warning => (&crate::icons::EXCLAMATION_CIRCLE_FILLED, theme.warning.base, false),
                    ValidateStatus::Error => (&crate::icons::CLOSE_CIRCLE_FILLED, theme.error.base, false),
                    ValidateStatus::Validating => (&crate::icons::LOADING, theme.primary.base, true),
                };
                el().key(format!("{}/feedback", self.key)).w(20.0).h(control_h).center().child(
                    AntIcon::new(glyph).size(14.0).color(color).spin(spin).build(cx),
                )
            })
        } else {
            None
        };

        let control_row = if let Some(fb) = feedback_icon {
            row()
                .w_full()
                .center_y()
                .gap(theme.padding_xs)
                .child(el().grow(1.0).min_w(0.0).child(self.control))
                .child(fb)
        } else {
            self.control
        };

        let mut field_col = col().grow(1.0).min_w(0.0).gap(2.0).child(control_row);
        if let Some(help) = resolved_help {
            let help_c = match self.status {
                Some(ValidateStatus::Error) => theme.error.base,
                Some(ValidateStatus::Warning) => theme.warning.base,
                Some(ValidateStatus::Success) => theme.success.base,
                _ => theme.color_text_tertiary,
            };
            let mut msg = text(help)
                .key(format!("{}/help", self.key))
                .font(theme.font_base())
                .color(help_c)
                .pt(2.0)
                .wrap();
            if self.status == Some(ValidateStatus::Error) {
                msg = msg.role("alert").live_region(LiveRegion::Assertive);
            }
            field_col = field_col.child(msg);
        }
        if let Some(extra) = self.extra {
            field_col = field_col.child(
                text(extra)
                    .font(theme.font_base())
                    .color(theme.color_text_tertiary)
                    .pt(2.0)
                    .wrap(),
            );
        }

        let item_mb = self.margin_bottom.unwrap_or(theme.margin_lg);
        match effective_layout {
            FormLayout::Horizontal => row()
                .key(self.key)
                .w_full()
                .items_start()
                .pb(item_mb)
                .children(label_el)
                .child(field_col),
            FormLayout::Vertical => col()
                .key(self.key)
                .w_full()
                .pb(item_mb)
                .children(label_el)
                .child(field_col),
            FormLayout::Inline => row()
                .key(self.key)
                .items_start()
                .children(label_el)
                .child(field_col),
        }
    }
}

/// Container grouping `FormItem`s under a shared `FormLayout`.
pub struct Form {
    key: Option<String>,
    layout: FormLayout,
    required_mark: RequiredMark,
    disabled: bool,
    size: Option<ComponentSize>,
    gap: Option<f32>,
    max_width: Option<f32>,
    items: Vec<El>,
}

impl Form {
    pub fn new() -> Self {
        Self {
            key: None,
            layout: FormLayout::Vertical,
            required_mark: RequiredMark::Default,
            disabled: false,
            size: None,
            gap: None,
            max_width: None,
            items: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn layout(mut self, layout: FormLayout) -> Self { self.layout = layout; self }
    pub fn required_mark(mut self, mark: RequiredMark) -> Self { self.required_mark = mark; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn gap(mut self, gap: f32) -> Self { self.gap = Some(gap); self }
    pub fn max_width(mut self, w: f32) -> Self { self.max_width = Some(w); self }
    pub fn item(mut self, item: El) -> Self { self.items.push(item); self }

    pub fn items(mut self, items: impl IntoIterator<Item = El>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let _ = (self.required_mark, self.size);
        let gap = self
            .gap
            .unwrap_or(if self.layout == FormLayout::Inline { theme.margin } else { 0.0 });
        let mut container = match self.layout {
            FormLayout::Inline => row().w_full().flex_wrap().gap(gap).items_start(),
            _ => col().w_full().gap(gap),
        };
        if let Some(mw) = self.max_width {
            container = container.max_w(mw);
        }
        if self.disabled {
            container = container.disabled(true);
        }
        if let Some(key) = self.key {
            container = container.key(key);
        }
        container.children(self.items)
    }
}

impl Default for Form {
    fn default() -> Self {
        Self::new()
    }
}
