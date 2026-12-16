//! Feature-gated (`native-host`) desktop host implementations backed by Rune's async native
//! file dialogs (`Tx::open_file` / `Tx::open_files` / `Tx::open_folder`), OS drag-and-drop,
//! asynchronous clipboard reads, and GPU `ImageCache` decoding.

#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use rune::{El, ImageCache, Pixels, Tx, Waker};

use super::{
    ClipboardData, ClipboardProvider, FileDialogOptions, FileDialogProvider, FileDropHooks,
    HostState, WindowAction, WindowControlProvider,
};

type PickFilesHook = Rc<dyn Fn(&FileDialogOptions) -> Vec<PathBuf>>;
type PickFolderHook = Rc<dyn Fn(&FileDialogOptions) -> Option<PathBuf>>;
type ReadClipboardHook = Rc<dyn Fn() -> Option<String>>;
type WriteClipboardHook = Rc<dyn Fn(&str) -> bool>;
type WindowActionHook = Rc<dyn Fn(WindowAction)>;

/// Feature-gated synchronous hook adapter for custom desktop shell integrations.
///
/// Obeys `#![forbid(unsafe_code)]` and requires zero OS dependencies by default; callers
/// can plug in custom closures via builder hooks while keeping unconfigured slots non-blocking.
#[derive(Clone, Default)]
pub struct NativeHost {
    on_pick_files: Option<PickFilesHook>,
    on_pick_folder: Option<PickFolderHook>,
    on_read_clipboard: Option<ReadClipboardHook>,
    on_write_clipboard: Option<WriteClipboardHook>,
    on_window_action: Option<WindowActionHook>,
}

impl std::fmt::Debug for NativeHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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

    pub fn with_pick_files(
        mut self,
        f: impl Fn(&FileDialogOptions) -> Vec<PathBuf> + 'static,
    ) -> Self {
        self.on_pick_files = Some(Rc::new(f));
        self
    }

    pub fn with_pick_folder(
        mut self,
        f: impl Fn(&FileDialogOptions) -> Option<PathBuf> + 'static,
    ) -> Self {
        self.on_pick_folder = Some(Rc::new(f));
        self
    }

    pub fn with_read_clipboard(mut self, f: impl Fn() -> Option<String> + 'static) -> Self {
        self.on_read_clipboard = Some(Rc::new(f));
        self
    }

    pub fn with_write_clipboard(mut self, f: impl Fn(&str) -> bool + 'static) -> Self {
        self.on_write_clipboard = Some(Rc::new(f));
        self
    }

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

/// Real OS desktop host powered directly by Rune's async native dialogs, file drop handlers,
/// clipboard reads, and GPU [`ImageCache`] decoding for application state `S`.
pub struct RuneNativeHost<S: 'static> {
    waker: RefCell<Option<Waker>>,
    image_cache: RefCell<Option<ImageCache>>,
    on_window_action: Option<WindowActionHook>,
    _state: PhantomData<fn() -> S>,
}

impl<S: 'static> Default for RuneNativeHost<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S: 'static> std::fmt::Debug for RuneNativeHost<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RuneNativeHost")
            .field("has_waker", &self.waker.borrow().is_some())
            .field("has_image_cache", &self.image_cache.borrow().is_some())
            .finish()
    }
}

impl<S: 'static> RuneNativeHost<S> {
    /// Creates a [`RuneNativeHost`] backed by Rune's native dialogs and image decoder.
    pub fn new() -> Self {
        Self {
            waker: RefCell::new(None),
            image_cache: RefCell::new(None),
            on_window_action: None,
            _state: PhantomData,
        }
    }

    /// Registers the Rune window [`Waker`] (typically from `AppSpec::setup`) so async image
    /// decodes wake the window as soon as thumbnails are ready.
    pub fn set_waker(&self, waker: Waker) {
        *self.waker.borrow_mut() = Some(waker.clone());
        *self.image_cache.borrow_mut() = Some(ImageCache::new(waker));
    }

    /// Attaches a custom native window-control dispatcher hook.
    pub fn with_window_action(mut self, f: impl Fn(WindowAction) + 'static) -> Self {
        self.on_window_action = Some(Rc::new(f));
        self
    }

    fn with_cache<R>(&self, f: impl FnOnce(&ImageCache) -> R) -> R {
        let mut slot = self.image_cache.borrow_mut();
        let cache = slot.get_or_insert_with(|| {
            let wake = self
                .waker
                .borrow()
                .clone()
                .unwrap_or_else(|| Arc::new(|| {}));
            ImageCache::new(wake)
        });
        f(cache)
    }
}

fn to_rune_dialog_options(options: &FileDialogOptions) -> rune::FileDialogOptions {
    let mut ropts = rune::FileDialogOptions {
        title: options.title.clone().unwrap_or_default(),
        directory: options.default_directory.clone(),
        ..Default::default()
    };
    for f in &options.filters {
        let exts: Vec<&str> = f.extensions.iter().map(String::as_str).collect();
        ropts = ropts.filter(&f.name, &exts);
    }
    ropts
}

