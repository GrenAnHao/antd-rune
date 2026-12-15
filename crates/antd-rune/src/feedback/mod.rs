//! Ant Design `Feedback` category (all 11 feedback components).

pub mod alert;
pub(crate) mod circular_arc;
pub mod drawer;
pub mod indicators;
pub mod modal;
pub mod notices;
pub mod overlays;
pub mod popconfirm;
pub mod progress;
pub mod result;
pub mod skeleton;
pub mod spin_watermark;

pub use alert::{Alert, AlertType, AlertVariant, clear_alert_cache};
pub use drawer::{Drawer, DrawerClosePlacement, DrawerPlacement, DrawerSize};
pub use modal::{Modal, ModalConfirmKind, modal_with_typed_dismiss};
pub use notices::{
    MessageEntry, MessageState, NoticeKind, NotificationEntry, NotificationPlacement, NotificationState,
};
pub use popconfirm::{Popconfirm, clear_popconfirm_cache};
pub use progress::{
    Progress, ProgressGapPlacement, ProgressLineCap, ProgressPercentAlign, ProgressPercentType,
    ProgressStatus, ProgressType,
};
pub use result::{ResultStatus, ResultView};
pub use skeleton::{
    Skeleton, SkeletonAvatar, SkeletonButton, SkeletonImage, SkeletonInput, SkeletonNode, SkeletonShape,
};
pub use spin_watermark::{Spin, Watermark};
