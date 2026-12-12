//! Ant Design `General` category (`Button`, `FloatButton`, `Typography`, `AntIcon`).

pub mod button;
pub mod float_button;
pub mod typography;

pub use button::{Button, ButtonColor, ButtonGroup, ButtonShape, ButtonType, ButtonVariant};
pub use float_button::{FloatButton, FloatButtonGroup, FloatButtonShape, FloatButtonType};
pub use typography::{Link, Paragraph, Text, TextType, Title};
