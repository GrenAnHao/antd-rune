//! Ant Design `ResultView` (`Success`, `Info`, `Warning`, `Error`, `403`, `404`, `500`, custom `IconSource`, `ResultPart`).

use rune::{El, col, el, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers, Slot};
use crate::theme::AntTheme;

/// Semantic sub-parts of [`ResultView`] customizable via [`PartModifiers<ResultPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResultPart {
    Root,
    Icon,
    Title,
    SubTitle,
    Extra,
    Content,
}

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
    title: Slot,
    sub_title: Option<Slot>,
    custom_icon: Option<El>,
    icon_source: Option<IconSource>,
    extra: Vec<El>,
    children: Vec<El>,
    parts: PartModifiers<ResultPart>,
}

impl ResultView {
    pub fn new(status: ResultStatus, title: impl Into<Slot>) -> Self {
        Self {
            key: None,
            status,
            title: title.into(),
            sub_title: None,
            custom_icon: None,
            icon_source: None,
            extra: Vec::new(),
            children: Vec::new(),
            parts: PartModifiers::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn sub_title(mut self, sub: impl Into<Slot>) -> Self { self.sub_title = Some(sub.into()); self }
    pub fn icon(mut self, icon: El) -> Self { self.custom_icon = Some(icon); self }
    pub fn icon_source(mut self, icon: impl Into<IconSource>) -> Self { self.icon_source = Some(icon.into()); self }
    pub fn extra(mut self, el: El) -> Self { self.extra.push(el); self }
    pub fn child(mut self, el: El) -> Self { self.children.push(el); self }
    pub fn parts(mut self, parts: PartModifiers<ResultPart>) -> Self { self.parts = parts; self }
    pub fn map_part(mut self, part: ResultPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let sel_tint = theme.primary.base.alpha(0.22);
        let badge = if let Some(src) = self.icon_source {
            src.render(cx, 72.0, theme.primary.base)
        } else if let Some(custom) = self.custom_icon {
            custom
        } else {
            match self.status {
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
                    .w(250.0)
                    .h(295.0)
                    .center()
                    .child(rune::icon(&crate::icons::RESULT_403, 250.0)),
                ResultStatus::NotFound404 | ResultStatus::Http404 => el()
                    .w(250.0)
                    .h(295.0)
                    .center()
                    .child(rune::icon(&crate::icons::RESULT_404, 250.0)),
                ResultStatus::ServerError500 | ResultStatus::Http500 => el()
                    .w(250.0)
                    .h(295.0)
                    .center()
                    .child(rune::icon(&crate::icons::RESULT_500, 250.0)),
            }
        };
        let icon_el = self.parts.apply_part(ResultPart::Icon, el().pb(16.0).child(badge), theme);

        let title_el = match self.title {
            Slot::Text(s) => text(s)
                .font(rune::TextStyle::new(theme.font_size_heading_3, 400.0))
                .color(theme.color_text)
                .selectable(true)
                .selection_color(sel_tint)
                .wrap(),
            Slot::Custom { render, .. } => render(cx),
        };
        let title_el = self.parts.apply_part(ResultPart::Title, title_el, theme);

        let pad_x = if theme.screens().is_mobile() { 16.0 } else { 32.0 };
        let mut root = col()
            .w_full()
            .selection_group(true)
            .px(pad_x)
            .py(48.0)
            .center()
            .gap(8.0)
            .child(icon_el)
            .child(title_el);

        if let Some(sub_slot) = self.sub_title {
            let sub_el = match sub_slot {
                Slot::Text(sub) => text(sub)
                    .font(theme.font_base())
                    .color(theme.color_text_secondary)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
                Slot::Custom { render, .. } => render(cx),
            };
            root = root.child(self.parts.apply_part(ResultPart::SubTitle, sub_el, theme));
        }
        if !self.extra.is_empty() {
            let extra_row = self.parts.apply_part(
                ResultPart::Extra,
                row().pt(16.0).flex_wrap().gap(8.0).center().children(self.extra),
                theme,
            );
            root = root.child(extra_row);
        }
        if !self.children.is_empty() {
            let body = self.parts.apply_part(
                ResultPart::Content,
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
                theme,
            );
            root = root.child(body);
        }
        if let Some(key) = self.key {
            root = root.key(key);
        }
        let root = self.parts.apply_part(ResultPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}
