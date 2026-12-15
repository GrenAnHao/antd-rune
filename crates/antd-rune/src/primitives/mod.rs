//! Public headless interaction primitives, visual shells, fixed-topology motion primitives,
//! elevated popup frames, anti-aliased ring/arc primitives, and three-tier customization
//! contracts (`IconSource`, `Slot`, `PartModifiers`) for `antd-rune`.

pub mod drag;
pub mod field_chrome;
pub mod icon_source;
pub mod motion;
pub mod parts;
pub mod popup_frame;
pub mod popup_trigger;
pub mod rings;
pub mod selection;
pub mod slot;

pub use drag::{DragAxis, DragOutcome, DragSession};
pub use field_chrome::{FieldChrome, FieldChromePalette};
pub use icon_source::IconSource;
pub use motion::{
    DISCLOSURE_DURATION, DRAWER_ENTER_DURATION, DRAWER_EXIT_DURATION, DrawerEdge,
    DrawerTransition, EASE_IN_QUINT, EASE_OUT_QUINT, MODAL_ENTER_DURATION, MODAL_EXIT_DURATION,
    ModalTransition, MotionPrimitives, PICKER_ENTER_ROTATE_X, PICKER_ENTER_SCALE_Y_MS,
    POPUP_EXIT_DURATION, POPUP_SLIDE_DURATION, RANGE_BAR_DURATION, SLIDE_DURATION, SLIDE_EASING,
};
pub use parts::{PartModifierFn, PartModifiers};
pub use popup_frame::{PopupFrame, PopupWidthMode};
pub use popup_trigger::{
    OpenChangeFn, PopupTriggerController, PopupTriggerMode, PopupTriggerState,
};
pub use rings::{CircularArc, CircularArcCap, ConcentricRing};
pub use selection::{SelectionKeyOutcome, SelectionMode, SelectionModel};
pub use slot::Slot;
