//! Pure-Rust desktop host capability traits and zero-popup headless test stub.
//!
//! Decouples file/folder selection, clipboard access, and window-control actions from UI
//! components so widgets remain 100% deterministic and popup-free under headless tests, while
//! allowing real OS integrations to plug in cleanly behind the optional `native-host` feature.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::fmt;
use std::path::PathBuf;
use std::rc::Rc;

/// Extension filter entry passed to [`FileDialogOptions`] (e.g. `("Images", ["png", "jpg"])`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

impl FileFilter {
    /// Creates a named file extension filter.
    pub fn new(
        name: impl Into<String>,
        extensions: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Self {
        Self {
            name: name.into(),
            extensions: extensions
                .into_iter()
                .map(|ext| ext.as_ref().to_owned())
                .collect(),
        }
    }
}

/// Configuration for local file or folder selection requests.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileDialogOptions {
    pub title: Option<String>,
    pub default_directory: Option<PathBuf>,
    pub multiple: bool,
    pub filters: Vec<FileFilter>,
}

impl FileDialogOptions {
    /// Creates default single-selection dialog options with no filters.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the dialog window title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the initial directory shown by the dialog.
    pub fn default_directory(mut self, path: impl Into<PathBuf>) -> Self {
        self.default_directory = Some(path.into());
        self
    }

    /// Allows selecting multiple files when `true`.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Appends a file extension filter.
    pub fn filter(mut self, filter: FileFilter) -> Self {
        self.filters.push(filter);
        self
    }

    /// Appends multiple file extension filters.
    pub fn filters(mut self, filters: impl IntoIterator<Item = FileFilter>) -> Self {
        self.filters.extend(filters);
        self
    }
}

/// Pure-Rust capability for picking local files or folders without hard-coding OS dialogs.
pub trait FileDialogProvider {
    /// Prompts for one or more local files. Returns an empty `Vec` when cancelled or unavailable.
    fn pick_files(&self, options: &FileDialogOptions) -> Vec<PathBuf>;

    /// Prompts for a local directory. Returns `None` when cancelled or unavailable.
    fn pick_folder(&self, options: &FileDialogOptions) -> Option<PathBuf>;
}

/// Pure-Rust capability for reading and writing plain-text clipboard content.
pub trait ClipboardProvider {
    /// Reads plain text from the host clipboard, if available.
    fn read_clipboard_text(&self) -> Option<String>;

    /// Writes plain text to the host clipboard, returning `true` on success.
    fn write_clipboard_text(&self, text: &str) -> bool;
}

/// Structured window management requests emitted by custom titlebars or chrome controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WindowAction {
    Minimize,
    ToggleMaximize,
    Close,
    StartDrag,
}

/// Pure-Rust capability for dispatching structured window-control actions to the host shell.
pub trait WindowControlProvider {
    fn window_action(&self, action: WindowAction);
}

/// Unified desktop host interface combining file dialogs, clipboard, and window controls.
///
/// Any type implementing all three capability traits implements [`DesktopHost`] automatically
/// and can be shared via `Rc<dyn DesktopHost>`.
pub trait DesktopHost: FileDialogProvider + ClipboardProvider + WindowControlProvider {}

impl<T> DesktopHost for T where T: FileDialogProvider + ClipboardProvider + WindowControlProvider {}

/// Zero-allocation deterministic no-op host that never blocks or opens OS dialogs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoopHost;

impl FileDialogProvider for NoopHost {
    fn pick_files(&self, _options: &FileDialogOptions) -> Vec<PathBuf> {
        Vec::new()
    }

    fn pick_folder(&self, _options: &FileDialogOptions) -> Option<PathBuf> {
        None
    }
}

impl ClipboardProvider for NoopHost {
    fn read_clipboard_text(&self) -> Option<String> {
        None
    }

    fn write_clipboard_text(&self, _text: &str) -> bool {
        false
    }
}

impl WindowControlProvider for NoopHost {
    fn window_action(&self, _action: WindowAction) {}
}

#[derive(Default)]
struct HeadlessHostInner {
    file_queue: VecDeque<Vec<PathBuf>>,
    folder_queue: VecDeque<PathBuf>,
    dialog_requests: Vec<FileDialogOptions>,
    clipboard: Option<String>,
    window_actions: Vec<WindowAction>,
}

/// Scriptable, zero-popup in-memory [`DesktopHost`] for deterministic headless UI tests.
///
/// Cloning a [`HeadlessHost`] shares the same underlying queues and recorded action logs
/// (`Rc<RefCell<...>>`), so tests can keep a handle for scripting and assertions while also
/// injecting `Rc::new(host.clone())` as `Rc<dyn DesktopHost>` into `UiCtx`.
#[derive(Clone, Default)]
pub struct HeadlessHost {
    inner: Rc<RefCell<HeadlessHostInner>>,
}

