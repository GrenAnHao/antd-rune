//! Localized enterprise composite copy and dynamic formatters ([`ProLocale`]).
//!
//! [`ProLocale`] implements [`CustomLocale`], deriving Simplified Chinese copy when the active
//! language tag designates Simplified Chinese (`zh`, `zh-CN`, `zh_CN`, `zh-Hans`) and falling
//! back to `en-US` otherwise. Callers can resolve it lazily via
//! [`UiCtx::locale_ext::<ProLocale>()`](antd_primitives::UiCtx::locale_ext) or
//! [`ProLocaleExt::pro_locale`] and override individual fields via
//! [`AntLocale::with_ext`](antd_tokens::AntLocale::with_ext).

use std::rc::Rc;

use antd_primitives::context::UiCtx;
use antd_tokens::locale::{AntLocale, CustomLocale, is_zh_cn_tag};
use antd_tokens::theme::DensityProfile;

fn format_count_template(one: &str, many: &str, count: usize) -> String {
    let template = if count == 1 { one } else { many };
    template.replace("{count}", &count.to_string())
}

/// Localized labels, placeholders, validation messages, and actions for [`crate::SchemaForm`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaFormLocale {
    pub submit: String,
    pub reset: String,
    pub expand: String,
    pub collapse: String,
    pub required_input_template: String,
    pub required_select_template: String,
    pub invalid_value_template: String,
    pub min_length_template: String,
    pub max_length_template: String,
    pub min_number_template: String,
    pub max_number_template: String,
    pub input_placeholder_template: String,
    pub select_placeholder_template: String,
    pub empty_schema: String,
}

impl Default for SchemaFormLocale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl SchemaFormLocale {
    /// English (`en-US`) schema form copy.
    pub fn en_us() -> Self {
        Self {
            submit: "Submit".into(),
            reset: "Reset".into(),
            expand: "Expand".into(),
            collapse: "Collapse".into(),
            required_input_template: "Please enter {label}".into(),
            required_select_template: "Please select {label}".into(),
            invalid_value_template: "{label} is invalid".into(),
            min_length_template: "{label} must be at least {min} characters".into(),
            max_length_template: "{label} cannot exceed {max} characters".into(),
            min_number_template: "{label} must be at least {min}".into(),
            max_number_template: "{label} cannot exceed {max}".into(),
            input_placeholder_template: "Enter {label}".into(),
            select_placeholder_template: "Select {label}".into(),
            empty_schema: "No form fields configured".into(),
        }
    }

    /// Simplified Chinese (`zh-CN`) schema form copy.
    pub fn zh_cn() -> Self {
        Self {
            submit: "提交".into(),
            reset: "重置".into(),
            expand: "展开".into(),
            collapse: "收起".into(),
            required_input_template: "请输入{label}".into(),
            required_select_template: "请选择{label}".into(),
            invalid_value_template: "{label}格式不正确".into(),
            min_length_template: "{label}至少需要 {min} 个字符".into(),
            max_length_template: "{label}不能超过 {max} 个字符".into(),
            min_number_template: "{label}不能小于 {min}".into(),
            max_number_template: "{label}不能大于 {max}".into(),
            input_placeholder_template: "请输入{label}".into(),
            select_placeholder_template: "请选择{label}".into(),
            empty_schema: "暂无表单字段".into(),
        }
    }

    /// Formats a required text/numeric input error for `label`.
    pub fn format_required_input(&self, label: &str) -> String {
        self.required_input_template.replace("{label}", label)
    }

    /// Formats a required selection input error for `label`.
    pub fn format_required_select(&self, label: &str) -> String {
        self.required_select_template.replace("{label}", label)
    }

    /// Formats an invalid-format error for `label`.
    pub fn format_invalid_value(&self, label: &str) -> String {
        self.invalid_value_template.replace("{label}", label)
    }

    /// Formats a minimum string length error for `label` and `min`.
    pub fn format_min_length(&self, label: &str, min: usize) -> String {
        self.min_length_template
            .replace("{label}", label)
            .replace("{min}", &min.to_string())
    }

