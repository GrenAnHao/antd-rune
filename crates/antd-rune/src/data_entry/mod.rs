//! Ant Design `Data Entry` category (all 18 form/input components).

pub mod auto_complete;
pub mod auto_complete_parts;
pub mod cascader_tree;
pub mod choice;
pub mod color_mentions;
pub mod color_picker;
pub mod form;
pub mod input;
pub mod input_number;
pub mod picker;
pub mod select;
pub mod slider_rate;
pub mod time_picker;
pub mod transfer_upload;
pub mod tree_select;

pub use auto_complete_parts::{
    AutoCompleteGroup, AutoCompleteOption, AutoCompleteStyleInfo, AutoCompleteStyles,
    PopupMatchWidth,
};
pub use cascader_tree::{Cascader, CascaderNode, TreeSelect};
pub use choice::{Checkbox, CheckboxGroup, ChoiceOption, Radio, RadioButtonStyle, RadioGroup, RadioOptionType, Switch};
pub use color_mentions::Mentions;
pub use color_picker::{ColorFormat, ColorPicker};
pub use form::{Form, FormItem, FormLayout};
pub use input::{
    CountConfig, FocusCursor, Input, InputPart, InputStyleInfo, InputStyles, OtpInput,
    OtpStyleInfo, OtpStyles, PasswordInput, SearchInput, SearchStyleInfo, SearchStyles, TextArea,
    TextAreaStyleInfo, TextAreaStyles, count_graphemes, focus_edit, focus_uncontrolled_input,
    truncate_graphemes,
};
pub use input_number::InputNumber;
pub use picker::{
    CalendarDate, CustomPanelContext, DatePanel, DatePicker, DatePreset, DisabledDateInfo,
    DisabledTime, PickerCellInfo, PickerMode, PickerPanelMode, PickerPopupStyles,
    PickerStyleInfo, PickerStyles, RangePart, RangePicker, RangePreset, ShowTimeConfig,
    TimePicker, TimeValue, push_external_panel,
};
pub use select::{AutoComplete, Select, SelectMode, SelectOption};
pub use slider_rate::{Rate, Slider};
pub use transfer_upload::{Transfer, TransferItem, TransferState, Upload, UploadFile, UploadStatus};

#[cfg(test)]
mod tests;
