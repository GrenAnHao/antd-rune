//! Ant Design v6 component internationalization (`AntLocale`, built-in `en-US` / `zh-CN` packs,
//! and extensible [`CustomLocale`] / [`LocaleExtensions`] registry).

pub mod en_us;
pub mod ext;
pub mod zh_cn;

use std::rc::Rc;

pub use ext::{CustomLocale, LocaleExtensions, is_zh_cn_tag};

/// Shared action and status copy across components.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommonLocale {
    pub ok: String,
    pub cancel: String,
    pub yes: String,
    pub no: String,
    pub confirm: String,
    pub close: String,
    pub reset: String,
    pub clear: String,
    pub search: String,
    pub select_all: String,
    pub loading: String,
    pub more: String,
}

impl Default for CommonLocale {
    fn default() -> Self {
        en_us::en_us().common
    }
}

/// Default copy for `Empty`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmptyLocale {
    pub description: String,
}

impl Default for EmptyLocale {
    fn default() -> Self {
        en_us::en_us().empty
    }
}

/// Default copy for `Select` (also reused by `Cascader` / `TreeSelect`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectLocale {
    pub placeholder: String,
    pub not_found: String,
    pub search_placeholder: String,
}

impl Default for SelectLocale {
    fn default() -> Self {
        en_us::en_us().select
    }
}

/// Default copy for `Modal`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModalLocale {
    pub ok_text: String,
    pub cancel_text: String,
    pub just_ok_text: String,
    pub close_aria_label: String,
}

impl Default for ModalLocale {
    fn default() -> Self {
        en_us::en_us().modal
    }
}

/// Default copy for `Drawer`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerLocale {
    pub close_aria_label: String,
}

impl Default for DrawerLocale {
    fn default() -> Self {
        en_us::en_us().drawer
    }
}

/// Default copy for `Popconfirm`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopconfirmLocale {
    pub ok_text: String,
    pub cancel_text: String,
}

impl Default for PopconfirmLocale {
    fn default() -> Self {
        en_us::en_us().popconfirm
    }
}

/// Default copy and count/range formatters for `Pagination`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaginationLocale {
    pub items_per_page: String,
    pub jump_to: String,
    pub jump_to_confirm: String,
    pub page: String,
    pub page_size: String,
    pub prev_page: String,
    pub next_page: String,
    pub prev_5: String,
    pub next_5: String,
    pub prev_3: String,
    pub next_3: String,
    pub total_template: String,
    pub total_range_template: String,
}

impl Default for PaginationLocale {
    fn default() -> Self {
        en_us::en_us().pagination
    }
}

impl PaginationLocale {
    /// Formats a `pageSize` option label (e.g., `"10 / page"` or `"10 条/页"`).
    pub fn format_items_per_page(&self, page_size: usize) -> String {
        format!("{page_size} {}", self.items_per_page)
    }

    /// Formats an accessible page button label (e.g., `"Page 3"` or `"页 3"`).
    pub fn format_page(&self, page: usize) -> String {
        format!("{} {page}", self.page)
    }

    /// Formats total item count using `total_template` (replacing `{total}`).
    pub fn format_total(&self, total: usize) -> String {
        self.total_template.replace("{total}", &total.to_string())
    }

    /// Formats active range and total count using `total_range_template`
    /// (replacing `{start}`, `{end}`, and `{total}`).
    pub fn format_total_range(&self, start: usize, end: usize, total: usize) -> String {
        self.total_range_template
            .replace("{start}", &start.to_string())
            .replace("{end}", &end.to_string())
            .replace("{total}", &total.to_string())
    }

    /// Formats `show_total(total, (range_start, range_end))` matching Ant Design's callback signature.
    pub fn format_total_range_pair(&self, total: usize, range: (usize, usize)) -> String {
        self.format_total_range(range.0, range.1, total)
    }
}