    /// Formats a maximum string length error for `label` and `max`.
    pub fn format_max_length(&self, label: &str, max: usize) -> String {
        self.max_length_template
            .replace("{label}", label)
            .replace("{max}", &max.to_string())
    }

    /// Formats a minimum numeric value error for `label` and `min`.
    pub fn format_min_number(&self, label: &str, min: f64) -> String {
        self.min_number_template
            .replace("{label}", label)
            .replace("{min}", &format!("{min}"))
    }

    /// Formats a maximum numeric value error for `label` and `max`.
    pub fn format_max_number(&self, label: &str, max: f64) -> String {
        self.max_number_template
            .replace("{label}", label)
            .replace("{max}", &format!("{max}"))
    }

    /// Formats a default input placeholder for `label`.
    pub fn format_input_placeholder(&self, label: &str) -> String {
        self.input_placeholder_template.replace("{label}", label)
    }

    /// Formats a default select placeholder for `label`.
    pub fn format_select_placeholder(&self, label: &str) -> String {
        self.select_placeholder_template.replace("{label}", label)
    }
}

/// Localized labels, tooltips, density choices, and bulk-action summaries for
/// [`crate::ProToolbar`] and [`crate::CrudToolbar`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProToolbarLocale {
    pub search_placeholder: String,
    pub search_action: String,
    pub filter_placeholder: String,
    pub all_filter_label: String,
    pub reset: String,
    pub density: String,
    pub density_standard: String,
    pub density_compact: String,
    pub density_desktop_compact: String,
    pub density_ide_dense: String,
    pub columns: String,
    pub reload: String,
    pub empty_text: String,
    pub selected_one_template: String,
    pub selected_many_template: String,
    pub clear_selection: String,
    pub bulk_delete: String,
    pub bulk_export: String,
    pub total_one_template: String,
    pub total_many_template: String,
}

impl Default for ProToolbarLocale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl ProToolbarLocale {
    /// English (`en-US`) toolbar copy.
    pub fn en_us() -> Self {
        Self {
            search_placeholder: "Search...".into(),
            search_action: "Search".into(),
            filter_placeholder: "Filter...".into(),
            all_filter_label: "All".into(),
            reset: "Reset".into(),
            density: "Density".into(),
            density_standard: "Standard".into(),
            density_compact: "Compact".into(),
            density_desktop_compact: "Desktop Compact".into(),
            density_ide_dense: "IDE Dense".into(),
            columns: "Columns".into(),
            reload: "Reload".into(),
            empty_text: "No matching items".into(),
            selected_one_template: "{count} item selected".into(),
            selected_many_template: "{count} items selected".into(),
            clear_selection: "Clear".into(),
            bulk_delete: "Delete Selected".into(),
            bulk_export: "Export Selected".into(),
            total_one_template: "{count} item".into(),
            total_many_template: "{count} items".into(),
        }
    }

    /// Simplified Chinese (`zh-CN`) toolbar copy.
    pub fn zh_cn() -> Self {
        Self {
            search_placeholder: "搜索...".into(),
            search_action: "查询".into(),
            filter_placeholder: "筛选...".into(),
            all_filter_label: "全部".into(),
            reset: "重置".into(),
            density: "密度".into(),
            density_standard: "标准".into(),
            density_compact: "紧凑".into(),
            density_desktop_compact: "桌面紧凑".into(),
            density_ide_dense: "高密度".into(),
            columns: "列设置".into(),
            reload: "刷新".into(),
            empty_text: "暂无匹配数据".into(),
            selected_one_template: "已选择 {count} 项".into(),
            selected_many_template: "已选择 {count} 项".into(),
            clear_selection: "取消选择".into(),
            bulk_delete: "批量删除".into(),
            bulk_export: "批量导出".into(),
            total_one_template: "共 {count} 条".into(),
            total_many_template: "共 {count} 条".into(),
        }
    }

    /// Returns the localized label for a [`DensityProfile`].
    pub fn density_label(&self, profile: DensityProfile) -> &str {
        match profile {
            DensityProfile::Standard => &self.density_standard,
            DensityProfile::Compact => &self.density_compact,
            DensityProfile::DesktopCompact => &self.density_desktop_compact,
            DensityProfile::IdeDense => &self.density_ide_dense,
        }
    }

