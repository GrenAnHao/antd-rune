//! Ant Design `General` category (`Button`, `FloatButton`, `Typography`, `AntIcon`).

pub mod button;
mod button_style;
pub mod float_button;
pub mod typography;
mod typography_extra;

pub use button::{
    Button, ButtonColor, ButtonGroup, ButtonPart, ButtonShape, ButtonType, ButtonVariant,
};
pub use float_button::{
    FloatButton, FloatButtonGroup, FloatButtonPlacement, FloatButtonShape, FloatButtonType,
};
pub use typography::{Link, Paragraph, Text, TextType, Title};

#[cfg(test)]
mod tests;