impl fmt::Debug for HeadlessHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let inner = self.inner.borrow();
        f.debug_struct("HeadlessHost")
            .field("queued_file_batches", &inner.file_queue.len())
            .field("queued_folders", &inner.folder_queue.len())
            .field("dialog_requests", &inner.dialog_requests.len())
            .field("has_clipboard", &inner.clipboard.is_some())
            .field("window_actions", &inner.window_actions.len())
            .finish()
    }
}

impl HeadlessHost {
    /// Creates an empty [`HeadlessHost`] with empty selection queues, empty clipboard, and no actions.
    pub fn new() -> Self {
        Self::default()
    }

    /// Enqueues one file-selection response batch (FIFO) returned by [`FileDialogProvider::pick_files`].
    pub fn push_files(&self, paths: impl IntoIterator<Item = impl Into<PathBuf>>) {
        let batch = paths.into_iter().map(Into::into).collect();
        self.inner.borrow_mut().file_queue.push_back(batch);
    }

    /// Builder variant of [`Self::push_files`].
    pub fn with_files(self, paths: impl IntoIterator<Item = impl Into<PathBuf>>) -> Self {
        self.push_files(paths);
        self
    }

    /// Enqueues one folder path (FIFO) returned by [`FileDialogProvider::pick_folder`].
    pub fn push_folder(&self, path: impl Into<PathBuf>) {
        self.inner.borrow_mut().folder_queue.push_back(path.into());
    }

    /// Builder variant of [`Self::push_folder`].
    pub fn with_folder(self, path: impl Into<PathBuf>) -> Self {
        self.push_folder(path);
        self
    }

    /// Clears all queued file and folder responses.
    pub fn clear_file_queues(&self) {
        let mut inner = self.inner.borrow_mut();
        inner.file_queue.clear();
        inner.folder_queue.clear();
    }

    /// Returns a snapshot of all [`FileDialogOptions`] passed to `pick_files` / `pick_folder`.
    pub fn dialog_requests(&self) -> Vec<FileDialogOptions> {
        self.inner.borrow().dialog_requests.clone()
    }

    /// Clears recorded file/folder dialog requests.
    pub fn clear_dialog_requests(&self) {
        self.inner.borrow_mut().dialog_requests.clear();
    }

    /// Returns the current in-memory clipboard text, if any.
    pub fn clipboard_text(&self) -> Option<String> {
        self.inner.borrow().clipboard.clone()
    }

    /// Replaces the in-memory clipboard text.
    pub fn set_clipboard_text(&self, text: impl Into<String>) {
        self.inner.borrow_mut().clipboard = Some(text.into());
    }

    /// Builder variant of [`Self::set_clipboard_text`].
    pub fn with_clipboard_text(self, text: impl Into<String>) -> Self {
        self.set_clipboard_text(text);
        self
    }

    /// Clears the in-memory clipboard.
    pub fn clear_clipboard(&self) {
        self.inner.borrow_mut().clipboard = None;
    }

    /// Returns all [`WindowAction`] values dispatched to this host in order.
    pub fn window_actions(&self) -> Vec<WindowAction> {
        self.inner.borrow().window_actions.clone()
    }

    /// Clears all recorded [`WindowAction`] entries.
    pub fn clear_window_actions(&self) {
        self.inner.borrow_mut().window_actions.clear();
    }
}

impl FileDialogProvider for HeadlessHost {
    fn pick_files(&self, options: &FileDialogOptions) -> Vec<PathBuf> {
        let mut inner = self.inner.borrow_mut();
        inner.dialog_requests.push(options.clone());
        inner.file_queue.pop_front().unwrap_or_default()
    }

    fn pick_folder(&self, options: &FileDialogOptions) -> Option<PathBuf> {
        let mut inner = self.inner.borrow_mut();
        inner.dialog_requests.push(options.clone());
        inner.folder_queue.pop_front()
    }
}

impl ClipboardProvider for HeadlessHost {
    fn read_clipboard_text(&self) -> Option<String> {
        self.inner.borrow().clipboard.clone()
    }

    fn write_clipboard_text(&self, text: &str) -> bool {
        self.inner.borrow_mut().clipboard = Some(text.to_owned());
        true
    }
}

impl WindowControlProvider for HeadlessHost {
    fn window_action(&self, action: WindowAction) {
        self.inner.borrow_mut().window_actions.push(action);
    }
}