fn is_supported_image_ext(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| {
            matches!(
                e.to_ascii_lowercase().as_str(),
                "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "svg"
            )
        })
}

fn clipboard_data_from_content(content: &rune::ClipboardContent) -> ClipboardData {
    let text = {
        let trimmed = content.text().trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        }
    };
    ClipboardData {
        text,
        files: content.files().to_vec(),
        image_png: content.image().map(|img| img.png().to_vec()),
    }
}

impl<S: 'static> FileDialogProvider for RuneNativeHost<S> {
    fn pick_files(&self, _options: &FileDialogOptions) -> Vec<PathBuf> {
        Vec::new()
    }

    fn pick_folder(&self, _options: &FileDialogOptions) -> Option<PathBuf> {
        None
    }

    fn request_files(
        &self,
        _state: HostState<'_>,
        options: &FileDialogOptions,
        tx: &mut Tx,
        on_result: Box<dyn FnOnce(HostState<'_>, Vec<PathBuf>, &mut Tx)>,
    ) {
        let ropts = to_rune_dialog_options(options);
        if options.multiple {
            tx.open_files::<S>(ropts, move |s, res, tx| {
                if let Ok(Some(paths)) = res {
                    on_result(HostState::Any(s), paths, tx);
                }
            });
        } else {
            tx.open_file::<S>(ropts, move |s, res, tx| {
                if let Ok(Some(path)) = res {
                    on_result(HostState::Any(s), vec![path], tx);
                }
            });
        }
    }

    fn request_folder(
        &self,
        _state: HostState<'_>,
        options: &FileDialogOptions,
        tx: &mut Tx,
        on_result: Box<dyn FnOnce(HostState<'_>, Option<PathBuf>, &mut Tx)>,
    ) {
        let ropts = to_rune_dialog_options(options);
        tx.open_folder::<S>(ropts, move |s, res, tx| {
            if let Ok(opt) = res {
                on_result(HostState::Any(s), opt, tx);
            }
        });
    }

    fn attach_file_drop(&self, mut el: El, hooks: FileDropHooks) -> El {
        if !hooks.accept_extensions.is_empty() {
            let exts: Vec<&str> = hooks.accept_extensions.iter().map(String::as_str).collect();
            el = el.accepts_extensions(&exts);
        }
        let on_drop = hooks.on_drop;
        el = el.on_drop_files::<S>(move |s, paths, tx| on_drop(HostState::Any(s), paths, tx));
        if let Some(rej) = hooks.on_rejected {
            el = el.on_drop_rejected::<S>(move |s, paths, tx| rej(HostState::Any(s), paths, tx));
        }
        if let Some(hov) = hooks.on_hover {
            el = el.on_drop_hover_handler(rune::BoolHandler::from_erased(move |sa, over, tx| {
                hov(HostState::Access(sa), over, tx);
            }));
        }
        if let Some(rhov) = hooks.on_rejected_hover {
            el = el.on_drop_rejected_hover_handler(rune::BoolHandler::from_erased(
                move |sa, over, tx| rhov(HostState::Access(sa), over, tx),
            ));
        }
        el
    }

    fn load_image_file(&self, path: &Path) -> Option<Pixels> {
        if !path.is_file() || !is_supported_image_ext(path) {
            return None;
        }
        let img = self.with_cache(|c| c.file(path, 320.0, 2.0));
        Some(img.pixels().clone())
    }

    fn load_image_bytes(&self, bytes: &[u8]) -> Option<Pixels> {
        if bytes.is_empty() {
            return None;
        }
        let img = self.with_cache(|c| c.load(bytes.to_vec()));
        Some(img.pixels().clone())
    }
}

impl<S: 'static> ClipboardProvider for RuneNativeHost<S> {
    fn read_clipboard_text(&self) -> Option<String> {
        None
    }

    fn write_clipboard_text(&self, _text: &str) -> bool {
        false
    }

    fn request_clipboard(
        &self,
        _state: HostState<'_>,
        tx: &mut Tx,
        on_result: Box<dyn FnOnce(HostState<'_>, ClipboardData, &mut Tx)>,
    ) {
        tx.read_clipboard_erased(move |sa, content, tx| {
            let data = clipboard_data_from_content(content);
            on_result(HostState::Access(sa), data, tx);
        });
    }

    fn request_write_clipboard(&self, text: &str, tx: &mut Tx) -> bool {
        tx.copy(text);
        true
    }

    fn attach_root_paste(
        &self,
        el: El,
        on_paste: Rc<dyn Fn(HostState<'_>, ClipboardData, &mut Tx)>,
    ) -> El {
        el.on_paste_content::<S>(move |s, content, tx| {
            let data = clipboard_data_from_content(content);
            on_paste(HostState::Any(s), data, tx);
        })
    }
}

impl<S: 'static> WindowControlProvider for RuneNativeHost<S> {
    fn window_action(&self, action: WindowAction) {
        if let Some(hook) = &self.on_window_action {
            hook(action);
        }
    }
}