    /// Formats the selected item count for the bulk action bar.
    pub fn format_selected_count(&self, count: usize) -> String {
        format_count_template(
            &self.selected_one_template,
            &self.selected_many_template,
            count,
        )
    }

    /// Formats the total item count badge.
    pub fn format_total_count(&self, count: usize) -> String {
        format_count_template(&self.total_one_template, &self.total_many_template, count)
    }
}

/// Localized modal/drawer titles and record action copy for enterprise CRUD workflows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrudModalLocale {
    pub create_title: String,
    pub edit_title: String,
    pub detail_title: String,
    pub create_action: String,
    pub edit_action: String,
    pub inspect_action: String,
    pub delete_action: String,
    pub delete_confirm_title: String,
    pub delete_confirm_desc: String,
    pub confirm: String,
    pub cancel: String,
    pub save: String,
    pub close: String,
}

impl Default for CrudModalLocale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl CrudModalLocale {
    /// English (`en-US`) CRUD modal and drawer copy.
    pub fn en_us() -> Self {
        Self {
            create_title: "Create Record".into(),
            edit_title: "Edit Record".into(),
            detail_title: "Record Details".into(),
            create_action: "New".into(),
            edit_action: "Edit".into(),
            inspect_action: "Inspect".into(),
            delete_action: "Delete".into(),
            delete_confirm_title: "Delete this record?".into(),
            delete_confirm_desc: "This action cannot be undone.".into(),
            confirm: "Confirm".into(),
            cancel: "Cancel".into(),
            save: "Save".into(),
            close: "Close".into(),
        }
    }

    /// Simplified Chinese (`zh-CN`) CRUD modal and drawer copy.
    pub fn zh_cn() -> Self {
        Self {
            create_title: "新建记录".into(),
            edit_title: "编辑记录".into(),
            detail_title: "记录详情".into(),
            create_action: "新建".into(),
            edit_action: "编辑".into(),
            inspect_action: "查看".into(),
            delete_action: "删除".into(),
            delete_confirm_title: "确认删除该记录？".into(),
            delete_confirm_desc: "删除后将无法恢复。".into(),
            confirm: "确定".into(),
            cancel: "取消".into(),
            save: "保存".into(),
            close: "关闭".into(),
        }
    }
}

/// Complete localization bundle for `antd-pro-kit` (`SchemaForm`, `ProToolbar`, `CrudToolbar`,
/// and enterprise CRUD modals/drawers).
///
/// # Example
///
/// ```rust
/// use antd_pro_kit::prelude::*;
///
/// let en_cx = UiCtx::standalone(&AntTheme::light());
/// assert_eq!(en_cx.locale_ext::<ProLocale>().form.submit, "Submit");
///
/// let zh_cx = en_cx.with_locale(AntLocale::zh_cn());
/// assert_eq!(zh_cx.locale_ext::<ProLocale>().form.submit, "提交");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProLocale {
    pub form: SchemaFormLocale,
    pub toolbar: ProToolbarLocale,
    pub crud: CrudModalLocale,
}

impl Default for ProLocale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl ProLocale {
    /// Built-in English (`en-US`) enterprise composite localization pack.
    pub fn en_us() -> Self {
        Self {
            form: SchemaFormLocale::en_us(),
            toolbar: ProToolbarLocale::en_us(),
            crud: CrudModalLocale::en_us(),
        }
    }

    /// Built-in Simplified Chinese (`zh-CN`) enterprise composite localization pack.
    pub fn zh_cn() -> Self {
        Self {
            form: SchemaFormLocale::zh_cn(),
            toolbar: ProToolbarLocale::zh_cn(),
            crud: CrudModalLocale::zh_cn(),
        }
    }
}

impl CustomLocale for ProLocale {
    fn for_locale(lang_tag: &str) -> Self {
        if is_zh_cn_tag(lang_tag) {
            Self::zh_cn()
        } else {
            Self::en_us()
        }
    }
}