/// Calendar and date-picker localization pack (`DatePicker`, `RangePicker`, and `Calendar`).
///
/// `short_weekdays` and `weekdays` are stored in canonical Sunday-first order (`0 = Sun .. 6 = Sat`);
/// use [`Self::ordered_short_weekdays`] / [`Self::ordered_weekdays`] and [`Self::leading_weekday_offset`]
/// to display headers starting at [`Self::first_day_of_week`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatePickerLocale {
    /// Day index starting the week (`0` = Sunday, `1` = Monday, ..., `6` = Saturday).
    pub first_day_of_week: u8,
    pub short_weekdays: [String; 7],
    pub weekdays: [String; 7],
    pub short_months: [String; 12],
    pub months: [String; 12],
    pub month_before_year: bool,
    pub year_format: String,
    pub year_suffix: String,
    pub month_format: String,
    pub month_suffix: String,
    pub today: String,
    pub now: String,
    pub back_to_today: String,
    pub ok: String,
    pub clear: String,
    pub month: String,
    pub year: String,
    pub time_select: String,
    pub date_select: String,
    pub week_select: String,
    pub month_select: String,
    pub year_select: String,
    pub decade_select: String,
    pub previous_month: String,
    pub next_month: String,
    pub previous_year: String,
    pub next_year: String,
    pub previous_decade: String,
    pub next_decade: String,
    pub previous_century: String,
    pub next_century: String,
    pub placeholder: String,
    pub week_placeholder: String,
    pub month_placeholder: String,
    pub quarter_placeholder: String,
    pub year_placeholder: String,
    pub range_placeholder_start: String,
    pub range_placeholder_end: String,
    pub range_week_placeholder_start: String,
    pub range_week_placeholder_end: String,
    pub range_month_placeholder_start: String,
    pub range_month_placeholder_end: String,
    pub range_quarter_placeholder_start: String,
    pub range_quarter_placeholder_end: String,
    pub range_year_placeholder_start: String,
    pub range_year_placeholder_end: String,
}

/// Type alias for `Calendar` localization matching Ant Design's shared picker locale schema.
pub type CalendarLocale = DatePickerLocale;

impl Default for DatePickerLocale {
    fn default() -> Self {
        en_us::date_picker_en_us()
    }
}

impl DatePickerLocale {
    /// Returns the 7 short weekday labels rotated to start on `first_day_of_week`.
    pub fn ordered_short_weekdays(&self) -> [&str; 7] {
        let start = (self.first_day_of_week % 7) as usize;
        std::array::from_fn(|i| self.short_weekdays[(start + i) % 7].as_str())
    }

    /// Returns the 7 full weekday labels rotated to start on `first_day_of_week`.
    pub fn ordered_weekdays(&self) -> [&str; 7] {
        let start = (self.first_day_of_week % 7) as usize;
        std::array::from_fn(|i| self.weekdays[(start + i) % 7].as_str())
    }

    /// Looks up short weekday label by Sunday-based weekday (`0 = Sun .. 6 = Sat`).
    pub fn short_weekday(&self, weekday_sun0: u8) -> &str {
        self.short_weekdays[(weekday_sun0 % 7) as usize].as_str()
    }

    /// Looks up full weekday label by Sunday-based weekday (`0 = Sun .. 6 = Sat`).
    pub fn weekday(&self, weekday_sun0: u8) -> &str {
        self.weekdays[(weekday_sun0 % 7) as usize].as_str()
    }

    /// Looks up short month label for a 1-based month (`1..=12`, clamped safely).
    pub fn short_month(&self, month_1_based: u8) -> &str {
        let idx = month_1_based.saturating_sub(1).min(11) as usize;
        self.short_months[idx].as_str()
    }

    /// Looks up full month label for a 1-based month (`1..=12`, clamped safely).
    pub fn month_name(&self, month_1_based: u8) -> &str {
        let idx = month_1_based.saturating_sub(1).min(11) as usize;
        self.months[idx].as_str()
    }

    /// Column offset (`0..7`) for a month's 1st day (`weekday_sun0`) relative to `first_day_of_week`.
    pub fn leading_weekday_offset(&self, first_day_weekday_sun0: u8) -> u8 {
        let start = (self.first_day_of_week % 7) as i32;
        let first = (first_day_weekday_sun0 % 7) as i32;
        (first - start).rem_euclid(7) as u8
    }

    /// Formats a year label with `year_suffix` (e.g., `"2026"` or `"2026年"`).
    pub fn format_year(&self, year: i32) -> String {
        format!("{year}{}", self.year_suffix)
    }

    /// Formats a panel header title respecting `month_before_year` (e.g., `"Sep 2017"` vs `"2017年9月"`).
    pub fn format_year_month(&self, year: i32, month_1_based: u8) -> String {
        let m = self.short_month(month_1_based);
        let y = self.format_year(year);
        if self.month_before_year {
            format!("{m} {y}")
        } else {
            format!("{y}{m}")
        }
    }
}

