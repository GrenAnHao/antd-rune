//! Ant Design `Feedback` category (all 11 feedback components).

pub mod alert;
pub mod app_feedback;
pub use antd_primitives::circular_arc;
pub mod drawer;
pub mod indicators;
pub mod message;
pub mod modal;
pub mod modal_queue;
pub mod notices;
pub mod notification;
pub mod overlays;
pub mod popconfirm;
pub mod progress;
pub mod result;
pub mod skeleton;
pub mod spin;
pub mod spin_watermark;
pub mod watermark;

pub use alert::{Alert, AlertErrorBoundary, AlertPart, AlertType, AlertVariant};
pub use app_feedback::{AppFeedback, AppModalDialog};
pub use drawer::{Drawer, DrawerClosePlacement, DrawerPart, DrawerPlacement, DrawerSize};
pub use message::{
    MessageEntry, MessagePart, MessageStackConfig, MessageState, MessageStyle, NoticeKind,
};
pub use modal::{Modal, ModalConfirmKind, ModalMaskStyle, ModalPart, modal_with_typed_dismiss};
pub use modal_queue::{ModalConfirmInstance, ModalConfirmQueue};
pub use notification::{
    NotificationEntry, NotificationPart, NotificationPlacement, NotificationSpec,
    NotificationStackConfig, NotificationState,
};
pub use popconfirm::{Popconfirm, PopconfirmPart};
pub use progress::{
    Progress, ProgressGapPlacement, ProgressLineCap, ProgressPart, ProgressPercentAlign,
    ProgressPercentType, ProgressStatus, ProgressType,
};
pub use result::{ResultPart, ResultStatus, ResultView};
pub use skeleton::{
    Skeleton, SkeletonAvatar, SkeletonButton, SkeletonImage, SkeletonInput, SkeletonNode,
    SkeletonPart, SkeletonShape,
};
pub use spin::{Spin, SpinPart};
pub use watermark::{Watermark, WatermarkPart, WatermarkSpec};
