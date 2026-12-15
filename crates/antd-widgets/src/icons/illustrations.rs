//! Official Ant Design SVG brand logo and `Empty` / `Result` illustrations.
//!
//! All SVGs in `assets/svg/` are extracted directly from `.ref/ant-design` via `tools/sync_antd_assets.py`.

use rune::Icon;

/// Official multi-color Ant Design brand mark SVG (`KDpgvguMpGfqaHPjicRK.svg`).
pub static ANT_LOGO: Icon = Icon::svg("antd-official-logo", include_str!("../../assets/svg/ant-logo.svg"));

/// Official `Empty.PRESENTED_IMAGE_DEFAULT` SVG (Light theme).
pub static EMPTY_DEFAULT_LIGHT: Icon = Icon::svg(
    "antd-empty-default-light",
    include_str!("../../assets/svg/empty-default-light.svg"),
);

/// Official `Empty.PRESENTED_IMAGE_DEFAULT` SVG (Dark theme).
pub static EMPTY_DEFAULT_DARK: Icon = Icon::svg(
    "antd-empty-default-dark",
    include_str!("../../assets/svg/empty-default-dark.svg"),
);

/// Official `Empty.PRESENTED_IMAGE_SIMPLE` SVG (Light theme).
pub static EMPTY_SIMPLE_LIGHT: Icon = Icon::svg(
    "antd-empty-simple-light",
    include_str!("../../assets/svg/empty-simple-light.svg"),
);

/// Official `Empty.PRESENTED_IMAGE_SIMPLE` SVG (Dark theme).
pub static EMPTY_SIMPLE_DARK: Icon = Icon::svg(
    "antd-empty-simple-dark",
    include_str!("../../assets/svg/empty-simple-dark.svg"),
);

/// Official `Result` 403 Unauthorized illustration (`components/result/unauthorized.tsx`).
pub static RESULT_403: Icon = Icon::svg("antd-result-403", include_str!("../../assets/svg/result-403.svg"));

/// Official `Result` 404 Not Found illustration (`components/result/noFound.tsx`).
pub static RESULT_404: Icon = Icon::svg("antd-result-404", include_str!("../../assets/svg/result-404.svg"));

/// Official `Result` 500 Server Error illustration (`components/result/serverError.tsx`).
pub static RESULT_500: Icon = Icon::svg("antd-result-500", include_str!("../../assets/svg/result-500.svg"));

/// Selects the Light or Dark official `Empty` default illustration.
pub fn empty_default(dark: bool) -> &'static Icon {
    if dark { &EMPTY_DEFAULT_DARK } else { &EMPTY_DEFAULT_LIGHT }
}

/// Selects the Light or Dark official `Empty` simple illustration.
pub fn empty_simple(dark: bool) -> &'static Icon {
    if dark { &EMPTY_SIMPLE_DARK } else { &EMPTY_SIMPLE_LIGHT }
}