/// Default copy for `TimePicker`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimePickerLocale {
    pub placeholder: String,
    pub range_placeholder_start: String,
    pub range_placeholder_end: String,
    pub now: String,
    pub ok: String,
}

impl Default for TimePickerLocale {
    fn default() -> Self {
        en_us::en_us().time_picker
    }
}

/// Default copy for `Table`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableLocale {
    pub filter_title: String,
    pub filter_confirm: String,
    pub filter_reset: String,
    pub filter_empty_text: String,
    pub empty_text: String,
    pub select_all: String,
    pub select_invert: String,
    pub select_none: String,
    pub selection_all: String,
    pub sort_title: String,
    pub expand: String,
    pub collapse: String,
    pub trigger_desc: String,
    pub trigger_asc: String,
    pub cancel_sort: String,
}

impl Default for TableLocale {
    fn default() -> Self {
        en_us::en_us().table
    }
}

/// Default copy and count formatter for `Transfer`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferLocale {
    pub titles: [String; 2],
    pub search_placeholder: String,
    pub item_unit: String,
    pub items_unit: String,
    pub remove: String,
    pub select_current: String,
    pub remove_current: String,
    pub select_all: String,
    pub remove_all: String,
    pub select_invert: String,
}

impl Default for TransferLocale {
    fn default() -> Self {
        en_us::en_us().transfer
    }
}

impl TransferLocale {
    /// Formats a Transfer panel header count (e.g., `"1 item"`, `"3 items"`, `"2/5 items"`, `"2/5 项"`).
    pub fn format_count(&self, selected_count: usize, total_count: usize) -> String {
        let unit = if total_count > 1 {
            &self.items_unit
        } else {
            &self.item_unit
        };
        if selected_count > 0 {
            format!("{selected_count}/{total_count} {unit}")
        } else {
            format!("{total_count} {unit}")
        }
    }

    /// Formats an unselected item total (e.g., `"0 item"`, `"4 items"`, `"4 项"`).
    pub fn format_total_count(&self, total_count: usize) -> String {
        self.format_count(0, total_count)
    }
}

/// Default copy for `Upload`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UploadLocale {
    pub uploading: String,
    pub remove_file: String,
    pub upload_error: String,
    pub preview_file: String,
    pub download_file: String,
    pub dragger_title: String,
    pub dragger_hint: String,
    pub click_to_upload: String,
    pub upload_text: String,
}

impl Default for UploadLocale {
    fn default() -> Self {
        en_us::en_us().upload
    }
}

/// Default copy for `Tour`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TourLocale {
    pub previous: String,
    pub next: String,
    pub finish: String,
}

impl Default for TourLocale {
    fn default() -> Self {
        en_us::en_us().tour
    }
}

/// Default copy for `Typography`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypographyLocale {
    pub edit: String,
    pub copy: String,
    pub copied: String,
    pub expand: String,
    pub collapse: String,
}

impl Default for TypographyLocale {
    fn default() -> Self {
        en_us::en_us().typography
    }
}

/// Default copy for `AntImage`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageLocale {
    pub preview: String,
}

impl Default for ImageLocale {
    fn default() -> Self {
        en_us::en_us().image
    }
}

/// Default copy for `QrCode`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QrCodeLocale {
    pub expired: String,
    pub refresh: String,
    pub scanned: String,
}

impl Default for QrCodeLocale {
    fn default() -> Self {
        en_us::en_us().qrcode
    }
}

/// Default copy and validation templates for `Form` / `FormItem`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormLocale {
    pub optional: String,
    pub default_validate_required: String,
}

impl Default for FormLocale {
    fn default() -> Self {
        en_us::en_us().form
    }
}

impl FormLocale {
    /// Formats `default_validate_required` by replacing `${label}` (or `{label}`) with `label`.
    pub fn format_required(&self, label: &str) -> String {
        self.default_validate_required
            .replace("${label}", label)
            .replace("{label}", label)
    }
}

