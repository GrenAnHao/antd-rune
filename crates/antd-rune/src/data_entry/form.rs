//! Ant Design `Form` and `FormItem` layout and validation (`Data Entry`).

use rune::{El, LiveRegion, col, row, text};

use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FormLayout {
    #[default]
    Horizontal,
    Vertical,
    Inline,
}

/// One labeled field row (`Form.Item`) with required asterisk, validation status, and live-region error alert.
pub struct FormItem {
    key: String,
    label: Option<String>,
    required: bool,
    colon: bool,
    layout: FormLayout,
    size: Option<ComponentSize>,
    label_width: f32,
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
            colon: true,
            layout: FormLayout::Vertical,
            size: None,
            label_width: 110.0,
            status: None,
            help: None,
            extra: None,
            control,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self { self.label = Some(label.into()); self }
    pub fn required(mut self, required: bool) -> Self { self.required = required; self }
    pub fn colon(mut self, colon: bool) -> Self { self.colon = colon; self }
    pub fn layout(mut self, layout: FormLayout) -> Self { self.layout = layout; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn label_width(mut self, w: f32) -> Self { self.label_width = w; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn help(mut self, help: impl Into<String>) -> Self { self.help = Some(help.into()); self }

    pub fn error(mut self, err: Option<&str>) -> Self {
        if let Some(msg) = err {
            self.status = Some(ValidateStatus::Error);
            self.help = Some(msg.to_owned());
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

    pub fn extra(mut self, extra: impl Into<String>) -> Self { self.extra = Some(extra.into()); self }

    pub fn build(self, theme: &AntTheme) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let control_h = theme.size_height(size);
        let show_colon = self.colon && self.layout != FormLayout::Vertical;

        let label_el = self.label.map(|lbl| {
            let mut r = row().center_y();
            if self.required {
                r = r.child(
                    text("*")
                        .font(theme.font_base())
                        .color(theme.error.base)
                        .pr(theme.margin_xxs),
                );
            }
            r = r.child(text(lbl).font(theme.font_base()).color(theme.color_text));
            if show_colon {
                r = r.child(
                    text(":")
                        .font(theme.font_base())
                        .color(theme.color_text)
                        .pl(theme.margin_xxs * 0.5),
                );
            }
            match self.layout {
                FormLayout::Horizontal => r
                    .w(self.label_width)
                    .justify_end()
                    .pr(theme.margin_xs)
                    .h(control_h),
                FormLayout::Vertical => r.pb(theme.padding_xs),
                FormLayout::Inline => r.pr(theme.margin_xs).h(control_h),
            }
        });

        let mut field_col = col().grow(1.0).min_w(0.0).gap(2.0).child(self.control);
        if let Some(help) = self.help {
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

        let item_mb = theme.margin_lg;
        match self.layout {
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
    gap: Option<f32>,
    items: Vec<El>,
}

impl Form {
    pub fn new() -> Self {
        Self {
            key: None,
            layout: FormLayout::Vertical,
            gap: None,
            items: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }

    pub fn layout(mut self, layout: FormLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn item(mut self, item: El) -> Self { self.items.push(item); self }

    pub fn items(mut self, items: impl IntoIterator<Item = El>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let gap = self
            .gap
            .unwrap_or(if self.layout == FormLayout::Inline { theme.margin } else { 0.0 });
        let mut container = match self.layout {
            FormLayout::Inline => row().w_full().flex_wrap().gap(gap).items_start(),
            _ => col().w_full().gap(gap),
        };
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
