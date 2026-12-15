//! Public visual shells, fixed-topology motion primitives, elevated popup frames, and
//! anti-aliased ring/arc primitives for `antd-rune` components and custom extensions.

pub mod field_chrome;
pub mod motion;
pub mod popup_frame;
pub mod rings;

pub use field_chrome::{FieldChrome, FieldChromePalette};
pub use motion::{
    DISCLOSURE_DURATION, DRAWER_ENTER_DURATION, DRAWER_EXIT_DURATION, DrawerEdge,
    DrawerTransition, EASE_IN_QUINT, EASE_OUT_QUINT, MODAL_ENTER_DURATION, MODAL_EXIT_DURATION,
    ModalTransition, MotionPrimitives, PICKER_ENTER_ROTATE_X, PICKER_ENTER_SCALE_Y_MS,
    POPUP_EXIT_DURATION, POPUP_SLIDE_DURATION, RANGE_BAR_DURATION, SLIDE_DURATION, SLIDE_EASING,
};
pub use popup_frame::{
    OpenChangeFn, PopupFrame, PopupTriggerController, PopupTriggerMode, PopupTriggerState,
    PopupWidthMode,
};
pub use rings::{CircularArc, CircularArcCap, ConcentricRing};
