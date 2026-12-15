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

pub use antd_primitives::icons::{AntIcon, recolor_two_tone};
use rune::Icon;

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
    use super::*;

    #[test]
    fn catalog_reexports_core_icons_with_exact_identity() {
        assert_eq!(all_icons().len(), outlined_icons().len() + filled_icons().len());
        assert!(std::ptr::eq(&PLUS, &antd_primitives::core_icons::PLUS));
        assert!(std::ptr::eq(&CLOSE_CIRCLE_FILLED, &antd_primitives::core_icons::CLOSE_CIRCLE_FILLED));
    }
}
