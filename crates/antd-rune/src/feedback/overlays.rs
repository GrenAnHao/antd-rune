//! Ant Design `Modal`, `Drawer`, and `Popconfirm` (`Feedback` overlays).

pub use super::drawer::{Drawer, DrawerClosePlacement, DrawerPlacement, DrawerSize};
pub use super::modal::{Modal, ModalConfirmKind, modal_with_typed_dismiss};
pub use super::popconfirm::{Popconfirm, clear_popconfirm_cache};
