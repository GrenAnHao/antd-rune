//! `AntApp` re-export plus `AppFeedback` (typed equivalent of `App.useApp()` bundling
//! `message`, `notification`, and `modal`).

pub use antd_primitives::app_root::{
    AntApp, configure_cx, default_font_families, default_font_smoothing,
};
use rune::{Tx, text};

use crate::context::UiCtx;
use crate::feedback::{
    MessageState, Modal, ModalConfirmKind, NoticeKind, NotificationPlacement, NotificationState,
};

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::AntLocale;
    use crate::theme::AntTheme;
    use rune::{Cx, El, Env, Runtime, el};

    #[test]
    fn app_feedback_modal_action_labels_follow_lazy_locale() {
        fn noop_dismiss(_: &mut (AppFeedback, AntLocale), _: u64) {}
        fn noop_close(_: &mut (AppFeedback, AntLocale), _: &mut Tx) {}
        fn fb_texts(fb: AppFeedback, locale: AntLocale) -> Vec<String> {
            fn view(st: &(AppFeedback, AntLocale), _: &mut Cx<(AppFeedback, AntLocale)>) -> El {
                let cx = UiCtx::standalone_with(&AntTheme::light(), &st.1);
                st.0.render(&cx, noop_dismiss, noop_dismiss, noop_close);
                AntApp::new(el().size(400.0, 300.0)).build(&cx)
            }
            let mut rt = Runtime::new((fb, locale), view, (800.0, 600.0), Env::new(true, 1.0));
            rt.frame(0.0);
            rt.elements().into_iter().filter_map(|e| e.text).collect()
        }

        let mut confirm_fb = AppFeedback::new();
        confirm_fb.open_modal(ModalConfirmKind::Confirm, "Confirm", "Proceed?");
        let en = fb_texts(confirm_fb.clone(), AntLocale::en_us());
        assert!(en.iter().any(|t| t == "OK") && en.iter().any(|t| t == "Cancel"));
        let zh = fb_texts(confirm_fb, AntLocale::zh_cn());
        // `Button` applies Ant Design's 2-Han-char `autoInsertSpace` rule ("确定" -> "确 定").
        assert!(zh.iter().any(|t| t == "确 定") && zh.iter().any(|t| t == "取 消"));

        let mut warn_fb = AppFeedback::new();
        warn_fb.open_modal(ModalConfirmKind::Warning, "Notice", "Watch out");
        assert!(fb_texts(warn_fb, AntLocale::zh_cn()).iter().any(|t| t == "知道了"));

        let mut fb_custom = AppFeedback::new();
        fb_custom.open_modal_with_labels(
            ModalConfirmKind::Warning,
            "Notice",
            "Custom label",
            Some("Got it".into()),
            None,
        );
        assert!(fb_texts(fb_custom, AntLocale::zh_cn()).iter().any(|t| t == "Got it"));
    }
}
