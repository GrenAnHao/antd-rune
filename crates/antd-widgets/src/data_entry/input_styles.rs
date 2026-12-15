//! Semantic `styles` / `styles_fn` structs and info snapshots for `Input`, `PasswordInput`,
//! `TextArea`, `SearchInput`, and `OtpInput` (matching Ant Design v6 `style-class.tsx`).

use rune::Color;

use crate::types::{ComponentSize, ValidateStatus, Variant};

/// Semantic part identifiers for [`crate::Input`] customization via [`crate::primitives::PartModifiers`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputPart {
    Root,
    Frame,
    Prefix,
    Suffix,
    ClearButton,
    Count,
}

/// Snapshot of state passed into `Input::styles_fn` / `PasswordInput::styles_fn`.
#[derive(Clone, Copy, Debug)]
pub struct InputStyleInfo {
    pub size: ComponentSize,
    pub variant: Variant,
    pub status: Option<ValidateStatus>,
    pub disabled: bool,
    pub focused: bool,
}

/// Semantic style overrides for `Input` and `PasswordInput` (Ant Design v6 `styles`).
#[derive(Clone, Default)]
pub struct InputStyles {
    pub root_border_color: Option<Color>,
    pub root_bg: Option<Color>,
    pub root_radius: Option<f32>,
    pub root_border_width: Option<f32>,
    pub input_color: Option<Color>,
    pub prefix_color: Option<Color>,
    pub suffix_color: Option<Color>,
    pub count_color: Option<Color>,
    pub clear_color: Option<Color>,
}

impl InputStyles {
    pub fn root_border_color(mut self, c: Color) -> Self { self.root_border_color = Some(c); self }
    pub fn root_bg(mut self, c: Color) -> Self { self.root_bg = Some(c); self }
    pub fn root_radius(mut self, r: f32) -> Self { self.root_radius = Some(r); self }
    pub fn root_border_width(mut self, w: f32) -> Self { self.root_border_width = Some(w); self }
    pub fn input_color(mut self, c: Color) -> Self { self.input_color = Some(c); self }
    pub fn prefix_color(mut self, c: Color) -> Self { self.prefix_color = Some(c); self }
    pub fn suffix_color(mut self, c: Color) -> Self { self.suffix_color = Some(c); self }
    pub fn count_color(mut self, c: Color) -> Self { self.count_color = Some(c); self }
    pub fn clear_color(mut self, c: Color) -> Self { self.clear_color = Some(c); self }
}

/// Snapshot of state passed into `TextArea::styles_fn`.
#[derive(Clone, Copy, Debug)]
pub struct TextAreaStyleInfo {
    pub size: ComponentSize,
    pub variant: Variant,
    pub status: Option<ValidateStatus>,
    pub disabled: bool,
    pub focused: bool,
    pub show_count: bool,
}

/// Semantic style overrides for `TextArea`.
#[derive(Clone, Default)]
pub struct TextAreaStyles {
    pub root_border_color: Option<Color>,
    pub root_bg: Option<Color>,
    pub root_border_width: Option<f32>,
    pub textarea_color: Option<Color>,
    pub resizable: Option<bool>,
    pub count_color: Option<Color>,
}

impl TextAreaStyles {
    pub fn root_border_color(mut self, c: Color) -> Self { self.root_border_color = Some(c); self }
    pub fn root_bg(mut self, c: Color) -> Self { self.root_bg = Some(c); self }
    pub fn root_border_width(mut self, w: f32) -> Self { self.root_border_width = Some(w); self }
    pub fn textarea_color(mut self, c: Color) -> Self { self.textarea_color = Some(c); self }
    pub fn resizable(mut self, can_resize: bool) -> Self { self.resizable = Some(can_resize); self }
    pub fn count_color(mut self, c: Color) -> Self { self.count_color = Some(c); self }
}

/// Snapshot of state passed into `SearchInput::styles_fn`.
#[derive(Clone, Copy, Debug)]
pub struct SearchStyleInfo {
    pub size: ComponentSize,
    pub variant: Variant,
    pub status: Option<ValidateStatus>,
    pub disabled: bool,
    pub focused: bool,
    pub loading: bool,
}

/// Semantic style overrides for `SearchInput`.
#[derive(Clone, Default)]
pub struct SearchStyles {
    pub root_border_width: Option<f32>,
    pub root_color: Option<Color>,
    pub input_color: Option<Color>,
    pub input_border_color: Option<Color>,
    pub prefix_color: Option<Color>,
    pub suffix_color: Option<Color>,
    pub count_color: Option<Color>,
    pub button_color: Option<Color>,
    pub button_border_color: Option<Color>,
    pub button_icon_color: Option<Color>,
}

impl SearchStyles {
    pub fn root_border_width(mut self, w: f32) -> Self { self.root_border_width = Some(w); self }
    pub fn root_color(mut self, c: Color) -> Self { self.root_color = Some(c); self }
    pub fn input_color(mut self, c: Color) -> Self { self.input_color = Some(c); self }
    pub fn input_border_color(mut self, c: Color) -> Self { self.input_border_color = Some(c); self }
    pub fn prefix_color(mut self, c: Color) -> Self { self.prefix_color = Some(c); self }
    pub fn suffix_color(mut self, c: Color) -> Self { self.suffix_color = Some(c); self }
    pub fn count_color(mut self, c: Color) -> Self { self.count_color = Some(c); self }
    pub fn button_color(mut self, c: Color) -> Self { self.button_color = Some(c); self }
    pub fn button_border_color(mut self, c: Color) -> Self { self.button_border_color = Some(c); self }
    pub fn button_icon_color(mut self, c: Color) -> Self { self.button_icon_color = Some(c); self }
}

/// Snapshot of state passed into `OtpInput::styles_fn`.
#[derive(Clone, Copy, Debug)]
pub struct OtpStyleInfo {
    pub size: ComponentSize,
    pub variant: Variant,
    pub status: Option<ValidateStatus>,
    pub disabled: bool,
}

/// Semantic style overrides for `OtpInput`.
#[derive(Clone, Default)]
pub struct OtpStyles {
    pub root_border_width: Option<f32>,
    pub input_border_color: Option<Color>,
    pub input_width: Option<f32>,
    pub input_color: Option<Color>,
    pub separator_color: Option<Color>,
}

impl OtpStyles {
    pub fn root_border_width(mut self, w: f32) -> Self { self.root_border_width = Some(w); self }
    pub fn input_border_color(mut self, c: Color) -> Self { self.input_border_color = Some(c); self }
    pub fn input_width(mut self, w: f32) -> Self { self.input_width = Some(w); self }
    pub fn input_color(mut self, c: Color) -> Self { self.input_color = Some(c); self }
    pub fn separator_color(mut self, c: Color) -> Self { self.separator_color = Some(c); self }
}
