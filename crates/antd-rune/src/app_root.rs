//! `AntApp`: top-level wrapper mounting body + `OverlayLayer` (analogous to Ant Design `<App>`),
//! plus `AppFeedback` (typed equivalent of `App.useApp()` bundling `message`, `notification`, and `modal`).

use rune::{Cursor, Cx, El, HelpLook, Side, Tx, el, text};

use crate::feedback::{
    MessageState, Modal, ModalConfirmKind, NoticeKind, NotificationPlacement, NotificationState,
};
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
            "Segoe UI, Microsoft YaHei, PingFang SC, Noto Sans CJK SC, Segoe UI Emoji, Segoe UI Symbol, sans-serif",
            "Consolas, Cascadia Code, ui-monospace",
        )
    }
    #[cfg(not(target_os = "windows"))]
    {
        (
            "Inter, PingFang SC, Noto Sans CJK SC, Microsoft YaHei, Apple Color Emoji, Noto Color Emoji, sans-serif",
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
            .arrow(6.0)
            .delay(0.1)
            .skip_delay(0.15)
            .fade(
                if theme.motion { 0.1 } else { 0.0 },
                if theme.motion { 0.1 } else { 0.0 },
                0.92,
            )
            .on_focus(true),
    );
}

/// Declarative modal request managed by `AppFeedback` (analogous to `App.useApp().modal.warning(...)`).
#[derive(Clone, Debug)]
pub struct AppModalDialog {
    pub kind: ModalConfirmKind,
    pub title: String,
    pub content: String,
    pub ok_text: String,
    pub ok_danger: bool,
}

/// Unified app-level feedback controller mirroring Ant Design `App.useApp()` (`message`, `notification`, `modal`)
/// with `<App message={{ maxCount }} notification={{ placement }}>` config support.
#[derive(Clone, Debug, Default)]
pub struct AppFeedback {
    pub message: MessageState,
    pub notification: NotificationState,
    pub active_modal: Option<AppModalDialog>,
}

impl AppFeedback {
    pub fn new() -> Self {
        Self::default()
    }

    /// Configures `<App message={{ maxCount }}>` limit.
    pub fn with_message_max_count(mut self, max_count: usize) -> Self {
        self.message.set_max_count(max_count);
        self
    }

    /// Configures `<App notification={{ placement }}>` default placement.
    pub fn with_notification_placement(mut self, placement: NotificationPlacement) -> Self {
        self.notification.set_default_placement(placement);
        self
    }

    pub fn message_timed(&mut self, kind: NoticeKind, content: impl Into<String>, tx: &mut Tx) {
        self.message.push_timed(kind, content, tx);
    }

    pub fn notify_timed(
        &mut self,
        kind: NoticeKind,
        title: impl Into<String>,
        description: impl Into<String>,
        tx: &mut Tx,
    ) {
        self.notification.open_timed(kind, title, description, tx);
    }

    pub fn open_modal(
        &mut self,
        kind: ModalConfirmKind,
        title: impl Into<String>,
        content: impl Into<String>,
    ) {
        self.active_modal = Some(AppModalDialog {
            kind,
            title: title.into(),
            content: content.into(),
            ok_text: "OK".into(),
            ok_danger: kind == ModalConfirmKind::Error,
        });
    }

    pub fn close_modal(&mut self) {
        self.active_modal = None;
    }

    /// Advances both `message` and `notification` expiry timers from `AppSpec::poll`.
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        self.message.tick(now, tx) | self.notification.tick(now, tx)
    }

    /// Renders active `message`, `notification`, and `modal` overlays into `OverlayLayer`.
    pub fn render<S: 'static>(
        &self,
        theme: &AntTheme,
        layer: &mut OverlayLayer,
        on_dismiss_msg: fn(&mut S, u64),
        on_dismiss_notif: fn(&mut S, u64),
        on_close_modal: fn(&mut S, &mut Tx),
    ) {
        self.message.render(theme, layer, on_dismiss_msg);
        self.notification.render(theme, layer, on_dismiss_notif);
        if let Some(ref dlg) = self.active_modal {
            Modal::method(
                dlg.kind,
                "antd-app-modal",
                true,
                dlg.title.clone(),
                text(dlg.content.clone())
                    .font(theme.font_base())
                    .color(theme.color_text_secondary)
                    .wrap(),
            )
            .ok_text(dlg.ok_text.clone())
            .ok_danger(dlg.ok_danger)
            .on_ok(on_close_modal)
            .on_cancel(on_close_modal)
            .build(theme, layer);
        }
    }
}

/// Root application wrapper that establishes the `colorBgLayout` canvas and mounts all
/// `OverlayLayer` tiers (`popups`, `modals`, `notifications`, `messages`) above the main tree.
///
/// Body elements default to Ant Design's instant mount/unmount policy (`.instant_changes()`)
/// while preserving smooth color/hover transitions, loops, `OverlayLayer` popup/modal transitions,
/// and components that opt into motion via `.animated_changes()`.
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
        root.child(self.body.w_full().h_full().min_h(0.0).instant_changes())
            .children(self.overlays.into_elements())
    }
}
