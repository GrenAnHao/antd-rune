//! Official Ant Design vector icon catalog (`@ant-design/icons-svg`, 1024×1024 SVG paths)
//! and official `Empty` / `Result` / brand SVG illustrations.

pub mod filled;
pub mod illustrations;
pub mod outlined;

pub use filled::{
    ALIPAY_CIRCLE_FILLED, APPLE_FILLED, BELL_FILLED, BUG_FILLED, BULB_FILLED, CARET_DOWN,
    CARET_LEFT, CARET_RIGHT, CARET_UP, CHECK_CIRCLE_FILLED, CHECK_CIRCLE_TWO_TONE,
    CHECK_SQUARE_FILLED, CHROME_FILLED, CLOSE_CIRCLE_FILLED, CLOSE_SQUARE_FILLED, CLOUD_FILLED,
    CROWN_FILLED, EXCLAMATION_CIRCLE_FILLED, EYE_TWO_TONE, FIRE_FILLED, FLAG_FILLED, FOLDER_FILLED,
    GITHUB_FILLED, HEART_FILLED, HEART_TWO_TONE, HOME_FILLED, INFO_CIRCLE_FILLED, LIKE_FILLED,
    LOCK_FILLED, MINUS_CIRCLE_FILLED, PLUS_CIRCLE_FILLED, QUESTION_CIRCLE_FILLED, SETTING_FILLED,
    SMILE_FILLED, SMILE_TWO_TONE, STAR_FILLED, THUNDERBOLT_FILLED, WARNING_FILLED, WECHAT_FILLED,
    WINDOWS_FILLED,
};
pub use illustrations::{
    ANT_LOGO, EMPTY_DEFAULT_DARK, EMPTY_DEFAULT_LIGHT, EMPTY_SIMPLE_DARK, EMPTY_SIMPLE_LIGHT,
    RESULT_403, RESULT_404, RESULT_500, empty_default, empty_simple,
};
pub use outlined::{
    ALIGN_CENTER, ALIGN_LEFT, ALIGN_RIGHT, ANT_DESIGN, API, APPSTORE, AREA_CHART, ARROW_DOWN,
    ARROW_LEFT, ARROW_RIGHT, ARROW_UP, AUDIO, BAR_CHART, BELL, BG_COLORS, BOLD, BOOK, BRANCHES, BUG, BULB,
    CALENDAR, CAMERA, CHECK, CHECK_CIRCLE, CLOCK_CIRCLE, CLOSE, CLOSE_CIRCLE, CLOUD,
    CLOUD_DOWNLOAD, CLOUD_UPLOAD, CODE, COMMENT, COMPASS, COMPRESS, CONTAINER, CONTROL, COPY,
    CROWN,
    CUSTOMER_SERVICE, DASHBOARD, DATABASE, DELETE, DESKTOP, DISLIKE, DOUBLE_LEFT, DOUBLE_RIGHT,
    DOWN, DOWNLOAD, EDIT, ELLIPSIS, ENVIRONMENT, EXCLAMATION_CIRCLE, EXPAND, EXPERIMENT, EXPORT,
    EYE, EYE_INVISIBLE, FILE_TEXT, FILTER, FIRE, FLAG, FOLDER, FOLDER_OPEN, FONT_SIZE, FORM_ICON,
    FROWN, FULLSCREEN, FULLSCREEN_EXIT, GIFT, GITHUB, GLOBAL, HEART, HIGHLIGHT, HISTORY, HOME,
    IMPORT,
    INBOX, INFO_CIRCLE, ITALIC, KEY, LAPTOP, LEFT, LIKE, LINE_CHART, LINK_ICON, LOADING,
    LOADING_3_QUARTERS, LOCK, LOGIN, LOGOUT, MAIL, MENU, MENU_FOLD, MENU_UNFOLD, MESSAGE, MINUS,
    MINUS_CIRCLE, MOBILE, MOON, MORE, NOTIFICATION, ORDERED_LIST, PAPER_CLIP, PAUSE_CIRCLE, PHONE,
    PICTURE, PIE_CHART, PLAY_CIRCLE, PLUS, PLUS_CIRCLE, POWEROFF, PRINTER, PUSHPIN, QRCODE_ICON,
    QUESTION_CIRCLE, REDO, RELOAD, RIGHT, ROCKET, ROTATE_LEFT, ROTATE_RIGHT, SAFETY, SAVE, SCISSOR,
    SEARCH, SEND, SETTING, SHARE_ALT, SHOPPING_CART, SLIDERS, SMILE, SOLUTION, SORT_ASCENDING,
    SORT_DESCENDING, STAR, SUN, SWAP, SWAP_RIGHT, SYNC, TABLE_ICON, TAG_ICON, TEAM, THUNDERBOLT, TOOL,
    TRANSLATION, TROPHY, UNDERLINE, UNDO, UNLOCK, UNORDERED_LIST, UP, UPLOAD, USER,
    VERTICAL_ALIGN_TOP, WARNING, WIFI, ZOOM_IN, ZOOM_OUT,
};

use rune::{Color, El, Icon, LoopSpec};

use crate::context::UiCtx;
use crate::primitives::IconSource;

/// Renders an official Ant Design SVG icon, runtime [`OwnedIcon`]/`Arc<Icon>`, or custom
/// [`IconSource`] with theme-aware tinting, hover-group tinting, and optional GPU-driven spin
/// animation (`LoopSpec::rotation(1.0)`).
pub struct AntIcon {
    source: IconSource,
    size: f32,
    color: Option<Color>,
    group_color: Option<Color>,
    preserve_colors: bool,
    spin: bool,
    rotate_deg: Option<f32>,
    label: Option<String>,
}