/// Optional `native-host` integration boundary for attaching OS file dialogs, clipboard
/// bridges, and native window controls without forcing external OS dependencies into default builds.
#[cfg(feature = "native-host")]
pub mod native {
    use super::*;

    type PickFilesHook = Rc<dyn Fn(&FileDialogOptions) -> Vec<PathBuf>>;
    type PickFolderHook = Rc<dyn Fn(&FileDialogOptions) -> Option<PathBuf>>;
    type ReadClipboardHook = Rc<dyn Fn() -> Option<String>>;
    type WriteClipboardHook = Rc<dyn Fn(&str) -> bool>;
    type WindowActionHook = Rc<dyn Fn(WindowAction)>;

    /// Feature-gated adapter boundary for real desktop host integrations.
    ///
    /// Obeys `#![forbid(unsafe_code)]` and requires zero OS dependencies by default; callers
    /// can plug in native backend closures via builder hooks while keeping unconfigured slots
    /// safely non-blocking.
    #[derive(Clone, Default)]
    pub struct NativeHost {
        on_pick_files: Option<PickFilesHook>,
        on_pick_folder: Option<PickFolderHook>,
        on_read_clipboard: Option<ReadClipboardHook>,
        on_write_clipboard: Option<WriteClipboardHook>,
        on_window_action: Option<WindowActionHook>,
    }

