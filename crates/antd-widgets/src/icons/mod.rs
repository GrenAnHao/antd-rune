//! Official Ant Design vector icon catalog (`@ant-design/icons-svg`, 1024×1024 SVG paths)
//! and official `Empty` / `Result` / brand SVG illustrations.

pub mod filled;
pub mod illustrations;
pub mod outlined;

pub use antd_primitives::icons::{AntIcon, recolor_two_tone};
#[cfg(feature = "full-icons")]
use rune::Icon;

pub use filled::{
    CARET_DOWN, CARET_RIGHT, CARET_UP, CHECK_CIRCLE_FILLED, CLOSE_CIRCLE_FILLED,
    EXCLAMATION_CIRCLE_FILLED, INFO_CIRCLE_FILLED, STAR_FILLED, WARNING_FILLED,
};
#[cfg(feature = "full-icons")]
pub use filled::{
    ALIPAY_CIRCLE_FILLED, APPLE_FILLED, BELL_FILLED, BUG_FILLED, BULB_FILLED, CARET_LEFT,
    CHECK_CIRCLE_TWO_TONE, CHECK_SQUARE_FILLED, CHROME_FILLED, CLOSE_SQUARE_FILLED, CLOUD_FILLED,
    CROWN_FILLED, EYE_TWO_TONE, FIRE_FILLED, FLAG_FILLED, FOLDER_FILLED, GITHUB_FILLED,
    HEART_FILLED, HEART_TWO_TONE, HOME_FILLED, LIKE_FILLED, LOCK_FILLED, MINUS_CIRCLE_FILLED,
    PLUS_CIRCLE_FILLED, QUESTION_CIRCLE_FILLED, SETTING_FILLED, SMILE_FILLED, SMILE_TWO_TONE,
    THUNDERBOLT_FILLED, WECHAT_FILLED, WINDOWS_FILLED,
};

pub use illustrations::{
    ANT_LOGO, EMPTY_DEFAULT_DARK, EMPTY_DEFAULT_LIGHT, EMPTY_SIMPLE_DARK, EMPTY_SIMPLE_LIGHT,
    RESULT_403, RESULT_404, RESULT_500, empty_default, empty_simple,
};

pub use outlined::{
    CALENDAR, CHECK, CHECK_CIRCLE, CLOCK_CIRCLE, CLOSE, CLOSE_CIRCLE, COMPRESS, COPY, DELETE,
    DOUBLE_LEFT, DOUBLE_RIGHT, DOWN, DOWNLOAD, EDIT, ELLIPSIS, EXCLAMATION_CIRCLE, EXPAND, EYE,
    EYE_INVISIBLE, FILE_TEXT, FILTER, FOLDER, FOLDER_OPEN, FULLSCREEN, FULLSCREEN_EXIT,
    HOLDER_ICON, INBOX, INFO_CIRCLE, LEFT, LOADING, MENU, MENU_FOLD, MENU_UNFOLD, MINUS,
    MINUS_CIRCLE, MORE, PAPER_CLIP, PICTURE, PLUS, PUSHPIN, QUESTION_CIRCLE, RELOAD, RIGHT,
    ROTATE_LEFT, ROTATE_RIGHT, SCISSOR, SEARCH, SWAP, SWAP_RIGHT, UNDO, UP, UPLOAD,
    VERTICAL_ALIGN_TOP, ZOOM_IN, ZOOM_OUT,
};
#[cfg(feature = "full-icons")]
pub use outlined::{
    ALIGN_CENTER, ALIGN_LEFT, ALIGN_RIGHT, ANT_DESIGN, API, APPSTORE, AREA_CHART, ARROW_DOWN,
    ARROW_LEFT, ARROW_RIGHT, ARROW_UP, AUDIO, BAR_CHART, BELL, BG_COLORS, BOLD, BOOK, BRANCHES,
    BUG, BULB, CAMERA, CLOUD, CLOUD_DOWNLOAD, CLOUD_UPLOAD, CODE, COMMENT, COMPASS, CONTAINER,
    CONTROL, CROWN, CUSTOMER_SERVICE, DASHBOARD, DATABASE, DESKTOP, DISLIKE, ENVIRONMENT,
    EXPERIMENT, EXPORT, FIRE, FLAG, FONT_SIZE, FORM_ICON, FROWN, GIFT, GITHUB, GLOBAL, HEART,
    HIGHLIGHT, HISTORY, HOME, IMPORT, ITALIC, KEY, LAPTOP, LIKE, LINE_CHART, LINK_ICON,
    LOADING_3_QUARTERS, LOCK, LOGIN, LOGOUT, MAIL, MESSAGE, MOBILE, MOON, NOTIFICATION,
    ORDERED_LIST, PAUSE_CIRCLE, PHONE, PIE_CHART, PLAY_CIRCLE, PLUS_CIRCLE, POWEROFF, PRINTER,
    QRCODE_ICON, REDO, ROCKET, SAFETY, SAVE, SEND, SETTING, SHARE_ALT, SHOPPING_CART, SLIDERS,
    SMILE, SOLUTION, SORT_ASCENDING, SORT_DESCENDING, STAR, SUN, SYNC, TABLE_ICON, TAG_ICON, TEAM,
    THUNDERBOLT, TOOL, TRANSLATION, TROPHY, UNDERLINE, UNLOCK, UNORDERED_LIST, USER, WARNING,
    WIFI,
};

/// Returns the full built-in official Ant Design icon catalog `(AntDesignName, &Icon)`.
#[cfg(feature = "full-icons")]
pub fn all_icons() -> Vec<(&'static str, &'static Icon)> {
    let mut out = Vec::with_capacity(outlined::LIST.len() + filled::LIST.len());
    out.extend_from_slice(outlined::LIST);
    out.extend_from_slice(filled::LIST);
    out
}

/// Returns only official Outlined icons.
#[cfg(feature = "full-icons")]
pub fn outlined_icons() -> &'static [(&'static str, &'static Icon)] {
    outlined::LIST
}

/// Returns only official Filled icons.
#[cfg(feature = "full-icons")]
pub fn filled_icons() -> &'static [(&'static str, &'static Icon)] {
    filled::LIST
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_reexports_core_icons_with_exact_identity() {
        assert!(std::ptr::eq(&PLUS, &antd_primitives::core_icons::PLUS));
        assert!(std::ptr::eq(
            &CLOSE_CIRCLE_FILLED,
            &antd_primitives::core_icons::CLOSE_CIRCLE_FILLED
        ));
    }

    #[cfg(feature = "full-icons")]
    #[test]
    fn full_icon_catalog_counts_match_sum_of_lists() {
        assert_eq!(all_icons().len(), outlined_icons().len() + filled_icons().len());
    }
}
