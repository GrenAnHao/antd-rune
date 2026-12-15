//! `AntApp`: top-level wrapper mounting body + `UiCtx` 4-tier overlays (analogous to Ant Design `<App>`),
//! plus `AppFeedback` (typed equivalent of `App.useApp()` bundling `message`, `notification`, and `modal`).

use rune::{Cursor, Cx, El, HelpLook, Side, Tx, el, text};

use crate::context::UiCtx;
use crate::feedback::{
    MessageState, Modal, ModalConfirmKind, NoticeKind, NotificationPlacement, NotificationState,
};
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
    pub ok_text: Option<String>,
    pub cancel_text: Option<String>,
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
        self.open_modal_with_labels(kind, title, content, None, None);
    }

    /// Opens an app modal with optional explicit OK/Cancel button copy overriding `cx.locale()`.
    pub fn open_modal_with_labels(
        &mut self,
        kind: ModalConfirmKind,
        title: impl Into<String>,
        content: impl Into<String>,
        ok_text: Option<String>,
        cancel_text: Option<String>,
    ) {
        self.active_modal = Some(AppModalDialog {
            kind,
            title: title.into(),
            content: content.into(),
            ok_text,
            cancel_text,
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

    /// Renders active `message`, `notification`, and `modal` overlays into `cx`'s overlay collector,
    /// resolving default modal action labels lazily from `cx.locale()`.
    pub fn render<S: 'static>(
        &self,
        cx: &UiCtx,
        on_dismiss_msg: fn(&mut S, u64),
        on_dismiss_notif: fn(&mut S, u64),
        on_close_modal: fn(&mut S, &mut Tx),
    ) {
        self.message.render(cx, on_dismiss_msg);
        self.notification.render(cx, on_dismiss_notif);
        if let Some(ref dlg) = self.active_modal {
            let theme = cx.theme();
            let locale = cx.locale();
            let default_ok = if dlg.kind == ModalConfirmKind::Confirm {
                locale.modal.ok_text.as_str()
            } else {
                locale.modal.just_ok_text.as_str()
            };
            let ok_label = dlg.ok_text.as_deref().unwrap_or(default_ok);
            let cancel_label = dlg
                .cancel_text
                .as_deref()
                .unwrap_or(locale.modal.cancel_text.as_str());
            let _ = Modal::method(
                dlg.kind,
                "antd-app-modal",
                true,
                dlg.title.clone(),
                text(dlg.content.clone())
                    .font(theme.font_base())
                    .color(theme.color_text_secondary)
                    .wrap(),
            )
            .ok_text(ok_label)
            .cancel_text(cancel_label)
            .ok_danger(dlg.ok_danger)
            .on_ok(on_close_modal)
            .on_cancel(on_close_modal)
            .build(cx);
        }
    }
}

/// Root application wrapper that establishes the `colorBgLayout` canvas and mounts all
/// `UiCtx` overlay tiers (`popups`, `modals`, `notifications`, `messages`) above the main tree.
///
/// Body elements default to Ant Design's instant mount/unmount policy (`.instant_changes()`)
/// while preserving smooth color/hover transitions, loops, overlay popup/modal transitions,
/// and components that opt into motion via `.animated_changes()`.
pub struct AntApp {
    key: String,
    body: El,
    fill_layout_bg: bool,
}

impl AntApp {
    /// Creates an [`AntApp`] wrapping `body`, draining collected overlays from [`UiCtx`] in
    /// [`Self::build`].
    pub fn new(body: El) -> Self {
        Self {
            key: "antd-app-root".into(),
            body,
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

    /// Builds the root element from `&UiCtx`, draining its 4-tier overlay collector in
    /// `popups -> modals -> notifications -> messages` order and advancing `cx.finish_frame()`.
    pub fn build(self, cx: &UiCtx) -> El {
        let overlays = cx.drain_overlays();
        let mut root = el()
            .key(self.key)
            .w_full()
            .h_full()
            .min_h(0.0);
        if self.fill_layout_bg {
            root = root.fill(cx.theme().color_bg_layout);
        }
        let built = root
            .child(self.body.w_full().h_full().min_h(0.0).instant_changes())
            .children(overlays.into_elements());
        let _ = cx.finish_frame();
        built
    }
}
