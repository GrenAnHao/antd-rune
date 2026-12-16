//! Desktop file/directory pickers, path input, and drag-and-drop zone backed by
//! [`DesktopHost`](antd_primitives::host::DesktopHost) and lazy [`DesktopLocale`].

use std::any::Any;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;

use rune::{
    Align, BoolHandler, EditLens, El, Key, KeyHandler, TextEdit, Tx, TxHandler, col, el, row, text,
    text_input,
};

use antd_primitives::context::UiCtx;
use antd_primitives::host::{FileDialogOptions, FileFilter, HostState};
use antd_primitives::icons::{AntIcon, CLOSE_CIRCLE_FILLED, FOLDER_OPEN, INBOX, PAPER_CLIP, UPLOAD};
use antd_primitives::primitives::FieldChrome;
use antd_primitives::store::WidgetStore;
use antd_tokens::types::{ComponentSize, ValidateStatus, Variant};

use crate::action_button::DesktopActionButton;
use crate::locale::{DesktopLocale, FilePickerLocale};

type PathListCallback = Rc<dyn Fn(HostState<'_>, &[PathBuf], &mut Tx) + 'static>;
type DirChangeCallback = Rc<dyn Fn(HostState<'_>, Option<&Path>, &mut Tx) + 'static>;
type PathTextCallback = Rc<dyn Fn(HostState<'_>, &str, &mut Tx) + 'static>;
type ErrorCallback = Rc<dyn Fn(HostState<'_>, &str, &mut Tx) + 'static>;
type DropWireFn = Rc<dyn Fn(El, &DropWireCtx) -> El>;

/// Lexically normalizes `.` and `..` path segments without touching the host filesystem.
pub fn normalize_path(path: &Path) -> PathBuf {
    let (mut prefix, mut has_root, mut stack, mut saw_any) = (None::<OsString>, false, Vec::<OsString>::new(), false);
    for comp in path.components() {
        saw_any = true;
        match comp {
            Component::Prefix(p) => prefix = Some(p.as_os_str().to_os_string()),
            Component::RootDir => has_root = true,
            Component::CurDir => {}
            Component::ParentDir => {
                if stack.last().is_some_and(|top| top.to_string_lossy() != "..") {
                    stack.pop();
                } else if !has_root && prefix.is_none() {
                    stack.push(OsString::from(".."));
                }
            }
            Component::Normal(seg) => stack.push(seg.to_os_string()),
        }
    }
    let mut out = PathBuf::new();
    if let Some(p) = prefix { out.push(p); }
    if has_root { out.push(std::path::MAIN_SEPARATOR.to_string()); }
    for seg in &stack { out.push(seg); }
    if out.as_os_str().is_empty() && saw_any { out.push("."); }
    out
}

/// Formats [`normalize_path`] as a lossy UTF-8 string.
pub fn normalize_path_str(path: &Path) -> String { normalize_path(path).to_string_lossy().into_owned() }

fn normalize_extension(ext: &str) -> String { ext.trim().trim_start_matches('.').to_ascii_lowercase() }

/// Structured validation error stored in `WidgetStore` so error text follows locale changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickerValidationError {
    InvalidExtension { extension: String, allowed: Vec<String> },
    MaxFilesExceeded { attempted: usize, max: usize },
}

impl PickerValidationError {
    pub fn localize(&self, locale: &FilePickerLocale) -> String {
        match self {
            Self::InvalidExtension { extension, allowed } => locale.format_invalid_extension(extension, allowed),
            Self::MaxFilesExceeded { attempted, max } => locale.format_max_files_exceeded_count(*attempted, *max),
        }
    }
}

fn validate_paths(paths: &[PathBuf], allowed: &[String], max_count: Option<usize>) -> Result<Vec<PathBuf>, PickerValidationError> {
    let normalized: Vec<PathBuf> = paths.iter().map(|p| normalize_path(p)).collect();
    if !allowed.is_empty() {
        for p in &normalized {
            let ext = p.extension().and_then(|e| e.to_str()).map(normalize_extension).unwrap_or_default();
            if ext.is_empty() || !allowed.iter().any(|a| a == &ext) {
                return Err(PickerValidationError::InvalidExtension { extension: ext, allowed: allowed.to_vec() });
            }
        }
    }
    if let Some(max) = max_count && normalized.len() > max {
        return Err(PickerValidationError::MaxFilesExceeded { attempted: normalized.len(), max });
    }
    Ok(normalized)
}

fn build_dialog_options(title: Option<&str>, fallback_title: &str, default_dir: Option<&PathBuf>, multiple: bool, filters: &[FileFilter], allowed: &[String]) -> FileDialogOptions {
    let mut opts = FileDialogOptions::new().title(title.unwrap_or(fallback_title)).multiple(multiple);
    if let Some(dir) = default_dir { opts = opts.default_directory(dir.clone()); }
    if !filters.is_empty() {
        opts = opts.filters(filters.iter().cloned());
    } else if !allowed.is_empty() {
        opts = opts.filter(FileFilter::new(allowed.join(", "), allowed));
    }
    opts
}

fn files_store_key(key: &str) -> String { format!("{key}::files") }

#[derive(Clone, Debug, Default)]
struct PickerExtraState { hover: DropHoverState, error: Option<PickerValidationError> }

fn build_drop_hover(store: &WidgetStore, scope: &str, key: &str, kind: DropHoverState) -> BoolHandler {
    let (s, sc, k) = (store.clone(), scope.to_owned(), key.to_owned());
    BoolHandler::any(move |hovered, _| {
        s.update(&sc, &k, PickerExtraState::default, |ex| {
            ex.hover = if hovered { kind } else if ex.hover == kind { DropHoverState::None } else { ex.hover };
        });
    })
}

fn render_clear_icon_btn(cx: &UiCtx, key: String, radius: f32, on_press: TxHandler) -> El {
    let theme = cx.theme();
    el().key(key).padding(2.0).radius(radius).hover_fill(theme.color_bg_text_hover).preserve_focus_on_press(true).keyboard_focus_only()
        .on_press(on_press).child(AntIcon::new(&CLOSE_CIRCLE_FILLED).size(14.0).color(theme.color_text_tertiary).build(cx))
}

#[allow(clippy::too_many_arguments)]
fn apply_picked_paths(
    mut state: HostState<'_>, tx: &mut Tx, store: &WidgetStore, scope: &str, key: &str, picked: &[PathBuf],
    allowed: &[String], max_count: Option<usize>, controlled: bool, fl: &FilePickerLocale,
    on_change: Option<&PathListCallback>, on_error: Option<&ErrorCallback>,
) {
    if picked.is_empty() {
        return;
    }
    match validate_paths(picked, allowed, max_count) {
        Ok(norm) => {
            if !controlled {
                store.set(scope, &files_store_key(key), norm.clone());
            }
            store.update(scope, key, PickerExtraState::default, |ex| ex.error = None);
            if let Some(cb) = on_change {
                cb(state.reborrow(), &norm, tx);
            }
        }
        Err(err) => {
            let msg = err.localize(fl);
            store.update(scope, key, PickerExtraState::default, |ex| ex.error = Some(err.clone()));
            if let Some(cb) = on_error {
                cb(state, &msg, tx);
            }
        }
    }
}

/// Native host-backed file picker button with extension and max-count validation.
#[derive(Clone)]
pub struct FilePicker {
    key: String,
    multiple: bool,
    allowed_extensions: Vec<String>,
    filters: Vec<FileFilter>,
    max_count: Option<usize>,
    default_directory: Option<PathBuf>,
    dialog_title: Option<String>,
    label: Option<String>,
    clear_label: Option<String>,
    show_selected: bool,
    allow_clear: bool,
    disabled: bool,
    size: ComponentSize,
    files: Option<Vec<PathBuf>>,
    default_files: Vec<PathBuf>,
    on_change: Option<PathListCallback>,
    on_error: Option<ErrorCallback>,
}

impl FilePicker {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(), multiple: false, allowed_extensions: Vec::new(), filters: Vec::new(),
            max_count: None, default_directory: None, dialog_title: None, label: None, clear_label: None,
            show_selected: true, allow_clear: true, disabled: false, size: ComponentSize::Middle,
            files: None, default_files: Vec::new(), on_change: None, on_error: None,
        }
    }

    pub fn multiple(mut self, multiple: bool) -> Self { self.multiple = multiple; self }
    pub fn allowed_extensions(mut self, exts: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        self.allowed_extensions = exts.into_iter().map(|s| normalize_extension(s.as_ref())).collect();
        self
    }
    pub fn filter(mut self, filter: FileFilter) -> Self { self.filters.push(filter); self }
    pub fn max_count(mut self, max: usize) -> Self { self.max_count = Some(max); self }
    pub fn default_directory(mut self, dir: impl Into<PathBuf>) -> Self { self.default_directory = Some(dir.into()); self }
    pub fn dialog_title(mut self, title: impl Into<String>) -> Self { self.dialog_title = Some(title.into()); self }
    pub fn label(mut self, label: impl Into<String>) -> Self { self.label = Some(label.into()); self }
    pub fn clear_label(mut self, label: impl Into<String>) -> Self { self.clear_label = Some(label.into()); self }
    pub fn show_selected(mut self, show: bool) -> Self { self.show_selected = show; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = size; self }
    pub fn files(mut self, files: Vec<PathBuf>) -> Self { self.files = Some(files); self }
    pub fn default_files(mut self, files: Vec<PathBuf>) -> Self { self.default_files = files; self }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &[PathBuf], &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |state, paths, tx| { if let Some(s) = state.cast::<S>() { f(s, paths, tx); } }));
        self
    }

    pub fn on_error<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_error = Some(Rc::new(move |state, msg, tx| { if let Some(s) = state.cast::<S>() { f(s, msg, tx); } }));
        self
    }

    pub fn selected_files(cx: &UiCtx, key: &str) -> Vec<PathBuf> {
        cx.store().get::<Vec<PathBuf>>(cx.scope(), &files_store_key(key)).unwrap_or_default()
    }

    pub fn error_message(cx: &UiCtx, key: &str) -> Option<String> {
        let dl = cx.locale_ext::<DesktopLocale>();
        cx.store().get::<PickerExtraState>(cx.scope(), key).and_then(|st| st.error.map(|e| e.localize(&dl.file_picker)))
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let (theme, dl, scope, store) = (cx.theme(), cx.locale_ext::<DesktopLocale>(), cx.scope().to_owned(), cx.store().clone());
        let (fl, host) = (&dl.file_picker, cx.host().clone());
        let effective_files = store.resolve_state(&scope, &files_store_key(&self.key), self.files.as_ref(), || self.default_files.clone());
        let extra = store.get_or_insert_with(&scope, &self.key, PickerExtraState::default);

        let fallback_label = if self.multiple { &fl.choose_files } else { &fl.choose_file };
        let btn_label = self.label.as_deref().unwrap_or(fallback_label).to_owned();
        let clear_label = self.clear_label.as_deref().unwrap_or(&fl.clear).to_owned();
        let opts = build_dialog_options(self.dialog_title.as_deref(), fallback_label, self.default_directory.as_ref(), self.multiple, &self.filters, &self.allowed_extensions);
        let eff_max = self.max_count.or(if self.multiple { None } else { Some(1) });
        let controlled = self.files.is_some();

        let (s_p, sc_p, k_p, al_p, fl_p, oc_p, oe_p) = (store.clone(), scope.clone(), self.key.clone(), self.allowed_extensions.clone(), fl.clone(), self.on_change.clone(), self.on_error.clone());
        let trigger = DesktopActionButton::new(btn_label).key(format!("{}-button", self.key)).icon(&UPLOAD).size(self.size).disabled(self.disabled)
            .on_press_handler(TxHandler::from_erased(move |state, tx| {
                let (s, sc, k, al, fl, oc, oe) = (s_p.clone(), sc_p.clone(), k_p.clone(), al_p.clone(), fl_p.clone(), oc_p.clone(), oe_p.clone());
                host.request_files(HostState::Access(state), &opts, tx, Box::new(move |st, picked, tx| {
                    apply_picked_paths(st, tx, &s, &sc, &k, &picked, &al, eff_max, controlled, &fl, oc.as_ref(), oe.as_ref());
                }));
            })).build(cx);

        let mut bar = row().items_center().gap(8.0).child(trigger);
        if self.show_selected && !effective_files.is_empty() {
            let summary = if effective_files.len() == 1 {
                effective_files[0].file_name().and_then(|n| n.to_str()).map(str::to_owned).unwrap_or_else(|| normalize_path_str(&effective_files[0]))
            } else { fl.format_selected_files_count(effective_files.len()) };
            bar = bar.child(text(summary).key(format!("{}-summary", self.key)).font(theme.font_base()).color(theme.color_text_secondary));
        }
        if self.allow_clear && !self.disabled && !effective_files.is_empty() {
            let (s_c, sc_c, k_c, oc_c) = (store.clone(), scope.clone(), self.key.clone(), self.on_change.clone());
            bar = bar.child(DesktopActionButton::new(clear_label).key(format!("{}-clear", self.key)).size(self.size).on_press_handler(TxHandler::from_erased(move |state, tx| {
                if !controlled { s_c.set(&sc_c, &files_store_key(&k_c), Vec::<PathBuf>::new()); }
                s_c.update(&sc_c, &k_c, PickerExtraState::default, |ex| ex.error = None);
                if let Some(cb) = &oc_c { cb(HostState::Access(state), &[], tx); }
            })).build(cx));
        }
        let mut root = col().key(self.key.clone()).gap(4.0).child(bar);
        if let Some(err) = extra.error { root = root.child(text(err.localize(fl)).key(format!("{}-error", self.key)).font(theme.font_sm()).color(theme.error.base)); }
        root
    }
}