/// Complete Ant Design v6 locale bundle with built-in packs and extensible [`LocaleExtensions`].
#[derive(Clone, Debug)]
pub struct AntLocale {
    pub lang_tag: String,
    pub common: CommonLocale,
    pub empty: EmptyLocale,
    pub select: SelectLocale,
    pub modal: ModalLocale,
    pub drawer: DrawerLocale,
    pub popconfirm: PopconfirmLocale,
    pub pagination: PaginationLocale,
    pub date_picker: DatePickerLocale,
    pub calendar: CalendarLocale,
    pub time_picker: TimePickerLocale,
    pub table: TableLocale,
    pub transfer: TransferLocale,
    pub upload: UploadLocale,
    pub tour: TourLocale,
    pub typography: TypographyLocale,
    pub image: ImageLocale,
    pub qrcode: QrCodeLocale,
    pub form: FormLocale,
    pub extensions: LocaleExtensions,
}

impl Default for AntLocale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl AntLocale {
    /// Official Ant Design v6 English (`en-US`) locale pack.
    pub fn en_us() -> Self {
        en_us::en_us()
    }

    /// Official Ant Design v6 Simplified Chinese (`zh-CN`) locale pack.
    pub fn zh_cn() -> Self {
        zh_cn::zh_cn()
    }

    /// Resolves a built-in pack matching `lang_tag`, defaulting to `en-US` while preserving
    /// non-matching custom tags so [`CustomLocale::for_locale`] receives the requested tag.
    pub fn from_lang_tag(lang_tag: &str) -> Self {
        if is_zh_cn_tag(lang_tag) {
            Self::zh_cn()
        } else if lang_tag.trim().eq_ignore_ascii_case("en-US")
            || lang_tag.trim().eq_ignore_ascii_case("en_US")
            || lang_tag.trim().eq_ignore_ascii_case("en")
        {
            Self::en_us()
        } else {
            Self::en_us().with_lang_tag(lang_tag)
        }
    }

    /// Active BCP-47 language tag (e.g., `"en-US"`, `"zh-CN"`).
    pub fn lang_tag(&self) -> &str {
        &self.lang_tag
    }

    /// Updates the active language tag and clears any lazily cached extension derivations.
    pub fn with_lang_tag(mut self, lang_tag: impl Into<String>) -> Self {
        self.lang_tag = lang_tag.into();
        self.extensions.clear_cache();
        self
    }