impl AntIcon {
    pub fn new(source: impl Into<IconSource>) -> Self {
        Self {
            source: source.into(),
            size: 16.0,
            color: None,
            group_color: None,
            preserve_colors: false,
            spin: false,
            rotate_deg: None,
            label: None,
        }
    }

    /// Creates a multi-color / two-tone icon builder that preserves explicit SVG fill colors
    /// instead of overriding them with monochrome `.color(...)`.
    pub fn two_tone(source: impl Into<IconSource>) -> Self {
        Self {
            preserve_colors: true,
            ..Self::new(source)
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Icon foreground color while its nearest ancestor `.hover_group_pointer()` is hovered.
    pub fn group_color(mut self, color: Color) -> Self {
        self.group_color = Some(color);
        self
    }

    /// Enables smooth 1.0s continuous GPU rotation (matching Ant Design `<Icon spin />`).
    pub fn spin(mut self, spin: bool) -> Self {
        self.spin = spin;
        self
    }

    /// Static clockwise rotation in degrees (matching Ant Design `<Icon rotate={deg} />`).
    pub fn rotate(mut self, degrees: f32) -> Self {
        self.rotate_deg = Some(degrees);
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let mut el = if self.preserve_colors && self.color.is_none() {
            match &self.source {
                IconSource::Static(ic) => rune::icon(*ic, self.size),
                IconSource::Dynamic(ow) => rune::icon(ow.clone(), self.size),
                IconSource::Custom(_) => self.source.render(cx, self.size, cx.theme().color_text),
            }
        } else {
            let color = self.color.unwrap_or(cx.theme().color_text);
            self.source
                .render_with_group_color(cx, self.size, color, self.group_color)
        };
        if let Some(deg) = self.rotate_deg {
            el = el.icon_rotation(deg.to_radians());
        }
        if self.spin {
            el = el.looping(LoopSpec::rotation(1.0));
        }
        if let Some(label) = self.label {
            el = el.role("img").label(label);
        }
        el
    }
}

/// Builds a recolored two-tone [`IconSource`] from an official two-tone `Icon` asset (`icon/demo/two-tone.tsx`).
pub fn recolor_two_tone(
    name: &'static str,
    icon: &'static Icon,
    primary_hex: &str,
    secondary_hex: &str,
) -> IconSource {
    let mut svg = icon.body.to_owned();
    for pat in ["#1677FF", "#EB2F96", "#52C41A", "#333"] {
        svg = svg.replace(pat, primary_hex);
    }
    for pat in ["#E6F4FF", "#FFF0F6", "#F6FFED", "#E6E6E6"] {
        svg = svg.replace(pat, secondary_hex);
    }
    IconSource::svg(name, svg)
}

/// Returns the full built-in official Ant Design icon catalog `(AntDesignName, &Icon)`.
pub fn all_icons() -> Vec<(&'static str, &'static Icon)> {
    let mut out = Vec::with_capacity(outlined::LIST.len() + filled::LIST.len());
    out.extend_from_slice(outlined::LIST);
    out.extend_from_slice(filled::LIST);
    out
}

/// Returns only official Outlined icons.
pub fn outlined_icons() -> &'static [(&'static str, &'static Icon)] {
    outlined::LIST
}

/// Returns only official Filled icons.
pub fn filled_icons() -> &'static [(&'static str, &'static Icon)] {
    filled::LIST
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rune::{Cx, Env, Runtime, row};

    use super::*;
    use crate::theme::AntTheme;

    #[test]
    fn ant_icon_renders_static_dynamic_and_custom_icon_sources() {
        struct IconViewState {
            cx: UiCtx,
            dyn_src: IconSource,
            custom_src: IconSource,
        }
        fn view(st: &IconViewState, _: &mut Cx<IconViewState>) -> El {
            row()
                .key("icons-row")
                .size(120.0, 40.0)
                .child(
                    AntIcon::new(&CLOSE)
                        .size(18.0)
                        .color(st.cx.theme().primary.base)
                        .group_color(st.cx.theme().primary.hover)
                        .rotate(90.0)
                        .label("Close icon")
                        .build(&st.cx)
                        .key("ic-static"),
                )
                .child(
                    AntIcon::new(st.dyn_src.clone())
                        .size(18.0)
                        .spin(true)
                        .build(&st.cx)
                        .key("ic-dynamic"),
                )
                .child(
                    AntIcon::new(st.custom_src.clone())
                        .size(20.0)
                        .build(&st.cx),
                )
        }

        let theme = AntTheme::light();
        let cx = UiCtx::standalone(&theme);
        let dyn_src: IconSource = Arc::new(Icon {
            name: "runtime-badge",
            view: 16.0,
            body: r#"<circle cx="8" cy="8" r="6" fill="currentColor"/>"#,
        })
        .into();
        let custom_src = IconSource::custom(|ctx, sz, _| {
            rune::el()
                .key("ic-custom")
                .size(sz, sz)
                .fill(ctx.theme().success.base)
        });

        let mut rt = Runtime::new(
            IconViewState {
                cx,
                dyn_src,
                custom_src,
            },
            view,
            (160.0, 60.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        let els = rt.elements();
        let static_el = els.iter().find(|e| e.key.as_deref() == Some("ic-static")).unwrap();
        let dyn_el = els.iter().find(|e| e.key.as_deref() == Some("ic-dynamic")).unwrap();
        let custom_el = els.iter().find(|e| e.key.as_deref() == Some("ic-custom")).unwrap();
        assert_eq!((static_el.rect[2], static_el.rect[3]), (18.0, 18.0));
        assert_eq!((dyn_el.rect[2], dyn_el.rect[3]), (18.0, 18.0));
        assert_eq!((custom_el.rect[2], custom_el.rect[3]), (20.0, 20.0));
    }
}
