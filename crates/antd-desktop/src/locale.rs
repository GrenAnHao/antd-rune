//! Localized copy and dynamic formatters for the native desktop widget suite ([`DesktopLocale`]).
//!
//! [`DesktopLocale`] implements [`CustomLocale`], automatically deriving Simplified Chinese copy
//! when the active language tag designates Simplified Chinese (`zh`, `zh-CN`, `zh_CN`, `zh-Hans`)
//! and falling back to `en-US` for all other tags. Applications can also override individual fields
//! or supply custom languages via [`AntLocale::with_ext`](antd_tokens::AntLocale::with_ext) and
//! [`ConfigProvider::locale`](antd_tokens::ConfigProvider::locale).

use antd_tokens::locale::{CustomLocale, is_zh_cn_tag};

fn format_count_template(one: &str, many: &str, count: usize) -> String {
    let template = if count == 1 { one } else { many };
    template.replace("{count}", &count.to_string())
}

/// Localized tooltips and accessibility labels for `TitleBar` and `WindowFrame`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowChromeLocale {
    pub minimize: String,
    pub maximize: String,
    pub restore: String,
    pub close: String,
    pub window_menu: String,
    pub drag_region: String,
}

impl Default for WindowChromeLocale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl WindowChromeLocale {
    /// English (`en-US`) window chrome copy.
    pub fn en_us() -> Self {
        Self {
            minimize: "Minimize".into(),
            maximize: "Maximize".into(),
            restore: "Restore".into(),
            close: "Close".into(),
            window_menu: "Window menu".into(),
            drag_region: "Drag window".into(),
        }
    }

    /// Simplified Chinese (`zh-CN`) window chrome copy.
    pub fn zh_cn() -> Self {
        Self {
            minimize: "最小化".into(),
            maximize: "最大化".into(),
            restore: "还原".into(),
            close: "关闭".into(),
            window_menu: "窗口菜单".into(),
            drag_region: "拖动窗口".into(),
        }
    }
}

/// Localized copy and preset edit action labels for `ContextMenu`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextMenuLocale {
    pub cut: String,
    pub copy: String,
    pub paste: String,
    pub select_all: String,
    pub delete: String,
    pub rename: String,
    pub empty_text: String,
    pub submenu_aria: String,
}

impl Default for ContextMenuLocale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl ContextMenuLocale {
    /// English (`en-US`) context menu copy.
    pub fn en_us() -> Self {
        Self {
            cut: "Cut".into(),
            copy: "Copy".into(),
            paste: "Paste".into(),
            select_all: "Select All".into(),
            delete: "Delete".into(),
            rename: "Rename".into(),
            empty_text: "No menu items".into(),
            submenu_aria: "Submenu".into(),
        }
    }

    /// Simplified Chinese (`zh-CN`) context menu copy.
    pub fn zh_cn() -> Self {
        Self {
            cut: "剪切".into(),
            copy: "复制".into(),
            paste: "粘贴".into(),
            select_all: "全选".into(),
            delete: "删除".into(),
            rename: "重命名".into(),
            empty_text: "暂无菜单项".into(),
            submenu_aria: "子菜单".into(),
        }
    }
}

/// Localized modifier names, special key labels, and conflict messages for `ShortcutRegistry`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutLocale {
    pub mod_ctrl: String,
    pub mod_meta: String,
    pub mod_alt: String,
    pub mod_shift: String,
    pub mac_ctrl: String,
    pub mac_meta: String,
    pub mac_alt: String,
    pub mac_shift: String,
    pub key_enter: String,
    pub key_escape: String,
    pub key_space: String,
    pub key_backspace: String,
    pub key_delete: String,
    pub unbound: String,
    pub conflict_warning_template: String,
    pub conflict_unbound_template: String,
}

impl Default for ShortcutLocale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl ShortcutLocale {
    /// English (`en-US`) shortcut registry copy.
    pub fn en_us() -> Self {
        Self {
            mod_ctrl: "Ctrl".into(),
            mod_meta: "Meta".into(),
            mod_alt: "Alt".into(),
            mod_shift: "Shift".into(),
            mac_ctrl: "⌃".into(),
            mac_meta: "⌘".into(),
            mac_alt: "⌥".into(),
            mac_shift: "⇧".into(),
            key_enter: "Enter".into(),
            key_escape: "Esc".into(),
            key_space: "Space".into(),
            key_backspace: "Backspace".into(),
            key_delete: "Delete".into(),
            unbound: "Unbound".into(),
            conflict_warning_template: "Shortcut \"{chord}\" conflicts with \"{existing}\"".into(),
            conflict_unbound_template: "Shortcut \"{chord}\" is already bound".into(),
        }
    }