    /// Registers an explicit [`CustomLocale`] override, taking precedence over automatic derivation.
    pub fn with_ext<T: CustomLocale + 'static>(mut self, ext: T) -> Self {
        self.extensions.insert(ext);
        self
    }

    /// Resolves `T` from registered overrides, or lazily derives & caches `T::for_locale(&self.lang_tag)`.
    pub fn ext<T: CustomLocale + 'static>(&self) -> Rc<T> {
        self.extensions.get_or_derive::<T>(&self.lang_tag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn en_us_and_zh_cn_packs_and_default_cover_all_components() {
        let def = AntLocale::default();
        let en = AntLocale::en_us();
        let zh = AntLocale::zh_cn();

        assert_eq!(def.lang_tag(), "en-US");
        assert_eq!(en.lang_tag(), "en-US");
        assert_eq!(zh.lang_tag(), "zh-CN");

        assert_eq!(
            (
                en.common.ok.as_str(),
                en.common.cancel.as_str(),
                en.common.yes.as_str(),
                en.common.no.as_str(),
                en.common.confirm.as_str(),
                en.common.close.as_str(),
                en.common.reset.as_str(),
                en.common.clear.as_str(),
                en.common.search.as_str(),
                en.common.select_all.as_str(),
                en.common.loading.as_str(),
                en.common.more.as_str(),
            ),
            (
                "OK",
                "Cancel",
                "Yes",
                "No",
                "Confirm",
                "Close",
                "Reset",
                "Clear",
                "Search",
                "Select all",
                "Loading...",
                "More",
            )
        );
        assert_eq!(
            (
                zh.common.ok.as_str(),
                zh.common.cancel.as_str(),
                zh.common.yes.as_str(),
                zh.common.no.as_str(),
                zh.common.confirm.as_str(),
                zh.common.close.as_str(),
                zh.common.reset.as_str(),
                zh.common.clear.as_str(),
                zh.common.search.as_str(),
                zh.common.select_all.as_str(),
                zh.common.loading.as_str(),
                zh.common.more.as_str(),
            ),
            (
                "确定",
                "取消",
                "是",
                "否",
                "确认",
                "关闭",
                "重置",
                "清除",
                "搜索",
                "全选",
                "加载中...",
                "更多",
            )
        );

        assert_eq!(en.empty.description, "No data");
        assert_eq!(zh.empty.description, "暂无数据");
        assert_eq!(en.select.placeholder, "Please select");
        assert_eq!(zh.select.placeholder, "请选择");
        assert_eq!(en.modal.just_ok_text, "OK");
        assert_eq!(zh.modal.just_ok_text, "知道了");
        assert_eq!(en.drawer.close_aria_label, "Close");
        assert_eq!(zh.drawer.close_aria_label, "关闭");
        assert_eq!((en.popconfirm.ok_text.as_str(), en.popconfirm.cancel_text.as_str()), ("OK", "Cancel"));
        assert_eq!((zh.popconfirm.ok_text.as_str(), zh.popconfirm.cancel_text.as_str()), ("确定", "取消"));
        assert_eq!(en.time_picker.placeholder, "Select time");
        assert_eq!(zh.time_picker.placeholder, "请选择时间");
        assert_eq!(en.table.trigger_desc, "Click to sort descending");
        assert_eq!(zh.table.trigger_desc, "点击降序");
        assert_eq!(en.upload.uploading, "Uploading...");
        assert_eq!(zh.upload.uploading, "文件上传中");
        assert_eq!(en.tour.finish, "Finish");
        assert_eq!(zh.tour.finish, "结束导览");
        assert_eq!(en.typography.copied, "Copied");
        assert_eq!(zh.typography.copied, "复制成功");
        assert_eq!(en.image.preview, "Preview");
        assert_eq!(zh.image.preview, "预览");
        assert_eq!(en.qrcode.expired, "QR code expired");
        assert_eq!(zh.qrcode.expired, "二维码过期");
        assert_eq!(en.form.optional, "(optional)");
        assert_eq!(zh.form.optional, "（可选）");
    }

    #[test]
    fn calendar_weekday_ordering_and_header_formatting() {
        let en = AntLocale::en_us();
        let zh = AntLocale::zh_cn();

        assert_eq!(en.date_picker.first_day_of_week, 0);
        assert_eq!(en.date_picker.ordered_short_weekdays(), ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]);
        assert_eq!(en.date_picker.leading_weekday_offset(5), 5);
        assert!(en.date_picker.month_before_year);
        assert_eq!(en.date_picker.format_year_month(2017, 9), "Sep 2017");

        assert_eq!(zh.date_picker.first_day_of_week, 1);
        assert_eq!(zh.date_picker.ordered_short_weekdays(), ["一", "二", "三", "四", "五", "六", "日"]);
        assert_eq!(
            zh.date_picker.ordered_weekdays(),
            ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"]
        );
        assert_eq!(zh.date_picker.leading_weekday_offset(5), 4);
        assert_eq!(zh.date_picker.leading_weekday_offset(0), 6);
        assert!(!zh.date_picker.month_before_year);
        assert_eq!(zh.date_picker.format_year_month(2017, 9), "2017年9月");
        assert_eq!(zh.calendar.today, "今天");
        assert_eq!(zh.calendar.now, "此刻");
        assert_eq!(zh.calendar.ok, "确定");
    }

    #[test]
    fn pagination_transfer_and_form_formatters() {
        let en = AntLocale::en_us();
        let zh = AntLocale::zh_cn();

        assert_eq!(en.pagination.format_items_per_page(20), "20 / page");
        assert_eq!(zh.pagination.format_items_per_page(20), "20 条/页");
        assert_eq!(en.pagination.format_page(4), "Page 4");
        assert_eq!(zh.pagination.format_page(4), "页 4");
        assert_eq!(en.pagination.format_total(85), "Total 85 items");
        assert_eq!(zh.pagination.format_total(85), "共 85 条");
        assert_eq!(en.pagination.format_total_range_pair(85, (1, 20)), "1-20 of 85 items");
        assert_eq!(zh.pagination.format_total_range_pair(85, (1, 20)), "第 1-20 条 / 共 85 条");

        assert_eq!(en.transfer.format_total_count(0), "0 item");
        assert_eq!(en.transfer.format_total_count(1), "1 item");
        assert_eq!(en.transfer.format_total_count(5), "5 items");
        assert_eq!(en.transfer.format_count(2, 5), "2/5 items");
        assert_eq!(zh.transfer.format_total_count(0), "0 项");
        assert_eq!(zh.transfer.format_count(2, 5), "2/5 项");

        assert_eq!(en.form.format_required("Username"), "Please enter Username");
        assert_eq!(zh.form.format_required("用户名"), "请输入用户名");
    }
}
