//! Ant Design `Data Entry` category (all 18 form/input components).

pub mod auto_complete;
pub mod auto_complete_parts;
pub mod cascader_tree;
pub mod choice;
pub mod color_mentions;
pub mod color_picker;
pub mod form;
pub mod form_container;
pub mod form_list;
pub mod form_rules;
pub mod form_scroll;
pub mod form_validation;
pub mod input;
pub mod input_number;
pub mod picker;
pub mod select;
pub mod slider_rate;
pub mod time_picker;
pub mod transfer_modes;
pub mod transfer_panel;
pub mod transfer_table_tree;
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
pub use form::{Form, FormItem, FormItemPart, FormLabelAlign, FormLayout, FormPart, RequiredMark};
pub use form_list::{FormList, FormListEntry, FormListRowCtx, FormListState};
pub use form_validation::{
    FormFieldSpec, FormModel, FormRule, FormRuleKind, FormRulePattern, FormScrollOptions,
    FormValue, ValidateMessages, ValidateTrigger, scroll_form_to_field, submit_form_and_scroll,
};
pub use input::{
    CountConfig, FocusCursor, Input, InputPart, InputStyleInfo, InputStyles, OtpInput,
    OtpStyleInfo, OtpStyles, PasswordInput, SearchInput, SearchStyleInfo, SearchStyles, TextArea,
    TextAreaStyleInfo, TextAreaStyles, count_graphemes, focus_edit, focus_uncontrolled_input,
    read_uncontrolled_input, truncate_graphemes, write_uncontrolled_input,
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
pub use transfer_modes::TransferPart;
pub use transfer_table_tree::{TableTransfer, TreeTransfer};
pub use transfer_upload::{
    Transfer, TransferItem, TransferState, Upload, UploadFile, UploadFilePart, UploadListType,
    UploadPart, UploadProgressConfig, UploadShowListConfig, UploadStatus,
};
pub use tree_select::{
    TreeSelectCheckedStrategy, TreeSelectLoadDataHandler, TreeSelectNodeRender, TreeSelectPart,
    TreeSelectPopupRender, TreeSelectSimpleNode, TreeSelectValuesHandler,
};

#[cfg(test)]
mod tests;