    /// Simplified Chinese (`zh-CN`) shortcut registry copy.
    pub fn zh_cn() -> Self {
        Self {
            mod_ctrl: "Ctrl".into(),
            mod_meta: "Meta".into(),
            mod_alt: "Alt".into(),
            mod_shift: "Shift".into(),
            mac_ctrl: "⌃".into(),
            mac_meta: "⌘".into(),
            mac_alt: "⌥".into(),
            mac_shift: "⇧".into(),
            key_enter: "回车".into(),
            key_escape: "Esc".into(),
            key_space: "空格".into(),
            key_backspace: "退格".into(),
            key_delete: "删除".into(),
            unbound: "未绑定".into(),
            conflict_warning_template: "快捷键 \"{chord}\" 与 \"{existing}\" 冲突".into(),
            conflict_unbound_template: "快捷键 \"{chord}\" 已被占用".into(),
        }
    }

    /// Formats a shortcut conflict warning using `{chord}` and `{existing}`.
    pub fn format_conflict_warning(&self, chord: &str, existing: &str) -> String {
        if existing.trim().is_empty() {
            self.conflict_unbound_template.replace("{chord}", chord)
        } else {
            self.conflict_warning_template
                .replace("{chord}", chord)
                .replace("{existing}", existing)
        }
    }
}

/// Localized placeholders, group headers, hints, and result counts for `CommandPalette`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandPaletteLocale {
    pub placeholder: String,
    pub empty_text: String,
    pub recent_group: String,
    pub all_commands_group: String,
    pub results_count_one_template: String,
    pub results_count_many_template: String,
    pub navigation_hint: String,
}

impl Default for CommandPaletteLocale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl CommandPaletteLocale {
    /// English (`en-US`) command palette copy.
    pub fn en_us() -> Self {
        Self {
            placeholder: "Type a command or search...".into(),
            empty_text: "No matching commands".into(),
            recent_group: "Recent".into(),
            all_commands_group: "All Commands".into(),
            results_count_one_template: "{count} result".into(),
            results_count_many_template: "{count} results".into(),
            navigation_hint: "↑↓ to navigate · Enter to run · Esc to close".into(),
        }
    }

    /// Simplified Chinese (`zh-CN`) command palette copy.
    pub fn zh_cn() -> Self {
        Self {
            placeholder: "输入命令或搜索...".into(),
            empty_text: "未找到匹配命令".into(),
            recent_group: "最近使用".into(),
            all_commands_group: "全部命令".into(),
            results_count_one_template: "{count} 条结果".into(),
            results_count_many_template: "{count} 条结果".into(),
            navigation_hint: "↑↓ 选择 · Enter 执行 · Esc 关闭".into(),
        }
    }

    /// Formats matching command count (e.g., `"1 result"`, `"5 results"`, `"5 条结果"`).
    pub fn format_results_count(&self, count: usize) -> String {
        format_count_template(
            &self.results_count_one_template,
            &self.results_count_many_template,
            count,
        )
    }
}

/// Localized labels, placeholders, and validation formatters for `FilePicker`,
/// `DirectoryPicker`, `PathInput`, and `FileDropZone`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilePickerLocale {
    pub choose_file: String,
    pub choose_files: String,
    pub choose_folder: String,
    pub browse: String,
    pub clear: String,
    pub drop_title: String,
    pub drop_hint: String,
    pub path_placeholder: String,
    pub invalid_extension_template: String,
    pub invalid_extension_allowed_template: String,
    pub max_files_exceeded_one_template: String,
    pub max_files_exceeded_template: String,
    pub max_files_exceeded_count_template: String,
    pub selected_files_one_template: String,
    pub selected_files_many_template: String,
}

