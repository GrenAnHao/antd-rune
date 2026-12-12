//! `AntApp`: top-level wrapper mounting body + `OverlayLayer` (analogous to Ant Design `<App>`).

use rune::{Cursor, Cx, El, HelpLook, Side, el};

use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;

/// Official Ant Design platform-matched `(sans, mono)` font family stack.
///
/// Follows Ant Design `seedToken.fontFamily` (`-apple-system, BlinkMacSystemFont, 'Segoe UI', ...`):
/// on Windows, pairs `Segoe UI` with `Microsoft YaHei` (DirectWrite-matched Latin + CJK metrics);
/// on macOS/Linux, pairs `Inter` with `PingFang SC` / `Noto Sans CJK SC`.
pub const fn default_font_families() -> (&'static str, &'static str) {
    #[cfg(target_os = "windows")]
    {
        (
            "Segoe UI, Microsoft YaHei, PingFang SC, Noto Sans CJK SC, sans-serif",
            "Consolas, Cascadia Code, ui-monospace",
        )
    }
    #[cfg(not(target_os = "windows"))]
    {
        (
            "Inter, PingFang SC, Noto Sans CJK SC, Microsoft YaHei, sans-serif",
            "ui-monospace",
        )
    }
}

/// Platform-native glyph rasterization matching Chromium/Edge on each OS:
/// - Windows: `FontSmoothing::ClearType` (DirectWrite `CLEARTYPE_3x1` + Skia gamma per subpixel,
///   with automatic `DirectWrite` grayscale fallback inside transparent layers — crisp TrueType
///   hinting for `Microsoft YaHei` and `Segoe UI` at 100%/125%/150% DPI).
/// - macOS: `FontSmoothing::On` (CoreText smoothing).
/// - Linux/other: `FontSmoothing::Hinted` (FreeType light autohint).
pub const fn default_font_smoothing() -> rune::FontSmoothing {
    #[cfg(target_os = "windows")]
    {
        rune::FontSmoothing::ClearType
    }
    #[cfg(target_os = "macos")]
    {
        rune::FontSmoothing::On
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        rune::FontSmoothing::Hinted
    }
}

/// Configures Rune's window defaults (`Cx`) to match Ant Design v6's global interaction model:
/// - `:focus-visible` only focus rings (`keyboard_focus_only`) so mouse clicks never leave sticky focus borders
/// - Official Ant Design `genFocusOutline` (`3px` width, `1px` offset, `colorPrimaryBorder`)
/// - Official dark `#000000D9` spotlight Tooltip (`HelpLook`) for `.help(...)`
/// - Pointer/NotAllowed cursors and `colorText` default ink
pub fn configure_cx<S: 'static>(cx: &mut Cx<S>, theme: &AntTheme) {
    cx.foreground(theme.color_text);
    cx.keyboard_focus_only();
    cx.focus_ring(3.0, 1.0, theme.primary.border);
    cx.press_cursor(Cursor::Pointer);
    cx.disabled_cursor(Cursor::NotAllowed);
    cx.help_look(
        HelpLook::system(theme.dark)
            .fill(theme.color_bg_spotlight)
            .ink(theme.color_text_light_solid)
            .ring(0.0, rune::Color::TRANSPARENT)
            .radius(theme.border_radius)
            .padding(8.0, 6.0)
            .font(theme.font_base())
            .side(Side::Top)
            .arrow(6.0),
    );
}

/// Root application wrapper that establishes the `colorBgLayout` canvas and mounts all
/// `OverlayLayer` tiers (`popups`, `modals`, `notifications`, `messages`) above the main tree.
pub struct AntApp {
    key: String,
    body: El,
    overlays: OverlayLayer,
    fill_layout_bg: bool,
}

impl AntApp {
    pub fn new(body: El, overlays: OverlayLayer) -> Self {
        Self {
            key: "antd-app-root".into(),
            body,
            overlays,
            fill_layout_bg: true,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn transparent(mut self) -> Self {
        self.fill_layout_bg = false;
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let mut root = el()
            .key(self.key)
            .w_full()
            .h_full()
            .min_h(0.0);
        if self.fill_layout_bg {
            root = root.fill(theme.color_bg_layout);
        }
        root.child(self.body.w_full().h_full().min_h(0.0))
            .children(self.overlays.into_elements())
    }
}