/// Native host-backed directory picker button storing normalized folder paths.
#[derive(Clone)]
pub struct DirectoryPicker {
    key: String,
    default_directory: Option<PathBuf>,
    dialog_title: Option<String>,
    label: Option<String>,
    clear_label: Option<String>,
    show_selected: bool,
    allow_clear: bool,
    disabled: bool,
    size: ComponentSize,
    path: Option<Option<PathBuf>>,
    default_path: Option<PathBuf>,
    on_change: Option<DirChangeCallback>,
}

impl DirectoryPicker {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(), default_directory: None, dialog_title: None, label: None, clear_label: None,
            show_selected: true, allow_clear: true, disabled: false, size: ComponentSize::Middle,
            path: None, default_path: None, on_change: None,
        }
    }

    pub fn default_directory(mut self, dir: impl Into<PathBuf>) -> Self { self.default_directory = Some(dir.into()); self }
    pub fn dialog_title(mut self, title: impl Into<String>) -> Self { self.dialog_title = Some(title.into()); self }
    pub fn label(mut self, label: impl Into<String>) -> Self { self.label = Some(label.into()); self }
    pub fn clear_label(mut self, label: impl Into<String>) -> Self { self.clear_label = Some(label.into()); self }
    pub fn show_selected(mut self, show: bool) -> Self { self.show_selected = show; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = size; self }
    pub fn path(mut self, path: Option<PathBuf>) -> Self { self.path = Some(path); self }
    pub fn default_path(mut self, path: Option<PathBuf>) -> Self { self.default_path = path; self }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Option<&Path>, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |state, path, tx| { if let Some(s) = state.cast::<S>() { f(s, path, tx); } }));
        self
    }

    pub fn selected_path(cx: &UiCtx, key: &str) -> Option<PathBuf> { cx.store().get::<Option<PathBuf>>(cx.scope(), key).flatten() }

    pub fn build(self, cx: &UiCtx) -> El {
        let (theme, dl, scope, store) = (cx.theme(), cx.locale_ext::<DesktopLocale>(), cx.scope().to_owned(), cx.store().clone());
        let (fl, host) = (&dl.file_picker, cx.host().clone());
        let effective_path = store.resolve_state(&scope, &self.key, self.path.as_ref(), || self.default_path.clone());
        let controlled = self.path.is_some();

        let btn_label = self.label.as_deref().unwrap_or(&fl.choose_folder).to_owned();
        let clear_label = self.clear_label.as_deref().unwrap_or(&fl.clear).to_owned();
        let mut opts = FileDialogOptions::new().title(self.dialog_title.as_deref().unwrap_or(&fl.choose_folder));
        if let Some(dir) = &self.default_directory { opts = opts.default_directory(dir.clone()); }

        let (s_p, sc_p, k_p, oc_p) = (store.clone(), scope.clone(), self.key.clone(), self.on_change.clone());
        let trigger = DesktopActionButton::new(btn_label).key(format!("{}-button", self.key)).icon(&FOLDER_OPEN).size(self.size).disabled(self.disabled)
            .on_press_handler(TxHandler::from_erased(move |state, tx| {
                let (s, sc, k, oc) = (s_p.clone(), sc_p.clone(), k_p.clone(), oc_p.clone());
                host.request_folder(HostState::Access(state), &opts, tx, Box::new(move |st, opt_dir, tx| {
                    let Some(picked) = opt_dir else { return; };
                    let norm = normalize_path(&picked);
                    if !controlled { s.set(&sc, &k, Some(norm.clone())); }
                    if let Some(cb) = &oc { cb(st, Some(&norm), tx); }
                }));
            })).build(cx);

        let mut bar = row().key(self.key.clone()).items_center().gap(8.0).child(trigger);
        if self.show_selected && let Some(dir) = &effective_path {
            bar = bar.child(text(normalize_path_str(dir)).key(format!("{}-summary", self.key)).font(theme.font_base()).color(theme.color_text_secondary));
        }
        if self.allow_clear && !self.disabled && effective_path.is_some() {
            let oc_c = self.on_change.clone();
            bar = bar.child(DesktopActionButton::new(clear_label).key(format!("{}-clear", self.key)).size(self.size).on_press_handler(TxHandler::from_erased(move |state, tx| {
                if !controlled { store.set(&scope, &self.key, Option::<PathBuf>::None); }
                if let Some(cb) = &oc_c { cb(HostState::Access(state), None, tx); }
            })).build(cx));
        }
        bar
    }
}