impl Default for FilePickerLocale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl FilePickerLocale {
    /// English (`en-US`) file picker and drop zone copy.
    pub fn en_us() -> Self {
        Self {
            choose_file: "Choose File".into(),
            choose_files: "Choose Files".into(),
            choose_folder: "Choose Folder".into(),
            browse: "Browse".into(),
            clear: "Clear".into(),
            drop_title: "Click or drag local files here".into(),
            drop_hint: "Select files from disk or drop them here.".into(),
            path_placeholder: "Select or enter a local path...".into(),
            invalid_extension_template: "Unsupported file type: {ext}".into(),
            invalid_extension_allowed_template: "Unsupported file type: {ext} (allowed: {allowed})"
                .into(),
            max_files_exceeded_one_template: "Maximum 1 file allowed".into(),
            max_files_exceeded_template: "Maximum {max} files allowed".into(),
            max_files_exceeded_count_template: "Selected {count} files, maximum allowed is {max}"
                .into(),
            selected_files_one_template: "{count} file selected".into(),
            selected_files_many_template: "{count} files selected".into(),
        }
    }

    /// Simplified Chinese (`zh-CN`) file picker and drop zone copy.
    pub fn zh_cn() -> Self {
        Self {
            choose_file: "选择文件".into(),
            choose_files: "选择多个文件".into(),
            choose_folder: "选择文件夹".into(),
            browse: "浏览".into(),
            clear: "清除".into(),
            drop_title: "点击或将本地文件拖拽到此区域".into(),
            drop_hint: "支持从本地磁盘拖入文件或点击选择。".into(),
            path_placeholder: "选择或输入本地路径...".into(),
            invalid_extension_template: "不支持的文件类型：{ext}".into(),
            invalid_extension_allowed_template: "不支持的文件类型：{ext}（仅允许：{allowed}）"
                .into(),
            max_files_exceeded_one_template: "最多只能选择 1 个文件".into(),
            max_files_exceeded_template: "最多只能选择 {max} 个文件".into(),
            max_files_exceeded_count_template: "已选 {count} 个文件，超出上限（最多 {max} 个）"
                .into(),
            selected_files_one_template: "已选择 {count} 个文件".into(),
            selected_files_many_template: "已选择 {count} 个文件".into(),
        }
    }

    /// Formats an unsupported extension error message for `ext` and optional `allowed` list.
    pub fn format_invalid_extension<S: AsRef<str>>(&self, ext: &str, allowed: &[S]) -> String {
        if allowed.is_empty() {
            self.invalid_extension_template.replace("{ext}", ext)
        } else {
            let joined = allowed
                .iter()
                .map(AsRef::as_ref)
                .collect::<Vec<_>>()
                .join(", ");
            self.invalid_extension_allowed_template
                .replace("{ext}", ext)
                .replace("{allowed}", &joined)
        }
    }

    /// Formats a maximum file limit exceeded error message for `max`.
    pub fn format_max_files_exceeded(&self, max: usize) -> String {
        if max == 1 {
            self.max_files_exceeded_one_template
                .replace("{max}", &max.to_string())
        } else {
            self.max_files_exceeded_template
                .replace("{max}", &max.to_string())
        }
    }

    /// Formats a maximum file limit exceeded error message including the `attempted` file count.
    pub fn format_max_files_exceeded_count(&self, attempted: usize, max: usize) -> String {
        self.max_files_exceeded_count_template
            .replace("{count}", &attempted.to_string())
            .replace("{max}", &max.to_string())
    }

    /// Formats the selected local file count (e.g., `"1 file selected"`, `"3 files selected"`).
    pub fn format_selected_files_count(&self, count: usize) -> String {
        format_count_template(
            &self.selected_files_one_template,
            &self.selected_files_many_template,
            count,
        )
    }
}

/// Localized sort/filter tooltips, column menu actions, and selection summaries for `VirtualDataGrid`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataGridLocale {
    pub empty_text: String,
    pub sort_asc: String,
    pub sort_desc: String,
    pub cancel_sort: String,
    pub filter_title: String,
    pub copy_selection: String,
    pub auto_fit_column: String,
    pub pin_left: String,
    pub pin_right: String,
    pub unpin: String,
    pub reset_column_widths: String,
    pub selected_rows_one_template: String,
    pub selected_rows_many_template: String,
    pub selected_cells_one_template: String,
    pub selected_cells_many_template: String,
}

