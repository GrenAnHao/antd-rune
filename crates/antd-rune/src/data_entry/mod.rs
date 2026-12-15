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
    AutoCompleteGroup, AutoCompleteOption, AutoCompletePart, AutoCompletePopupRender,
    AutoCompleteStyleInfo, AutoCompleteStyles, PopupMatchWidth,
};
pub use cascader_tree::{
    Cascader, CascaderCheckedStrategy, CascaderDisplayRender, CascaderExpandTrigger,
    CascaderFieldNames, CascaderLoadDataHandler, CascaderMultiPathHandler, CascaderNode,
    CascaderOptionRender, CascaderPanel, CascaderPart, CascaderPathHandler, CascaderPopupRender,
    CascaderSearchFilter, CascaderSearchHandler, CascaderSearchRender, TreeSelect,
};
pub use choice::{
    Checkbox, CheckboxGroup, ChoiceOption, Radio, RadioButtonStyle, RadioGroup, RadioOptionType,
    RadioPart, Switch,
};
pub use color_mentions::{MentionEntity, MentionOption, Mentions, MentionsPart};
pub use color_picker::{
    ColorFormat, ColorPanelComponents, ColorPicker, ColorPickerMode, ColorPickerPart,
    ColorPickerTrigger, ColorPresetGroup, ColorPresetItem, GradientStop, format_color_text,
    format_gradient_css,
};
pub use form::{Form, FormItem, FormLayout};
pub use input::{
    CountConfig, FocusCursor, Input, InputPart, InputStyleInfo, InputStyles, OtpInput,
    OtpStyleInfo, OtpStyles, PasswordInput, SearchInput, SearchStyleInfo, SearchStyles, TextArea,
    TextAreaStyleInfo, TextAreaStyles, count_graphemes, focus_edit, focus_uncontrolled_input,
    truncate_graphemes,
};
pub use input_number::{
    InputNumber, InputNumberMode, InputNumberPart, InputNumberStepDirection,
    InputNumberStepInfo,
};
pub use picker::{
    CalendarDate, CustomPanelContext, DatePanel, DatePicker, DatePickerPart, DatePreset,
    DisabledDateInfo, DisabledTime, PickerCellInfo, PickerMode, PickerPanelMode,
    PickerPopupStyles, PickerStyleInfo, PickerStyles, RangePart, RangePicker, RangePreset,
    ShowTimeConfig, TimePicker, TimeValue, push_external_panel,
};
pub use select::{
    AutoComplete, MaxTagCount, Select, SelectFilterFn, SelectFilterSortFn, SelectLabelRender,
    SelectLabeledHandler, SelectLabeledValue, SelectMaxTagPlaceholder, SelectMode, SelectOption,
    SelectOptionRender, SelectPart, SelectPopupRender, SelectTagProps, SelectTagRender,
    SelectTokenizerFn, SelectValuesHandler,
};
pub use slider_rate::{Rate, RatePart, Slider, SliderPart};
pub use time_picker::{TimePickerPart, TimeRangePicker};
pub use transfer_upload::{Transfer, TransferItem, TransferState, Upload, UploadFile, UploadStatus};
pub use tree_select::{
    TreeSelectCheckedStrategy, TreeSelectLoadDataHandler, TreeSelectNodeRender, TreeSelectPart,
    TreeSelectPopupRender, TreeSelectSimpleNode, TreeSelectValuesHandler,
};

#[cfg(test)]
mod tests;
