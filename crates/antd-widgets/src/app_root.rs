//! `AntApp` re-export plus `AppFeedback` (under `feedback` feature).

pub use antd_primitives::app_root::{
    AntApp, configure_cx, default_font_families, default_font_smoothing,
};
#[cfg(feature = "feedback")]
pub use crate::feedback::{AppFeedback, AppModalDialog};