impl Default for DataGridLocale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl DataGridLocale {
    /// English (`en-US`) virtual data grid copy.
    pub fn en_us() -> Self {
        Self {
            empty_text: "No data".into(),
            sort_asc: "Click to sort ascending".into(),
            sort_desc: "Click to sort descending".into(),
            cancel_sort: "Click to cancel sorting".into(),
            filter_title: "Filter".into(),
            copy_selection: "Copy Selection".into(),
            auto_fit_column: "Auto-fit Column Width".into(),
            pin_left: "Pin Left".into(),
            pin_right: "Pin Right".into(),
            unpin: "Unpin".into(),
            reset_column_widths: "Reset Column Widths".into(),
            selected_rows_one_template: "{count} row selected".into(),
            selected_rows_many_template: "{count} rows selected".into(),
            selected_cells_one_template: "{count} cell selected".into(),
            selected_cells_many_template: "{count} cells selected".into(),
        }
    }

    /// Simplified Chinese (`zh-CN`) virtual data grid copy.
    pub fn zh_cn() -> Self {
        Self {
            empty_text: "暂无数据".into(),
            sort_asc: "点击升序".into(),
            sort_desc: "点击降序".into(),
            cancel_sort: "取消排序".into(),
            filter_title: "筛选".into(),
            copy_selection: "复制选中内容".into(),
            auto_fit_column: "自适应列宽".into(),
            pin_left: "固定到左侧".into(),
            pin_right: "固定到右侧".into(),
            unpin: "取消固定".into(),
            reset_column_widths: "重置列宽".into(),
            selected_rows_one_template: "已选择 {count} 项".into(),
            selected_rows_many_template: "已选择 {count} 项".into(),
            selected_cells_one_template: "已选择 {count} 个单元格".into(),
            selected_cells_many_template: "已选择 {count} 个单元格".into(),
        }
    }

    /// Formats selected row count (e.g., `"1 row selected"`, `"5 rows selected"`, `"已选择 5 项"`).
    pub fn format_selected_rows_count(&self, count: usize) -> String {
        format_count_template(
            &self.selected_rows_one_template,
            &self.selected_rows_many_template,
            count,
        )
    }

    /// Formats selected cell count (e.g., `"1 cell selected"`, `"12 cells selected"`).
    pub fn format_selected_cells_count(&self, count: usize) -> String {
        format_count_template(
            &self.selected_cells_one_template,
            &self.selected_cells_many_template,
            count,
        )
    }
}

/// Localized tooltips and empty-state copy for `SplitWorkspace` and `DockPanel`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DockWorkspaceLocale {
    pub close_tab: String,
    pub maximize_panel: String,
    pub restore_panel: String,
    pub collapse_panel: String,
    pub expand_panel: String,
    pub reset_split: String,
    pub empty_panel: String,
}

impl Default for DockWorkspaceLocale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl DockWorkspaceLocale {
    /// English (`en-US`) split and dock workspace copy.
    pub fn en_us() -> Self {
        Self {
            close_tab: "Close".into(),
            maximize_panel: "Maximize Panel".into(),
            restore_panel: "Restore Panel".into(),
            collapse_panel: "Collapse Panel".into(),
            expand_panel: "Expand Panel".into(),
            reset_split: "Reset Split Ratio".into(),
            empty_panel: "No open tabs".into(),
        }
    }

    /// Simplified Chinese (`zh-CN`) split and dock workspace copy.
    pub fn zh_cn() -> Self {
        Self {
            close_tab: "关闭".into(),
            maximize_panel: "最大化面板".into(),
            restore_panel: "还原面板".into(),
            collapse_panel: "折叠面板".into(),
            expand_panel: "展开面板".into(),
            reset_split: "重置拆分比例".into(),
            empty_panel: "暂无打开的页签".into(),
        }
    }
}

