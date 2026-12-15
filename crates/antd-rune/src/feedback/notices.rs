//! Backwards-compatible facade re-exporting [`super::message`] and [`super::notification`].

pub use super::message::{
    MessageEntry, MessagePart, MessageStackConfig, MessageState, MessageStyle, NoticeKind,
};
pub use super::notification::{
    NotificationEntry, NotificationPart, NotificationPlacement, NotificationSpec,
    NotificationStackConfig, NotificationState,
};