/// Target selection mode for [`PathInput`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PathPickerMode { #[default] File, Directory }

#[derive(Clone, Debug, Default)]
struct PathInputState { edit: TextEdit, error: Option<PickerValidationError> }

/// Editable local path field paired with a native `Browse` button ([`DesktopHost`]).
#[derive(Clone)]
pub struct PathInput {
    key: String,
    mode: PathPickerMode,
    value: Option<String>,
    default_value: String,
    edit_lens: Option<EditLens>,
    placeholder: Option<String>,
    browse_label: Option<String>,
    allowed_extensions: Vec<String>,
    filters: Vec<FileFilter>,
    default_directory: Option<PathBuf>,
    dialog_title: Option<String>,
    variant: Variant,
    size: ComponentSize,
    status: Option<ValidateStatus>,
    allow_clear: bool,
    disabled: bool,
    read_only: bool,
    width: Option<f32>,
    on_change: Option<PathTextCallback>,
    on_error: Option<ErrorCallback>,
}

impl PathInput {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(), mode: PathPickerMode::File, value: None, default_value: String::new(),
            edit_lens: None, placeholder: None, browse_label: None, allowed_extensions: Vec::new(),
            filters: Vec::new(), default_directory: None, dialog_title: None, variant: Variant::Outlined,
            size: ComponentSize::Middle, status: None, allow_clear: true, disabled: false, read_only: false,
            width: None, on_change: None, on_error: None,
        }
    }

    pub fn mode(mut self, mode: PathPickerMode) -> Self { self.mode = mode; self }
    pub fn value(mut self, value: impl Into<String>) -> Self { self.value = Some(value.into()); self }
    pub fn default_value(mut self, value: impl Into<String>) -> Self { self.default_value = value.into(); self }
    pub fn edit_lens(mut self, lens: EditLens) -> Self { self.edit_lens = Some(lens); self }
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self { self.placeholder = Some(placeholder.into()); self }
    pub fn browse_label(mut self, label: impl Into<String>) -> Self { self.browse_label = Some(label.into()); self }
    pub fn allowed_extensions(mut self, exts: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        self.allowed_extensions = exts.into_iter().map(|s| normalize_extension(s.as_ref())).collect();
        self
    }
    pub fn filter(mut self, filter: FileFilter) -> Self { self.filters.push(filter); self }
    pub fn default_directory(mut self, dir: impl Into<PathBuf>) -> Self { self.default_directory = Some(dir.into()); self }
    pub fn dialog_title(mut self, title: impl Into<String>) -> Self { self.dialog_title = Some(title.into()); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = size; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn read_only(mut self, read_only: bool) -> Self { self.read_only = read_only; self }
    pub fn width(mut self, width: f32) -> Self { self.width = Some(width); self }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |state, path, tx| { if let Some(s) = state.cast::<S>() { f(s, path, tx); } }));
        self
    }

    pub fn on_error<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_error = Some(Rc::new(move |state, msg, tx| { if let Some(s) = state.cast::<S>() { f(s, msg, tx); } }));
        self
    }

    pub fn current_path(cx: &UiCtx, key: &str) -> String {
        cx.store().get::<PathInputState>(cx.scope(), key).map_or_else(String::new, |st| st.edit.text.clone())
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let (theme, dl, scope, store) = (cx.theme(), cx.locale_ext::<DesktopLocale>(), cx.scope().to_owned(), cx.store().clone());
        let (fl, host) = (&dl.file_picker, cx.host().clone());
        let st = store.get_or_insert_with(&scope, &self.key, || PathInputState { edit: TextEdit::new(&self.default_value), error: None });
        let effective_edit = match &self.value { Some(v) if st.edit.text != *v => TextEdit::new(v), _ => st.edit.clone() };
        let placeholder = self.placeholder.as_deref().unwrap_or(&fl.path_placeholder).to_owned();
        let browse_label = self.browse_label.as_deref().unwrap_or(&fl.browse).to_owned();
        let effective_status = self.status.or_else(|| st.error.as_ref().map(|_| ValidateStatus::Error));
        let fg = if self.disabled { theme.color_text_disabled } else { theme.color_text };
        let controlled = self.value.is_some();

        let input_key = format!("{}-input", self.key);
        let fkey = input_key.clone();
        let mut field = text_input(&effective_edit, theme.font_base()).key(input_key)
            .label(placeholder.clone()).single_line().grow(1.0).min_w(0.0).h_full().align_y(Align::Center)
            .color(fg).caret(theme.color_text, theme.primary.base.alpha(0.22))
            .placeholder(placeholder, theme.color_text_placeholder).read_only(self.read_only || self.disabled);

        if let Some(lens) = &self.edit_lens {
            field = field.on_edit_handler(lens.clone());
        } else if !self.disabled && !self.read_only {
            let (s_k, sc_k, k_k, oc_k) = (store.clone(), scope.clone(), self.key.clone(), self.on_change.clone());
            field = field.focusable(true)
                .on_input_press_handler(rune::InputPressHandler::any(move |_, tx| { tx.focus(&fkey, false); true }))
                .on_input_key_handler(KeyHandler::from_erased(move |state, ev, tx| {
                    if matches!(ev.key, Key::Escape | Key::Tab) { return false; }
                    let (mut next_text, mut handled) = (None, false);
                    s_k.update(&sc_k, &k_k, PathInputState::default, |ps| {
                        let prev = ps.edit.text.clone();
                        ps.edit.set_return_inserts_newline(false);
                        let outcome = ps.edit.key(ev, None);
                        if ps.edit.text != prev {
                            let cur = ps.edit.text.clone();
                            if controlled { ps.edit = TextEdit::new(&prev); }
                            next_text = Some(cur);
                            ps.error = None;
                            handled = true;
                        } else if outcome.copy.is_some() || matches!(ev.key, Key::Left | Key::Right | Key::Home | Key::End) {
                            handled = true;
                        }
                    });
                    if let (Some(txt), Some(cb)) = (next_text.as_deref(), &oc_k) { cb(HostState::Access(state), txt, tx); }
                    handled
                }));
        }

        let mut inner = row().w_full().h_full().items_center().gap(6.0).child(field);
        if self.allow_clear && !self.disabled && !self.read_only && !effective_edit.text.is_empty() {
            let (s_c, sc_c, k_c, l_c, oc_c) = (store.clone(), scope.clone(), self.key.clone(), self.edit_lens.clone(), self.on_change.clone());
            inner = inner.child(render_clear_icon_btn(cx, format!("{}-clear", self.key), theme.border_radius_xs, TxHandler::from_erased(move |mut state, tx| {
                s_c.update(&sc_c, &k_c, PathInputState::default, |ps| { if !controlled { ps.edit = TextEdit::default(); } ps.error = None; });
                if let Some(lens) = &l_c && let Some(ed) = lens.try_call(state.reborrow()) { *ed = TextEdit::default(); }
                if let Some(cb) = &oc_c { cb(HostState::Access(state), "", tx); }
            })));
        }

        let chrome = FieldChrome::new(format!("{}-chrome", self.key)).variant(self.variant).size(self.size)
            .status(effective_status).disabled(self.disabled).shell(inner, cx).grow(1.0).min_w(0.0);
        let fallback_title = match self.mode { PathPickerMode::Directory => &fl.choose_folder, PathPickerMode::File => &fl.choose_file };
        let opts = build_dialog_options(self.dialog_title.as_deref(), fallback_title, self.default_directory.as_ref(), false, &self.filters, &self.allowed_extensions);
        let browse_icon = match self.mode { PathPickerMode::Directory => &FOLDER_OPEN, PathPickerMode::File => &PAPER_CLIP };

        let (s_b, sc_b, k_b, mode, al_b, fl_b, l_b, oc_b, oe_b) = (store, scope, self.key.clone(), self.mode, self.allowed_extensions, fl.clone(), self.edit_lens, self.on_change, self.on_error);
        let finish_path = Rc::new(move |mut state: HostState<'_>, picked: PathBuf, tx: &mut Tx| {
            let check = if mode == PathPickerMode::File { validate_paths(&[picked], &al_b, Some(1)).map(|mut v| v.remove(0)) } else { Ok(normalize_path(&picked)) };
            match check {
                Ok(norm_path) => {
                    let norm_str = norm_path.to_string_lossy().into_owned();
                    s_b.update(&sc_b, &k_b, PathInputState::default, |ps| { if !controlled { ps.edit = TextEdit::new(&norm_str); } ps.error = None; });
                    if let Some(lens) = &l_b && let HostState::Access(sa) = state.reborrow() && let Some(ed) = lens.try_call(sa) { *ed = TextEdit::new(&norm_str); }
                    if let Some(cb) = &oc_b { cb(state, &norm_str, tx); }
                }
                Err(err) => {
                    let msg = err.localize(&fl_b);
                    s_b.update(&sc_b, &k_b, PathInputState::default, |ps| ps.error = Some(err.clone()));
                    if let Some(cb) = &oe_b { cb(state, &msg, tx); }
                }
            }
        });
        let browse_btn = DesktopActionButton::new(browse_label).key(format!("{}-browse", self.key)).icon(browse_icon).size(self.size).disabled(self.disabled)
            .on_press_handler(TxHandler::from_erased(move |state, tx| {
                let fp = Rc::clone(&finish_path);
                match mode {
                    PathPickerMode::Directory => host.request_folder(HostState::Access(state), &opts, tx, Box::new(move |st, d, tx| { if let Some(p) = d { fp(st, p, tx); } })),
                    PathPickerMode::File => host.request_files(HostState::Access(state), &opts, tx, Box::new(move |st, ps, tx| { if let Some(p) = ps.into_iter().next() { fp(st, p, tx); } })),
                }
            })).build(cx);

        let mut bar = row().w_full().items_center().gap(8.0).child(chrome).child(browse_btn);
        if let Some(w) = self.width { bar = bar.w(w); }
        let mut root = col().key(self.key.clone()).gap(4.0).child(bar);
        if let Some(err) = st.error { root = root.child(text(err.localize(fl)).key(format!("{}-error", self.key)).font(theme.font_sm()).color(theme.error.base)); }
        root
    }
}