/// Complete localization bundle for all 6 native desktop capabilities.
///
/// Resolved lazily via [`UiCtx::locale_ext::<DesktopLocale>()`](antd_primitives::UiCtx::locale_ext).
///
/// # Examples
///
/// Automatic resolution from active [`UiCtx`](antd_primitives::UiCtx) locale:
///
/// ```rust
/// use antd_desktop::prelude::*;
///
/// let en_cx = UiCtx::standalone(&AntTheme::light());
/// let en = en_cx.locale_ext::<DesktopLocale>();
/// assert_eq!(en.window_chrome.minimize, "Minimize");
/// assert_eq!(en.data_grid.format_selected_rows_count(5), "5 rows selected");
///
/// let zh_cx = en_cx.with_locale(AntLocale::zh_cn());
/// let zh = zh_cx.locale_ext::<DesktopLocale>();
/// assert_eq!(zh.window_chrome.minimize, "最小化");
/// assert_eq!(zh.data_grid.format_selected_rows_count(5), "已选择 5 项");
/// ```
///
/// Customizing copy via [`AntLocale::with_ext`](antd_tokens::AntLocale::with_ext) and
/// [`ConfigProvider::locale`](antd_tokens::ConfigProvider::locale):
///
/// ```rust
/// use antd_desktop::prelude::*;
///
/// let mut custom = DesktopLocale::zh_cn();
/// custom.command_palette.placeholder = "输入任意指令...".into();
/// custom.dock_workspace.close_tab = "关闭当前页".into();
///
/// let root_cx = UiCtx::standalone(&AntTheme::light());
/// let provider = ConfigProvider::new().locale(AntLocale::zh_cn().with_ext(custom));
/// provider.render_ctx(&root_cx, |scoped_cx| {
///     let dl = scoped_cx.locale_ext::<DesktopLocale>();
///     assert_eq!(dl.command_palette.placeholder, "输入任意指令...");
///     assert_eq!(dl.dock_workspace.close_tab, "关闭当前页");
///     assert_eq!(dl.context_menu.copy, "复制");
/// });
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesktopLocale {
    pub window_chrome: WindowChromeLocale,
    pub context_menu: ContextMenuLocale,
    pub shortcuts: ShortcutLocale,
    pub command_palette: CommandPaletteLocale,
    pub file_picker: FilePickerLocale,
    pub data_grid: DataGridLocale,
    pub dock_workspace: DockWorkspaceLocale,
}

impl Default for DesktopLocale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl DesktopLocale {
    /// Built-in English (`en-US`) desktop localization pack.
    pub fn en_us() -> Self {
        Self {
            window_chrome: WindowChromeLocale::en_us(),
            context_menu: ContextMenuLocale::en_us(),
            shortcuts: ShortcutLocale::en_us(),
            command_palette: CommandPaletteLocale::en_us(),
            file_picker: FilePickerLocale::en_us(),
            data_grid: DataGridLocale::en_us(),
            dock_workspace: DockWorkspaceLocale::en_us(),
        }
    }

    /// Built-in Simplified Chinese (`zh-CN`) desktop localization pack.
    pub fn zh_cn() -> Self {
        Self {
            window_chrome: WindowChromeLocale::zh_cn(),
            context_menu: ContextMenuLocale::zh_cn(),
            shortcuts: ShortcutLocale::zh_cn(),
            command_palette: CommandPaletteLocale::zh_cn(),
            file_picker: FilePickerLocale::zh_cn(),
            data_grid: DataGridLocale::zh_cn(),
            dock_workspace: DockWorkspaceLocale::zh_cn(),
        }
    }
}