/// Convenience extension trait for resolving [`ProLocale`] directly from [`UiCtx`] or [`AntLocale`].
pub trait ProLocaleExt {
    /// Resolves the active [`ProLocale`] (explicit override if registered, otherwise derived via
    /// [`ProLocale::for_locale`]).
    fn pro_locale(&self) -> Rc<ProLocale>;
}

impl ProLocaleExt for UiCtx {
    fn pro_locale(&self) -> Rc<ProLocale> {
        self.locale_ext::<ProLocale>()
    }
}

impl ProLocaleExt for AntLocale {
    fn pro_locale(&self) -> Rc<ProLocale> {
        self.ext::<ProLocale>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use antd_primitives::theme_ext::ConfigProviderCtxExt;
    use antd_tokens::theme::{AntTheme, ConfigProvider};

    #[test]
    fn default_and_builtin_packs_cover_form_toolbar_and_crud() {
        let en = ProLocale::en_us();
        let zh = ProLocale::zh_cn();
        assert_eq!(ProLocale::default(), en);

        assert_eq!(en.form.submit, "Submit");
        assert_eq!(zh.form.submit, "提交");
        assert_eq!(en.form.reset, "Reset");
        assert_eq!(zh.form.reset, "重置");
        assert_eq!(en.form.format_required_input("Name"), "Please enter Name");
        assert_eq!(zh.form.format_required_input("名称"), "请输入名称");
        assert_eq!(en.form.format_required_select("Role"), "Please select Role");
        assert_eq!(zh.form.format_required_select("角色"), "请选择角色");

        assert_eq!(en.toolbar.density_label(DensityProfile::IdeDense), "IDE Dense");
        assert_eq!(zh.toolbar.density_label(DensityProfile::IdeDense), "高密度");
        assert_eq!(en.toolbar.format_selected_count(1), "1 item selected");
        assert_eq!(en.toolbar.format_selected_count(4), "4 items selected");
        assert_eq!(zh.toolbar.format_selected_count(4), "已选择 4 项");
        assert_eq!(en.toolbar.format_total_count(1), "1 item");
        assert_eq!(en.toolbar.format_total_count(12), "12 items");
        assert_eq!(zh.toolbar.format_total_count(12), "共 12 条");

        assert_eq!(en.crud.create_title, "Create Record");
        assert_eq!(zh.crud.create_title, "新建记录");
        assert_eq!(en.crud.detail_title, "Record Details");
        assert_eq!(zh.crud.detail_title, "记录详情");
    }

    #[test]
    fn custom_locale_derivation_and_override_precedence() {
        for tag in ["zh", "zh-CN", "zh_CN", "zh-Hans"] {
            assert_eq!(ProLocale::for_locale(tag), ProLocale::zh_cn());
        }
        for tag in ["en-US", "en", "fr-FR", ""] {
            assert_eq!(ProLocale::for_locale(tag), ProLocale::en_us());
        }

        let en_cx = UiCtx::standalone(&AntTheme::light());
        let cached_a = en_cx.pro_locale();
        let cached_b = en_cx.locale_ext::<ProLocale>();
        assert!(Rc::ptr_eq(&cached_a, &cached_b));
        assert_eq!(cached_a.toolbar.reload, "Reload");

        let zh_cx = en_cx.with_locale(AntLocale::zh_cn());
        assert_eq!(zh_cx.pro_locale().toolbar.reload, "刷新");
        assert_eq!(en_cx.pro_locale().toolbar.reload, "Reload");

        let mut custom = ProLocale::zh_cn();
        custom.form.submit = "保存并提交".into();
        custom.crud.create_action = "新增工单".into();

        ConfigProvider::new()
            .locale(AntLocale::zh_cn().with_ext(custom))
            .render_ctx(&en_cx, |scoped_cx| {
                let loc = scoped_cx.pro_locale();
                assert_eq!(loc.form.submit, "保存并提交");
                assert_eq!(loc.crud.create_action, "新增工单");
                assert_eq!(loc.toolbar.reset, "重置");
            });
    }
}
