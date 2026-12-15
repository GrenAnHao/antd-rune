//! Ant Design `Data Entry` category (all 18 form/input components).

#[cfg(feature = "data-entry")]
pub mod auto_complete;
#[cfg(feature = "data-entry")]
pub mod auto_complete_parts;
#[cfg(feature = "data-entry")]
pub mod cascader_tree;
pub mod choice;
#[cfg(feature = "data-entry")]
pub mod color_mentions;
#[cfg(feature = "data-entry")]
pub mod color_picker;
#[cfg(feature = "data-entry")]
pub mod form;
#[cfg(feature = "data-entry")]
pub mod form_container;
#[cfg(feature = "data-entry")]
pub mod form_list;
#[cfg(feature = "data-entry")]
pub mod form_rules;
#[cfg(feature = "data-entry")]
pub mod form_scroll;
#[cfg(feature = "data-entry")]
pub mod form_validation;
#[cfg(feature = "data-entry")]
pub mod input;
#[cfg(feature = "data-entry")]
pub mod input_number;
#[cfg(feature = "data-entry")]
pub mod picker;
#[cfg(feature = "data-entry")]
pub mod select;
#[cfg(feature = "data-entry")]
pub mod slider_rate;
#[cfg(feature = "data-entry")]
pub mod time_picker;
#[cfg(feature = "data-entry")]
pub mod transfer_modes;
#[cfg(feature = "data-entry")]
pub mod transfer_panel;
#[cfg(all(feature = "data-entry", feature = "data-display"))]
pub mod transfer_table_tree;
#[cfg(feature = "data-entry")]
pub mod transfer_upload;
#[cfg(all(feature = "data-entry", feature = "data-display"))]
pub mod tree_select;

#[cfg(feature = "data-entry")]
pub use auto_complete_parts::{
    AutoCompleteGroup, AutoCompleteOption, AutoCompletePart, AutoCompletePopupRender,
    AutoCompleteStyleInfo, AutoCompleteStyles, PopupMatchWidth,
};
#[cfg(feature = "data-entry")]
pub use cascader_tree::{
    Cascader, CascaderCheckedStrategy, CascaderDisplayRender, CascaderExpandTrigger,
    CascaderFieldNames, CascaderLoadDataHandler, CascaderMultiPathHandler, CascaderNode,
    CascaderOptionRender, CascaderPanel, CascaderPart, CascaderPathHandler, CascaderPopupRender,
    CascaderSearchFilter, CascaderSearchHandler, CascaderSearchRender,
};
#[cfg(all(feature = "data-entry", feature = "data-display"))]
pub use cascader_tree::TreeSelect;
pub use choice::{
    Checkbox, CheckboxGroup, ChoiceOption, Radio, RadioButtonStyle, RadioGroup, RadioOptionType,
    RadioPart, Switch,
};
#[cfg(feature = "data-entry")]
pub use color_mentions::{MentionEntity, MentionOption, Mentions, MentionsPart};
#[cfg(feature = "data-entry")]
pub use color_picker::{
    ColorFormat, ColorPanelComponents, ColorPicker, ColorPickerMode, ColorPickerPart,
    ColorPickerTrigger, ColorPresetGroup, ColorPresetItem, GradientStop, format_color_text,
    format_gradient_css,
};
#[cfg(feature = "data-entry")]
pub use form::{Form, FormItem, FormItemPart, FormLabelAlign, FormLayout, FormPart, RequiredMark};
#[cfg(feature = "data-entry")]
pub use form_list::{FormList, FormListEntry, FormListRowCtx, FormListState};
#[cfg(feature = "data-entry")]
pub use form_validation::{
    FormFieldSpec, FormModel, FormRule, FormRuleKind, FormRulePattern, FormScrollOptions,
    FormValue, ValidateMessages, ValidateTrigger, scroll_form_to_field, submit_form_and_scroll,
};
#[cfg(feature = "data-entry")]
pub use input::{
    CountConfig, FocusCursor, Input, InputPart, InputStyleInfo, InputStyles, OtpInput,
    OtpStyleInfo, OtpStyles, PasswordInput, SearchInput, SearchStyleInfo, SearchStyles, TextArea,
    TextAreaStyleInfo, TextAreaStyles, count_graphemes, focus_edit, focus_uncontrolled_input,
    read_uncontrolled_input, truncate_graphemes, write_uncontrolled_input,
};
#[cfg(feature = "data-entry")]
pub use input_number::{
    InputNumber, InputNumberMode, InputNumberPart, InputNumberStepDirection,
    InputNumberStepInfo,
};
#[cfg(feature = "data-entry")]
pub use picker::{
    CalendarDate, CustomPanelContext, DatePanel, DatePicker, DatePickerPart, DatePreset,
    DisabledDateInfo, DisabledTime, PickerCellInfo, PickerMode, PickerPanelMode,
    PickerPopupStyles, PickerStyleInfo, PickerStyles, RangePart, RangePicker, RangePreset,
    ShowTimeConfig, TimePicker, TimeValue, push_external_panel,
};
#[cfg(feature = "data-entry")]
pub use select::{
    AutoComplete, MaxTagCount, Select, SelectFilterFn, SelectFilterSortFn, SelectLabelRender,
    SelectLabeledHandler, SelectLabeledValue, SelectMaxTagPlaceholder, SelectMode, SelectOption,
    SelectOptionRender, SelectPart, SelectPopupRender, SelectTagProps, SelectTagRender,
    SelectTokenizerFn, SelectValuesHandler,
};
#[cfg(feature = "data-entry")]
pub use slider_rate::{Rate, RatePart, Slider, SliderPart};
#[cfg(feature = "data-entry")]
pub use time_picker::{TimePickerPart, TimeRangePicker};
#[cfg(feature = "data-entry")]
pub use transfer_modes::TransferPart;
#[cfg(all(feature = "data-entry", feature = "data-display"))]
pub use transfer_table_tree::{TableTransfer, TreeTransfer};
#[cfg(feature = "data-entry")]
pub use transfer_upload::{
    Transfer, TransferItem, TransferState, Upload, UploadFile, UploadFilePart, UploadListType,
    UploadPart, UploadProgressConfig, UploadShowListConfig, UploadStatus,
};
#[cfg(all(feature = "data-entry", feature = "data-display"))]
pub use tree_select::{
    TreeSelectCheckedStrategy, TreeSelectLoadDataHandler, TreeSelectNodeRender, TreeSelectPart,
    TreeSelectPopupRender, TreeSelectSimpleNode, TreeSelectValuesHandler,
};

#[cfg(all(test, feature = "data-entry"))]
mod tests;