/// Visual drag-hover highlight state for [`FileDropZone`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DropHoverState { #[default] None, Accepted, Rejected }

struct DropWireCtx {
    store: WidgetStore, scope: String, key: String, allowed_extensions: Vec<String>, max_count: Option<usize>, controlled: bool,
    locale: FilePickerLocale, on_drop_files: Option<Rc<dyn Any>>, on_drop_rejected: Option<Rc<dyn Any>>,
    on_change_typed: Option<Rc<dyn Any>>, on_error_typed: Option<Rc<dyn Any>>,
}

fn downcast_cb<T: 'static + ?Sized>(slot: &Option<Rc<dyn Any>>) -> Option<Rc<T>> { slot.as_ref().and_then(|a| a.downcast_ref::<Rc<T>>().cloned()) }

fn make_drop_wire<S: 'static>() -> DropWireFn {
    Rc::new(|mut zone: El, cfg: &DropWireCtx| {
        let (s_a, sc_a, k_a, al_a, mx_a, ctrl, loc_a) = (cfg.store.clone(), cfg.scope.clone(), cfg.key.clone(), cfg.allowed_extensions.clone(), cfg.max_count, cfg.controlled, cfg.locale.clone());
        let cb_files = downcast_cb::<dyn Fn(&mut S, &[PathBuf], &mut Tx)>(&cfg.on_drop_files);
        let cb_rej_a = downcast_cb::<dyn Fn(&mut S, &[PathBuf], &mut Tx)>(&cfg.on_drop_rejected);
        let cb_chg_a = downcast_cb::<dyn Fn(&mut S, &[PathBuf], &mut Tx)>(&cfg.on_change_typed);
        let cb_err_a = downcast_cb::<dyn Fn(&mut S, &str, &mut Tx)>(&cfg.on_error_typed);
        zone = zone.on_drop_files::<S>(move |state: &mut S, raw_paths: &[PathBuf], tx: &mut Tx| {
            s_a.update(&sc_a, &k_a, PickerExtraState::default, |ex| ex.hover = DropHoverState::None);
            match validate_paths(raw_paths, &al_a, mx_a) {
                Ok(norm) => {
                    if !ctrl { s_a.set(&sc_a, &files_store_key(&k_a), norm.clone()); }
                    s_a.update(&sc_a, &k_a, PickerExtraState::default, |ex| ex.error = None);
                    if let Some(f) = &cb_files { f(state, &norm, tx); }
                    if let Some(f) = &cb_chg_a { f(state, &norm, tx); }
                }
                Err(err) => {
                    let msg = err.localize(&loc_a);
                    s_a.update(&sc_a, &k_a, PickerExtraState::default, |ex| ex.error = Some(err.clone()));
                    if let Some(f) = &cb_rej_a { f(state, raw_paths, tx); }
                    if let Some(f) = &cb_err_a { f(state, &msg, tx); }
                }
            }
        });
        let (s_r, sc_r, k_r, al_r, loc_r) = (cfg.store.clone(), cfg.scope.clone(), cfg.key.clone(), cfg.allowed_extensions.clone(), cfg.locale.clone());
        let cb_rej = downcast_cb::<dyn Fn(&mut S, &[PathBuf], &mut Tx)>(&cfg.on_drop_rejected);
        let cb_err_r = downcast_cb::<dyn Fn(&mut S, &str, &mut Tx)>(&cfg.on_error_typed);
        zone.on_drop_rejected::<S>(move |state: &mut S, rejected: &[PathBuf], tx: &mut Tx| {
            let ext = rejected.first().and_then(|p| p.extension()).and_then(|e| e.to_str()).map(normalize_extension).unwrap_or_default();
            let err = PickerValidationError::InvalidExtension { extension: ext, allowed: al_r.clone() };
            let msg = err.localize(&loc_r);
            s_r.update(&sc_r, &k_r, PickerExtraState::default, |ex| { ex.hover = DropHoverState::None; ex.error = Some(err.clone()); });
            if let Some(f) = &cb_rej { f(state, rejected, tx); }
            if let Some(f) = &cb_err_r { f(state, &msg, tx); }
        })
    })
}

