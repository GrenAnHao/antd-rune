//! Ant Design `Alert`, `Progress`, `ResultView`, `Skeleton`, `Spin`, and `Watermark` (`Feedback`).

pub use super::alert::{Alert, AlertType, AlertVariant, clear_alert_cache};
pub use super::progress::{
    Progress, ProgressGapPlacement, ProgressLineCap, ProgressPercentAlign, ProgressPercentType,
    ProgressStatus, ProgressType,
};
pub use super::result::{ResultStatus, ResultView};
pub use super::skeleton::{
    Skeleton, SkeletonAvatar, SkeletonButton, SkeletonImage, SkeletonInput, SkeletonNode, SkeletonShape,
};
pub use super::spin_watermark::{Spin, Watermark};
