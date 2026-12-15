//! Ant Design `ResultView` (`Success`, `Info`, `Warning`, `Error`, `403`, `404`, `500`, custom `icon`).

use rune::{El, col, el, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ResultStatus {
    #[default]
    Info,
    Success,
    Warning,
    Error,
    Forbidden403,
    NotFound404,
    ServerError500,
    Http403,
    Http404,
    Http500,
}

/// Centered feedback page (`Result`) for `Success`, `Info`, `Warning`, `Error`, `403`, `404`, `500`.
pub struct ResultView {
    key: Option<String>,
    status: ResultStatus,
    title: String,
    sub_title: Option<String>,
    custom_icon: Option<El>,
    extra: Vec<El>,
    children: Vec<El>,
}

impl ResultView {
    pub fn new(status: ResultStatus, title: impl Into<String>) -> Self {
        Self {
            key: None,
            status,
            title: title.into(),
            sub_title: None,
            custom_icon: None,
            extra: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn sub_title(mut self, sub: impl Into<String>) -> Self { self.sub_title = Some(sub.into()); self }
    pub fn icon(mut self, icon: El) -> Self { self.custom_icon = Some(icon); self }
    pub fn extra(mut self, el: El) -> Self { self.extra.push(el); self }
    pub fn child(mut self, el: El) -> Self { self.children.push(el); self }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let sel_tint = theme.primary.base.alpha(0.22);
        let badge = self.custom_icon.unwrap_or_else(|| match self.status {
            ResultStatus::Success => AntIcon::new(&crate::icons::CHECK_CIRCLE_FILLED)
                .size(72.0)
                .color(theme.success.base)
                .build(cx),
            ResultStatus::Info => AntIcon::new(&crate::icons::INFO_CIRCLE_FILLED)
                .size(72.0)
                .color(theme.info.base)
                .build(cx),
            ResultStatus::Warning => AntIcon::new(&crate::icons::WARNING_FILLED)
                .size(72.0)
                .color(theme.warning.base)
                .build(cx),
            ResultStatus::Error => AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
                .size(72.0)
                .color(theme.error.base)
                .build(cx),
            ResultStatus::Forbidden403 | ResultStatus::Http403 => el()
                .w(252.0)
                .h(268.0)
                .center()
                .child(rune::icon(&crate::icons::RESULT_403, 252.0)),
            ResultStatus::NotFound404 | ResultStatus::Http404 => el()
                .w(252.0)
                .h(268.0)
                .center()
                .child(rune::icon(&crate::icons::RESULT_404, 252.0)),
            ResultStatus::ServerError500 | ResultStatus::Http500 => el()
                .w(254.0)
                .h(268.0)
                .center()
                .child(rune::icon(&crate::icons::RESULT_500, 254.0)),
        });

        let pad_x = if theme.screens().is_mobile() { 16.0 } else { 32.0 };
        let mut root = col()
            .w_full()
            .selection_group(true)
            .px(pad_x)
            .py(32.0)
            .center()
            .gap(8.0)
            .child(el().pb(8.0).child(badge))
            .child(
                text(self.title)
                    .font(theme.heading(3))
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            );

        if let Some(sub) = self.sub_title {
            root = root.child(
                text(sub)
                    .font(theme.font_base())
                    .color(theme.color_text_secondary)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            );
        }
        if !self.extra.is_empty() {
            root = root.child(row().pt(16.0).flex_wrap().gap(8.0).center().children(self.extra));
        }
        if !self.children.is_empty() {
            root = root.child(
                col()
                    .w_full()
                    .max_w(640.0)
                    .mt(16.0)
                    .px(if theme.screens().is_mobile() { 16.0 } else { 40.0 })
                    .py(24.0)
                    .gap(8.0)
                    .radius(theme.border_radius_lg)
                    .fill(theme.color_fill_alter)
                    .children(self.children),
            );
        }
        if let Some(key) = self.key {
            root = root.key(key);
        }
        root
    }
}