impl CustomLocale for DesktopLocale {
    fn for_locale(lang_tag: &str) -> Self {
        if is_zh_cn_tag(lang_tag) {
            Self::zh_cn()
        } else {
            Self::en_us()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;
    use antd_primitives::context::UiCtx;
    use antd_primitives::theme_ext::ConfigProviderCtxExt;
    use antd_tokens::locale::AntLocale;
    use antd_tokens::theme::{AntTheme, ConfigProvider};

    #[test]
    fn default_and_builtin_packs_cover_all_desktop_subtables() {
        let en = DesktopLocale::en_us();
        let zh = DesktopLocale::zh_cn();

        assert_eq!(DesktopLocale::default(), en);
        assert_eq!(WindowChromeLocale::default(), en.window_chrome);
        assert_eq!(ContextMenuLocale::default(), en.context_menu);
        assert_eq!(ShortcutLocale::default(), en.shortcuts);
        assert_eq!(CommandPaletteLocale::default(), en.command_palette);
        assert_eq!(FilePickerLocale::default(), en.file_picker);
        assert_eq!(DataGridLocale::default(), en.data_grid);
        assert_eq!(DockWorkspaceLocale::default(), en.dock_workspace);

        let pairs: &[(&str, &str, &str, &str)] = &[
            ("window.min", &en.window_chrome.minimize, &zh.window_chrome.minimize, "Minimize|最小化"),
            ("window.max", &en.window_chrome.maximize, &zh.window_chrome.maximize, "Maximize|最大化"),
            ("window.rst", &en.window_chrome.restore, &zh.window_chrome.restore, "Restore|还原"),
            ("window.cls", &en.window_chrome.close, &zh.window_chrome.close, "Close|关闭"),
            ("window.menu", &en.window_chrome.window_menu, &zh.window_chrome.window_menu, "Window menu|窗口菜单"),
            ("window.drag", &en.window_chrome.drag_region, &zh.window_chrome.drag_region, "Drag window|拖动窗口"),
            ("ctx.cut", &en.context_menu.cut, &zh.context_menu.cut, "Cut|剪切"),
            ("ctx.copy", &en.context_menu.copy, &zh.context_menu.copy, "Copy|复制"),
            ("ctx.paste", &en.context_menu.paste, &zh.context_menu.paste, "Paste|粘贴"),
            ("ctx.all", &en.context_menu.select_all, &zh.context_menu.select_all, "Select All|全选"),
            ("ctx.del", &en.context_menu.delete, &zh.context_menu.delete, "Delete|删除"),
            ("ctx.ren", &en.context_menu.rename, &zh.context_menu.rename, "Rename|重命名"),
            ("ctx.empty", &en.context_menu.empty_text, &zh.context_menu.empty_text, "No menu items|暂无菜单项"),
            ("ctx.sub", &en.context_menu.submenu_aria, &zh.context_menu.submenu_aria, "Submenu|子菜单"),
            ("sc.ctrl", &en.shortcuts.mod_ctrl, &zh.shortcuts.mod_ctrl, "Ctrl|Ctrl"),
            ("sc.meta", &en.shortcuts.mod_meta, &zh.shortcuts.mod_meta, "Meta|Meta"),
            ("sc.alt", &en.shortcuts.mod_alt, &zh.shortcuts.mod_alt, "Alt|Alt"),
            ("sc.shift", &en.shortcuts.mod_shift, &zh.shortcuts.mod_shift, "Shift|Shift"),
            ("sc.unbound", &en.shortcuts.unbound, &zh.shortcuts.unbound, "Unbound|未绑定"),
            ("cp.ph", &en.command_palette.placeholder, &zh.command_palette.placeholder, "Type a command or search...|输入命令或搜索..."),
            ("cp.empty", &en.command_palette.empty_text, &zh.command_palette.empty_text, "No matching commands|未找到匹配命令"),
            ("cp.recent", &en.command_palette.recent_group, &zh.command_palette.recent_group, "Recent|最近使用"),
            ("cp.all", &en.command_palette.all_commands_group, &zh.command_palette.all_commands_group, "All Commands|全部命令"),
            ("fp.one", &en.file_picker.choose_file, &zh.file_picker.choose_file, "Choose File|选择文件"),
            ("fp.many", &en.file_picker.choose_files, &zh.file_picker.choose_files, "Choose Files|选择多个文件"),
            ("fp.dir", &en.file_picker.choose_folder, &zh.file_picker.choose_folder, "Choose Folder|选择文件夹"),
            ("fp.clr", &en.file_picker.clear, &zh.file_picker.clear, "Clear|清除"),
            ("dg.empty", &en.data_grid.empty_text, &zh.data_grid.empty_text, "No data|暂无数据"),
            ("dg.asc", &en.data_grid.sort_asc, &zh.data_grid.sort_asc, "Click to sort ascending|点击升序"),
            ("dg.desc", &en.data_grid.sort_desc, &zh.data_grid.sort_desc, "Click to sort descending|点击降序"),
            ("dg.cancel", &en.data_grid.cancel_sort, &zh.data_grid.cancel_sort, "Click to cancel sorting|取消排序"),
            ("dg.filter", &en.data_grid.filter_title, &zh.data_grid.filter_title, "Filter|筛选"),
            ("dg.copy", &en.data_grid.copy_selection, &zh.data_grid.copy_selection, "Copy Selection|复制选中内容"),
            ("dg.fit", &en.data_grid.auto_fit_column, &zh.data_grid.auto_fit_column, "Auto-fit Column Width|自适应列宽"),
            ("dock.cls", &en.dock_workspace.close_tab, &zh.dock_workspace.close_tab, "Close|关闭"),
            ("dock.max", &en.dock_workspace.maximize_panel, &zh.dock_workspace.maximize_panel, "Maximize Panel|最大化面板"),
            ("dock.rst", &en.dock_workspace.restore_panel, &zh.dock_workspace.restore_panel, "Restore Panel|还原面板"),
            ("dock.col", &en.dock_workspace.collapse_panel, &zh.dock_workspace.collapse_panel, "Collapse Panel|折叠面板"),
            ("dock.exp", &en.dock_workspace.expand_panel, &zh.dock_workspace.expand_panel, "Expand Panel|展开面板"),
            ("dock.split", &en.dock_workspace.reset_split, &zh.dock_workspace.reset_split, "Reset Split Ratio|重置拆分比例"),
            ("dock.empty", &en.dock_workspace.empty_panel, &zh.dock_workspace.empty_panel, "No open tabs|暂无打开的页签"),
        ];
        for (name, got_en, got_zh, expected) in pairs {
            let (exp_en, exp_zh) = expected.split_once('|').unwrap();
            assert_eq!(*got_en, exp_en, "en mismatch for {name}");
            assert_eq!(*got_zh, exp_zh, "zh mismatch for {name}");
        }
        assert!(!en.command_palette.navigation_hint.is_empty());
        assert!(!zh.command_palette.navigation_hint.is_empty());
        assert!(!en.file_picker.drop_title.is_empty() && !zh.file_picker.drop_title.is_empty());
        assert!(!en.file_picker.drop_hint.is_empty() && !zh.file_picker.drop_hint.is_empty());
        assert!(!en.file_picker.path_placeholder.is_empty() && !zh.file_picker.path_placeholder.is_empty());
    }

    #[test]
    fn automatic_language_resolution_and_ui_ctx_switching() {
        let (zh, en) = (DesktopLocale::zh_cn(), DesktopLocale::en_us());
        for tag in ["zh", "zh-CN", "zh_CN", "zh-Hans", "zh-Hans-CN"] {
            assert_eq!(DesktopLocale::for_locale(tag), zh, "tag={tag}");
        }
        for tag in ["en-US", "en", "fr-FR", "ja-JP", ""] {
            assert_eq!(DesktopLocale::for_locale(tag), en, "tag={tag}");
        }

        let en_cx = UiCtx::standalone(&AntTheme::light());
        let cached_a = en_cx.locale_ext::<DesktopLocale>();
        let cached_b = en_cx.locale_ext::<DesktopLocale>();
        assert!(Rc::ptr_eq(&cached_a, &cached_b));
        assert_eq!(cached_a.window_chrome.close, "Close");

        let zh_cx = en_cx.with_locale(AntLocale::zh_cn());
        assert_eq!(zh_cx.locale_ext::<DesktopLocale>().window_chrome.close, "关闭");
        assert_eq!(en_cx.locale_ext::<DesktopLocale>().window_chrome.close, "Close");

        let tag_zh_cx = en_cx.with_locale(AntLocale::from_lang_tag("zh_CN"));
        assert_eq!(tag_zh_cx.locale_ext::<DesktopLocale>().context_menu.paste, "粘贴");

        let fallback_cx = zh_cx.with_locale(AntLocale::from_lang_tag("fr-FR"));
        assert_eq!(fallback_cx.locale_ext::<DesktopLocale>().context_menu.paste, "Paste");
    }

    #[test]
    fn dynamic_formatters_cover_singular_plural_and_messages() {
        let (en, zh) = (DesktopLocale::en_us(), DesktopLocale::zh_cn());

        assert_eq!(en.shortcuts.format_conflict_warning("Ctrl+K", "Find"), "Shortcut \"Ctrl+K\" conflicts with \"Find\"");
        assert_eq!(zh.shortcuts.format_conflict_warning("Ctrl+K", "查找"), "快捷键 \"Ctrl+K\" 与 \"查找\" 冲突");
        assert_eq!(en.shortcuts.format_conflict_warning("Ctrl+K", ""), "Shortcut \"Ctrl+K\" is already bound");
        assert_eq!(zh.shortcuts.format_conflict_warning("Ctrl+K", ""), "快捷键 \"Ctrl+K\" 已被占用");

        assert_eq!(en.command_palette.format_results_count(0), "0 results");
        assert_eq!(en.command_palette.format_results_count(1), "1 result");
        assert_eq!(en.command_palette.format_results_count(12), "12 results");
        assert_eq!(zh.command_palette.format_results_count(0), "0 条结果");
        assert_eq!(zh.command_palette.format_results_count(12), "12 条结果");

        assert_eq!(en.file_picker.format_invalid_extension(".exe", &[".json", ".yaml"]), "Unsupported file type: .exe (allowed: .json, .yaml)");
        assert_eq!(zh.file_picker.format_invalid_extension(".exe", &[".json", ".yaml"]), "不支持的文件类型：.exe（仅允许：.json, .yaml）");
        assert_eq!(en.file_picker.format_invalid_extension(".bin", &[] as &[&str]), "Unsupported file type: .bin");
        assert_eq!(zh.file_picker.format_invalid_extension(".bin", &[] as &[&str]), "不支持的文件类型：.bin");

        assert_eq!(en.file_picker.format_max_files_exceeded(1), "Maximum 1 file allowed");
        assert_eq!(en.file_picker.format_max_files_exceeded(5), "Maximum 5 files allowed");
        assert_eq!(zh.file_picker.format_max_files_exceeded(5), "最多只能选择 5 个文件");
        assert_eq!(en.file_picker.format_max_files_exceeded_count(8, 5), "Selected 8 files, maximum allowed is 5");
        assert_eq!(zh.file_picker.format_max_files_exceeded_count(8, 5), "已选 8 个文件，超出上限（最多 5 个）");

        assert_eq!(en.file_picker.format_selected_files_count(0), "0 files selected");
        assert_eq!(en.file_picker.format_selected_files_count(1), "1 file selected");
        assert_eq!(en.file_picker.format_selected_files_count(4), "4 files selected");
        assert_eq!(zh.file_picker.format_selected_files_count(4), "已选择 4 个文件");

        assert_eq!(en.data_grid.format_selected_rows_count(0), "0 rows selected");
        assert_eq!(en.data_grid.format_selected_rows_count(1), "1 row selected");
        assert_eq!(en.data_grid.format_selected_rows_count(5), "5 rows selected");
        assert_eq!(zh.data_grid.format_selected_rows_count(5), "已选择 5 项");

        assert_eq!(en.data_grid.format_selected_cells_count(1), "1 cell selected");
        assert_eq!(en.data_grid.format_selected_cells_count(9), "9 cells selected");
        assert_eq!(zh.data_grid.format_selected_cells_count(9), "已选择 9 个单元格");
    }

    #[test]
    fn custom_override_takes_precedence_and_clears_cleanly() {
        let mut custom_zh = DesktopLocale::zh_cn();
        custom_zh.window_chrome.close = "退出窗口".into();
        custom_zh.data_grid.selected_rows_many_template = "选中 {count} 行".into();

        let mut locale = AntLocale::zh_cn().with_ext(custom_zh);
        assert_eq!(locale.ext::<DesktopLocale>().window_chrome.close, "退出窗口");
        assert_eq!(locale.ext::<DesktopLocale>().data_grid.format_selected_rows_count(5), "选中 5 行");
        assert_eq!(locale.ext::<DesktopLocale>().dock_workspace.maximize_panel, "最大化面板");

        let root_cx = UiCtx::standalone(&AntTheme::light());
        ConfigProvider::new()
            .locale(locale.clone())
            .render_ctx(&root_cx, |scoped_cx| {
                let dl = scoped_cx.locale_ext::<DesktopLocale>();
                assert_eq!(dl.window_chrome.close, "退出窗口");
                assert_eq!(dl.data_grid.format_selected_rows_count(3), "选中 3 行");
            });
        assert_eq!(root_cx.locale_ext::<DesktopLocale>().window_chrome.close, "Close");

        assert!(locale.extensions.remove::<DesktopLocale>());
        assert_eq!(locale.ext::<DesktopLocale>().window_chrome.close, "关闭");
        assert_eq!(locale.ext::<DesktopLocale>().data_grid.format_selected_rows_count(5), "已选择 5 项");
    }
}