/// Click-and-drop file intake area supporting extension filtering, max-count validation,
/// drag-hover visual highlight, typed Rune drop callbacks (`<S>`), and [`DesktopHost`] fallback.
#[derive(Clone)]
pub struct FileDropZone {
    key: String,
    title: Option<String>,
    hint: Option<String>,
    allowed_extensions: Vec<String>,
    filters: Vec<FileFilter>,
    max_count: Option<usize>,
    multiple: bool,
    default_directory: Option<PathBuf>,
    dialog_title: Option<String>,
    disabled: bool,
    files: Option<Vec<PathBuf>>,
    default_files: Vec<PathBuf>,
    drop_wire: Option<DropWireFn>,
    on_drop_files: Option<Rc<dyn Any>>,
    on_drop_rejected: Option<Rc<dyn Any>>,
    on_change: Option<PathListCallback>,
    on_change_typed: Option<Rc<dyn Any>>,
    on_error: Option<ErrorCallback>,
    on_error_typed: Option<Rc<dyn Any>>,
}

impl FileDropZone {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(), title: None, hint: None, allowed_extensions: Vec::new(), filters: Vec::new(),
            max_count: None, multiple: true, default_directory: None, dialog_title: None, disabled: false,
            files: None, default_files: Vec::new(), drop_wire: None, on_drop_files: None, on_drop_rejected: None,
            on_change: None, on_change_typed: None, on_error: None, on_error_typed: None,
        }
    }

    /// Binds Rune file-drop listeners to state type `S` without requiring a drop callback.
    pub fn for_state<S: 'static>(mut self) -> Self { self.drop_wire = Some(make_drop_wire::<S>()); self }
    pub fn title(mut self, title: impl Into<String>) -> Self { self.title = Some(title.into()); self }
    pub fn hint(mut self, hint: impl Into<String>) -> Self { self.hint = Some(hint.into()); self }
    pub fn allowed_extensions(mut self, exts: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        self.allowed_extensions = exts.into_iter().map(|s| normalize_extension(s.as_ref())).collect();
        self
    }
    pub fn filter(mut self, filter: FileFilter) -> Self { self.filters.push(filter); self }
    pub fn max_count(mut self, max: usize) -> Self { self.max_count = Some(max); self }
    pub fn multiple(mut self, multiple: bool) -> Self { self.multiple = multiple; self }
    pub fn default_directory(mut self, dir: impl Into<PathBuf>) -> Self { self.default_directory = Some(dir.into()); self }
    pub fn dialog_title(mut self, title: impl Into<String>) -> Self { self.dialog_title = Some(title.into()); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn files(mut self, files: Vec<PathBuf>) -> Self { self.files = Some(files); self }
    pub fn default_files(mut self, files: Vec<PathBuf>) -> Self { self.default_files = files; self }

    pub fn on_drop_files<S: 'static>(mut self, f: impl Fn(&mut S, &[PathBuf], &mut Tx) + 'static) -> Self {
        let rc: Rc<dyn Fn(&mut S, &[PathBuf], &mut Tx)> = Rc::new(f);
        self.on_drop_files = Some(Rc::new(rc));
        self.drop_wire = Some(make_drop_wire::<S>());
        self
    }

    pub fn on_drop_rejected<S: 'static>(mut self, f: impl Fn(&mut S, &[PathBuf], &mut Tx) + 'static) -> Self {
        let rc: Rc<dyn Fn(&mut S, &[PathBuf], &mut Tx)> = Rc::new(f);
        self.on_drop_rejected = Some(Rc::new(rc));
        self.drop_wire = Some(make_drop_wire::<S>());
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &[PathBuf], &mut Tx) + 'static) -> Self {
        let rc: Rc<dyn Fn(&mut S, &[PathBuf], &mut Tx)> = Rc::new(f);
        self.on_change_typed = Some(Rc::new(rc.clone()));
        self.on_change = Some(Rc::new(move |state, paths, tx| { if let Some(s) = state.cast::<S>() { rc(s, paths, tx); } }));
        self.drop_wire = Some(make_drop_wire::<S>());
        self
    }

    pub fn on_error<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let rc: Rc<dyn Fn(&mut S, &str, &mut Tx)> = Rc::new(f);
        self.on_error_typed = Some(Rc::new(rc.clone()));
        self.on_error = Some(Rc::new(move |state, msg, tx| { if let Some(s) = state.cast::<S>() { rc(s, msg, tx); } }));
        self.drop_wire = Some(make_drop_wire::<S>());
        self
    }

    pub fn hover_state(cx: &UiCtx, key: &str) -> DropHoverState { cx.store().get::<PickerExtraState>(cx.scope(), key).map_or_else(DropHoverState::default, |st| st.hover) }
    pub fn selected_files(cx: &UiCtx, key: &str) -> Vec<PathBuf> { cx.store().get::<Vec<PathBuf>>(cx.scope(), &files_store_key(key)).unwrap_or_default() }
    pub fn error_message(cx: &UiCtx, key: &str) -> Option<String> {
        let dl = cx.locale_ext::<DesktopLocale>();
        cx.store().get::<PickerExtraState>(cx.scope(), key).and_then(|st| st.error.map(|e| e.localize(&dl.file_picker)))
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let (theme, dl, scope, store) = (cx.theme(), cx.locale_ext::<DesktopLocale>(), cx.scope().to_owned(), cx.store().clone());
        let (fl, host) = (&dl.file_picker, cx.host().clone());
        let effective_files = store.resolve_state(&scope, &files_store_key(&self.key), self.files.as_ref(), || self.default_files.clone());
        let extra = store.get_or_insert_with(&scope, &self.key, PickerExtraState::default);

        let title = self.title.as_deref().unwrap_or(&fl.drop_title).to_owned();
        let hint = self.hint.as_deref().unwrap_or(&fl.drop_hint).to_owned();
        let (border_w, border_c, fill_c, icon_c) = match extra.hover {
            DropHoverState::Accepted => (2.0, theme.primary.base, theme.primary.bg, theme.primary.base),
            DropHoverState::Rejected => (2.0, theme.error.base, theme.error.bg, theme.error.base),
            DropHoverState::None if extra.error.is_some() => (1.0, theme.error.border, theme.error.bg, theme.error.base),
            DropHoverState::None => (1.0, theme.color_border, theme.color_fill_alter, theme.primary.base),
        };
        let status_text = if let Some(err) = &extra.error { err.localize(fl) } else if !effective_files.is_empty() { fl.format_selected_files_count(effective_files.len()) } else { String::new() };
        let status_color = if extra.error.is_some() { theme.error.base } else { theme.color_text_secondary };

        let mut zone = col().key(self.key.clone()).w_full().px(16.0).py(20.0).gap(6.0).items_center().radius(theme.border_radius_lg)
            .fill(if self.disabled { theme.color_bg_container_disabled } else { fill_c }).border(border_w, border_c).border_dash(5.0, 4.0).border_layout()
            .child(el().key(format!("{}-icon", self.key)).child(AntIcon::new(&INBOX).size(28.0).color(if self.disabled { theme.color_text_disabled } else { icon_c }).build(cx)))
            .child(text(title).key(format!("{}-title", self.key)).font(theme.font_strong()).color(if self.disabled { theme.color_text_disabled } else { theme.color_text }))
            .child(text(hint).key(format!("{}-hint", self.key)).font(theme.font_sm()).color(theme.color_text_tertiary))
            .child(text(status_text).key(format!("{}-status", self.key)).font(theme.font_sm()).color(status_color));

        if self.disabled { return zone; }

        let eff_max = self.max_count.or(if self.multiple { None } else { Some(1) });
        let controlled = self.files.is_some();
        let opts = build_dialog_options(self.dialog_title.as_deref(), if self.multiple { &fl.choose_files } else { &fl.choose_file }, self.default_directory.as_ref(), self.multiple, &self.filters, &self.allowed_extensions);

        {
            let (s_c, sc_c, k_c, al_c, fl_c, oc_c, oe_c) = (store.clone(), scope.clone(), self.key.clone(), self.allowed_extensions.clone(), fl.clone(), self.on_change.clone(), self.on_error.clone());
            zone = zone.keyboard_focus_only().hover_border(theme.primary.hover).on_press(TxHandler::from_erased(move |state, tx| {
                let (s, sc, k, al, fl, oc, oe) = (s_c.clone(), sc_c.clone(), k_c.clone(), al_c.clone(), fl_c.clone(), oc_c.clone(), oe_c.clone());
                host.request_files(HostState::Access(state), &opts, tx, Box::new(move |st, picked, tx| {
                    apply_picked_paths(st, tx, &s, &sc, &k, &picked, &al, eff_max, controlled, &fl, oc.as_ref(), oe.as_ref());
                }));
            }));
        }

        if let Some(wire) = &self.drop_wire {
            if !self.allowed_extensions.is_empty() {
                let ext_refs: Vec<&str> = self.allowed_extensions.iter().map(String::as_str).collect();
                zone = zone.accepts_extensions(&ext_refs);
            }
            zone = zone
                .on_drop_hover_handler(build_drop_hover(&store, &scope, &self.key, DropHoverState::Accepted))
                .on_drop_rejected_hover_handler(build_drop_hover(&store, &scope, &self.key, DropHoverState::Rejected));
            let cfg = DropWireCtx {
                store, scope, key: self.key.clone(), allowed_extensions: self.allowed_extensions,
                max_count: eff_max, controlled, locale: fl.clone(), on_drop_files: self.on_drop_files,
                on_drop_rejected: self.on_drop_rejected, on_change_typed: self.on_change_typed, on_error_typed: self.on_error_typed,
            };
            zone = wire(zone, &cfg);
        }
        zone
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use antd_primitives::app_root::AntApp;
    use antd_primitives::testing::RuneTestHarness;
    use antd_tokens::locale::AntLocale;

    #[derive(Clone, Default)]
    struct PickerState { files: Vec<PathBuf>, dir: Option<PathBuf>, path_changes: Vec<String>, rejected: Vec<PathBuf>, errors: Vec<String> }

    #[test]
    fn normalize_path_cleans_dot_and_parent_segments() {
        let p = normalize_path(Path::new("/workspace/project/../repo/./src/"));
        let sep = std::path::MAIN_SEPARATOR;
        assert_eq!(p.to_string_lossy(), format!("{sep}workspace{sep}repo{sep}src"));
        assert_eq!(normalize_path(Path::new("a/b/../c/./d")), PathBuf::from(format!("a{sep}c{sep}d")));
    }

    #[test]
    fn headless_host_file_dir_and_path_input_switch_locales_and_normalize() {
        let view = |_s: &PickerState, cx: &UiCtx| {
            let fp = FilePicker::new("fp").multiple(true).allowed_extensions(["rs", "md"])
                .on_change(|st: &mut PickerState, paths, _| st.files = paths.to_vec()).build(cx);
            let dp = DirectoryPicker::new("dp")
                .on_change(|st: &mut PickerState, dir, _| st.dir = dir.map(Path::to_path_buf)).build(cx);
            let pi = PathInput::new("pi").mode(PathPickerMode::Directory)
                .on_change(|st: &mut PickerState, v, _| st.path_changes.push(v.to_owned())).build(cx);
            AntApp::new(col().gap(8.0).child(fp).child(dp).child(pi)).build(cx)
        };
        let mut h = RuneTestHarness::new(PickerState::default(), view, (800.0, 600.0));
        assert!(h.elements().iter().any(|e| e.text.as_deref() == Some(DesktopLocale::en_us().file_picker.browse.as_str())));

        h.host().push_files([PathBuf::from("/tmp/a/../lib.rs"), PathBuf::from("/tmp/README.md")]);
        h.click_key("fp-button");
        assert_eq!(h.state().files.len(), 2);

        h.host().push_folder(PathBuf::from("/workspace/app/../desktop"));
        h.click_key("dp-button");
        assert_eq!(h.state().dir.as_ref(), Some(&normalize_path(Path::new("/workspace/app/../desktop"))));

        h.host().push_folder(PathBuf::from("/workspace/foo/../bar/./baz"));
        h.click_key("pi-browse");
        let expected_norm = normalize_path_str(Path::new("/workspace/foo/../bar/./baz"));
        assert_eq!(h.state().path_changes, vec![expected_norm.clone()]);
        assert!(h.elements().iter().any(|e| e.text.as_deref() == Some(expected_norm.as_str())));

        h.set_locale(AntLocale::zh_cn());
        assert!(h.elements().iter().any(|e| e.text.as_deref() == Some(DesktopLocale::zh_cn().file_picker.browse.as_str())));
    }

    #[test]
    fn drop_zone_drag_hover_disallowed_extension_rejection_and_locale_switch() {
        let view = |_s: &PickerState, cx: &UiCtx| {
            let zone = FileDropZone::new("dz").allowed_extensions(["png", "jpg"])
                .on_drop_files(|st: &mut PickerState, p, _| st.files = p.to_vec())
                .on_drop_rejected(|st: &mut PickerState, r, _| st.rejected = r.to_vec())
                .on_error(|st: &mut PickerState, msg, _| st.errors.push(msg.to_owned()))
                .build(cx);
            AntApp::new(zone).build(cx)
        };
        let mut h = RuneTestHarness::new(PickerState::default(), view, (800.0, 600.0));
        let center = Some(h.find("dz").expect("drop zone rendered"));
        h.runtime_mut().drag_files(vec![PathBuf::from("photo.png")], center);
        h.runtime_mut().frame(1.0 / 60.0);
        assert_eq!(h.runtime().drop_hovered().as_deref(), Some("dz"));
        h.runtime_mut().drag_files(vec![PathBuf::from("malware.exe")], center);
        h.runtime_mut().frame(1.0 / 60.0);
        assert_eq!(h.runtime().drop_rejected_hovered().as_deref(), Some("dz"));
        h.runtime_mut().drop_files(vec![PathBuf::from("malware.exe")], center);
        h.runtime_mut().frame(1.0 / 60.0);
        assert!(h.state().files.is_empty());
        assert_eq!(h.state().rejected, vec![PathBuf::from("malware.exe")]);
        assert!(h.state().errors.last().is_some_and(|e| e.contains("exe")));
        h.set_locale(AntLocale::zh_cn());
        let status = h.elements().into_iter().find(|e| e.key.as_deref() == Some("dz-status")).and_then(|e| e.text).unwrap_or_default();
        assert!(status.contains("不支持") || status.contains("exe"));
    }
}