    impl fmt::Debug for NativeHost {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("NativeHost")
                .field("has_pick_files", &self.on_pick_files.is_some())
                .field("has_pick_folder", &self.on_pick_folder.is_some())
                .field("has_read_clipboard", &self.on_read_clipboard.is_some())
                .field("has_write_clipboard", &self.on_write_clipboard.is_some())
                .field("has_window_action", &self.on_window_action.is_some())
                .finish()
        }
    }

    impl NativeHost {
        /// Creates a [`NativeHost`] with no native hooks attached (safe non-blocking fallback).
        pub fn new() -> Self {
            Self::default()
        }

        /// Attaches a native file-picker hook.
        pub fn with_pick_files(
            mut self,
            f: impl Fn(&FileDialogOptions) -> Vec<PathBuf> + 'static,
        ) -> Self {
            self.on_pick_files = Some(Rc::new(f));
            self
        }

        /// Attaches a native folder-picker hook.
        pub fn with_pick_folder(
            mut self,
            f: impl Fn(&FileDialogOptions) -> Option<PathBuf> + 'static,
        ) -> Self {
            self.on_pick_folder = Some(Rc::new(f));
            self
        }

        /// Attaches a native clipboard reader hook.
        pub fn with_read_clipboard(mut self, f: impl Fn() -> Option<String> + 'static) -> Self {
            self.on_read_clipboard = Some(Rc::new(f));
            self
        }

        /// Attaches a native clipboard writer hook.
        pub fn with_write_clipboard(mut self, f: impl Fn(&str) -> bool + 'static) -> Self {
            self.on_write_clipboard = Some(Rc::new(f));
            self
        }

        /// Attaches a native window-control dispatcher hook.
        pub fn with_window_action(mut self, f: impl Fn(WindowAction) + 'static) -> Self {
            self.on_window_action = Some(Rc::new(f));
            self
        }
    }

    impl FileDialogProvider for NativeHost {
        fn pick_files(&self, options: &FileDialogOptions) -> Vec<PathBuf> {
            self.on_pick_files
                .as_ref()
                .map_or_else(Vec::new, |hook| hook(options))
        }

        fn pick_folder(&self, options: &FileDialogOptions) -> Option<PathBuf> {
            self.on_pick_folder
                .as_ref()
                .and_then(|hook| hook(options))
        }
    }

    impl ClipboardProvider for NativeHost {
        fn read_clipboard_text(&self) -> Option<String> {
            self.on_read_clipboard.as_ref().and_then(|hook| hook())
        }

        fn write_clipboard_text(&self, text: &str) -> bool {
            self.on_write_clipboard
                .as_ref()
                .is_some_and(|hook| hook(text))
        }
    }

    impl WindowControlProvider for NativeHost {
        fn window_action(&self, action: WindowAction) {
            if let Some(hook) = &self.on_window_action {
                hook(action);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_file_and_folder_selection_through_trait_object() {
        let host = HeadlessHost::new()
            .with_files(["/assets/avatar.png", "/assets/banner.jpg"])
            .with_files(["/docs/spec.pdf"])
            .with_folder("/workspace/antd-rune");
        let dyn_host: Rc<dyn DesktopHost> = Rc::new(host.clone());

        let img_opts = FileDialogOptions::new()
            .title("Select images")
            .default_directory("/assets")
            .multiple(true)
            .filter(FileFilter::new("Images", ["png", "jpg"]));
        let first = dyn_host.pick_files(&img_opts);
        assert_eq!(
            first,
            vec![
                PathBuf::from("/assets/avatar.png"),
                PathBuf::from("/assets/banner.jpg"),
            ]
        );

        let second = dyn_host.pick_files(&FileDialogOptions::default());
        assert_eq!(second, vec![PathBuf::from("/docs/spec.pdf")]);

        // Exhausted queue returns empty without blocking or spawning OS popups.
        assert!(dyn_host.pick_files(&FileDialogOptions::default()).is_empty());

        let folder_opts = FileDialogOptions::new().title("Pick workspace");
        assert_eq!(
            dyn_host.pick_folder(&folder_opts),
            Some(PathBuf::from("/workspace/antd-rune"))
        );
        assert_eq!(dyn_host.pick_folder(&folder_opts), None);

        let requests = host.dialog_requests();
        assert_eq!(requests.len(), 5);
        assert_eq!(requests[0], img_opts);
        assert_eq!(requests[3], folder_opts);

        host.push_files(["/tmp/stale.txt"]);
        host.clear_file_queues();
        host.clear_dialog_requests();
        assert!(dyn_host.pick_files(&FileDialogOptions::default()).is_empty());
        assert_eq!(host.dialog_requests().len(), 1);
    }

    #[test]
    fn clipboard_roundtrip() {
        let host = HeadlessHost::new();
        let dyn_host: Rc<dyn DesktopHost> = Rc::new(host.clone());

        assert_eq!(dyn_host.read_clipboard_text(), None);
        assert_eq!(host.clipboard_text(), None);

        assert!(dyn_host.write_clipboard_text("antd-rune desktop host"));
        assert_eq!(
            dyn_host.read_clipboard_text().as_deref(),
            Some("antd-rune desktop host")
        );
        assert_eq!(
            host.clipboard_text().as_deref(),
            Some("antd-rune desktop host")
        );

        host.set_clipboard_text("scripted override");
        assert_eq!(
            dyn_host.read_clipboard_text().as_deref(),
            Some("scripted override")
        );

        host.clear_clipboard();
        assert_eq!(dyn_host.read_clipboard_text(), None);
    }

    #[test]
    fn window_control_dispatch_and_capture() {
        let host = HeadlessHost::new();
        let dyn_host: Rc<dyn DesktopHost> = Rc::new(host.clone());

        dyn_host.window_action(WindowAction::Minimize);
        dyn_host.window_action(WindowAction::ToggleMaximize);
        dyn_host.window_action(WindowAction::StartDrag);
        dyn_host.window_action(WindowAction::Close);

        assert_eq!(
            host.window_actions(),
            vec![
                WindowAction::Minimize,
                WindowAction::ToggleMaximize,
                WindowAction::StartDrag,
                WindowAction::Close,
            ]
        );

        host.clear_window_actions();
        assert!(host.window_actions().is_empty());
    }

    #[test]
    fn noop_host_is_deterministic() {
        let host: Rc<dyn DesktopHost> = Rc::new(NoopHost);
        assert!(host.pick_files(&FileDialogOptions::default()).is_empty());
        assert_eq!(host.pick_folder(&FileDialogOptions::default()), None);
        assert_eq!(host.read_clipboard_text(), None);
        assert!(!host.write_clipboard_text("ignored"));
        host.window_action(WindowAction::Close);
    }

    #[cfg(feature = "native-host")]
    #[test]
    fn native_host_boundary_compiles_and_dispatches() {
        use std::cell::Cell;

        let default_native: Rc<dyn DesktopHost> = Rc::new(native::NativeHost::new());
        assert!(default_native
            .pick_files(&FileDialogOptions::default())
            .is_empty());
        assert_eq!(default_native.read_clipboard_text(), None);
        assert!(!default_native.write_clipboard_text("x"));
        default_native.window_action(WindowAction::Minimize);

        let closed = Rc::new(Cell::new(false));
        let closed_ref = Rc::clone(&closed);
        let hooked = native::NativeHost::new()
            .with_pick_files(|_| vec![PathBuf::from("/native/file.rs")])
            .with_window_action(move |act| {
                if act == WindowAction::Close {
                    closed_ref.set(true);
                }
            });
        let hooked_host: Rc<dyn DesktopHost> = Rc::new(hooked);
        assert_eq!(
            hooked_host.pick_files(&FileDialogOptions::default()),
            vec![PathBuf::from("/native/file.rs")]
        );
        hooked_host.window_action(WindowAction::Close);
        assert!(closed.get());
    }
}
