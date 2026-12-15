//! Automated headless testing harness, interaction drivers, assertions,
//! 8-way variant matrix runner, and BOM-free `--script` generator for `antd-rune`.

pub mod assertions;
pub mod drivers;
pub mod matrix;
pub mod script;

pub use assertions::MotionCurveSpec;
pub use matrix::{MatrixConfig, MatrixLocale, MatrixReport, MatrixVariant, run_matrix, run_matrix_with};
pub use script::ScriptBuilder;

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use rune::{Cx, DuplicateKey, El, ElementInfo, Env, OverflowWarning, Runtime, Tx};

use crate::app_root::{AntApp, configure_cx};
use crate::context::UiCtx;
use crate::host::HeadlessHost;
use antd_tokens::locale::AntLocale;
use crate::store::WidgetStore;
use antd_tokens::theme::{AntTheme, DensityProfile, ThemeAlgorithm, ThemeConfig};

static NEXT_HARNESS_ID: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static HARNESS_REGISTRY: RefCell<HashMap<String, Box<dyn Any>>> = RefCell::new(HashMap::new());
    static PENDING_HARNESS_KEY: RefCell<Option<String>> = const { RefCell::new(None) };
}

struct PendingKeyGuard;

impl Drop for PendingKeyGuard {
    fn drop(&mut self) {
        PENDING_HARNESS_KEY.with(|cell| {
            *cell.borrow_mut() = None;
        });
    }
}

struct HarnessShared {
    theme_config: ThemeConfig,
    theme_override: Option<AntTheme>,
    locale: AntLocale,
    store: WidgetStore,
    host: Rc<HeadlessHost>,
    wrap_ant_app: bool,
    configure_cx: bool,
}

impl HarnessShared {
    fn is_dark(config: &ThemeConfig) -> bool {
        config.algorithms.contains(&ThemeAlgorithm::Dark)
    }

    fn set_config_dark(config: &mut ThemeConfig, dark: bool) {
        if dark {
            if !config.algorithms.contains(&ThemeAlgorithm::Dark) {
                config.algorithms.push(ThemeAlgorithm::Dark);
            }
        } else {
            config.algorithms.retain(|a| *a != ThemeAlgorithm::Dark);
        }
    }

    fn resolved_theme(&self, viewport_width: f32) -> AntTheme {
        match &self.theme_override {
            Some(theme) => theme.clone().with_viewport(viewport_width),
            None => AntTheme::from_config(&self.theme_config).with_viewport(viewport_width),
        }
    }
}

struct HarnessSlot<S: 'static> {
    shared: RefCell<HarnessShared>,
    view: Rc<dyn Fn(&S, &mut Cx<S>, &UiCtx) -> El>,
}

fn harness_view<S: 'static>(state: &S, cx: &mut Cx<S>) -> El {
    let key = cx
        .window_key()
        .map(str::to_owned)
        .or_else(|| PENDING_HARNESS_KEY.with(|p| p.borrow().clone()))
        .expect("RuneTestHarness window_key missing on Runtime");

    let slot = HARNESS_REGISTRY.with(|reg| {
        let borrow = reg.borrow();
        let entry = borrow
            .get(&key)
            .expect("RuneTestHarness registry entry missing for active Runtime");
        entry
            .downcast_ref::<Rc<HarnessSlot<S>>>()
            .expect("RuneTestHarness state type mismatch")
            .clone()
    });

    // Drop RefCell borrows before invoking user view so nested harnesses stay safe.
    let (theme, locale, store, host, wrap_ant_app, do_configure_cx) = {
        let shared = slot.shared.borrow();
        let vp_w = cx.window_size().0;
        let theme = shared.resolved_theme(vp_w);
        (
            theme,
            shared.locale.clone(),
            shared.store.clone(),
            Rc::clone(&shared.host),
            shared.wrap_ant_app,
            shared.configure_cx,
        )
    };

    if do_configure_cx {
        configure_cx(cx, &theme);
    }

    let ui_cx = UiCtx::new(theme, locale, store.clone(), host);
    let epoch_before = store.current_epoch();
    let body = (slot.view)(state, cx, &ui_cx);

    if wrap_ant_app {
        AntApp::new(body).build(&ui_cx)
    } else {
        if store.current_epoch() == epoch_before {
            let _ = ui_cx.finish_frame();
        }
        body
    }
}

/// Headless automated test harness bundling `rune::Runtime<S>`, `WidgetStore`,
/// `HeadlessHost`, `ThemeConfig`/`AntTheme`, `AntLocale`, and `UiCtx` frame lifecycle.
///
/// ```rust
/// use antd_primitives::prelude::*;
/// use antd_primitives::testing::RuneTestHarness;
/// use rune::{row, text};
///
/// let mut h = RuneTestHarness::new(
///     0usize,
///     |count, ui| {
///         row()
///             .key("counter-btn")
///             .size(120.0, ui.theme().control_height)
///             .keyboard_focus_only()
///             .on_press(|c: &mut usize| *c += 1)
///             .child(text(format!("{}: {count}", ui.locale().common.ok)).key("counter-lbl"))
///     },
///     (400.0, 200.0),
/// );
/// h.click_key("counter-btn");
/// assert_eq!(*h.state(), 1);
/// h.assert_no_sticky_mouse_focus();
/// h.assert_no_duplicate_keys();
/// ```
pub struct RuneTestHarness<S: 'static> {
    rt: Runtime<S>,
    window_key: String,
    slot: Rc<HarnessSlot<S>>,
}

impl<S: 'static> Drop for RuneTestHarness<S> {
    fn drop(&mut self) {
        HARNESS_REGISTRY.with(|reg| {
            reg.borrow_mut().remove(&self.window_key);
        });
    }
}

impl<S: 'static> RuneTestHarness<S> {
    /// Create a harness with default light `ThemeConfig`, `en-US` `AntLocale`,
    /// fresh `WidgetStore`, and fresh `HeadlessHost`, wrapping each frame in `AntApp::new(body).build(&ui_cx)`.
    pub fn new<F>(state: S, view: F, viewport: (f32, f32)) -> Self
    where
        F: Fn(&S, &UiCtx) -> El + 'static,
    {
        Self::with_cx(state, move |s, _cx, ui| view(s, ui), viewport)
    }

    /// Create a harness whose view callback also receives `&mut Cx<S>`.
    pub fn with_cx<F>(state: S, view: F, viewport: (f32, f32)) -> Self
    where
        F: Fn(&S, &mut Cx<S>, &UiCtx) -> El + 'static,
    {
        Self::with_cx_and_config(
            state,
            view,
            viewport,
            ThemeConfig::default(),
            AntLocale::en_us(),
        )
    }

    /// Create a harness with explicit `ThemeConfig` and `AntLocale`.
    pub fn with_config<F>(
        state: S,
        view: F,
        viewport: (f32, f32),
        theme_config: ThemeConfig,
        locale: AntLocale,
    ) -> Self
    where
        F: Fn(&S, &UiCtx) -> El + 'static,
    {
        Self::with_cx_and_config(
            state,
            move |s, _cx, ui| view(s, ui),
            viewport,
            theme_config,
            locale,
        )
    }

    /// Create a harness with explicit `ThemeConfig`, `AntLocale`, and access to `&mut Cx<S>`.
    pub fn with_cx_and_config<F>(
        state: S,
        view: F,
        viewport: (f32, f32),
        theme_config: ThemeConfig,
        locale: AntLocale,
    ) -> Self
    where
        F: Fn(&S, &mut Cx<S>, &UiCtx) -> El + 'static,
    {
        let id = NEXT_HARNESS_ID.fetch_add(1, Ordering::Relaxed);
        let window_key = format!("__antd_rune_harness_{id}");
        let dark = HarnessShared::is_dark(&theme_config);

        let slot = Rc::new(HarnessSlot {
            shared: RefCell::new(HarnessShared {
                theme_config,
                theme_override: None,
                locale,
                store: WidgetStore::new(),
                host: Rc::new(HeadlessHost::new()),
                wrap_ant_app: true,
                configure_cx: true,
            }),
            view: Rc::new(view),
        });

        HARNESS_REGISTRY.with(|reg| {
            reg.borrow_mut()
                .insert(window_key.clone(), Box::new(Rc::clone(&slot)));
        });

        PENDING_HARNESS_KEY.with(|cell| {
            *cell.borrow_mut() = Some(window_key.clone());
        });
        let guard = PendingKeyGuard;

        let mut rt = Runtime::new(state, harness_view::<S>, viewport, Env::default());
        drop(guard);

        rt.set_window_key(Some(&window_key));
        rt.set_system_dark(dark);
        rt.invalidate();
        let _ = rt.frame(0.0);

        Self {
            rt,
            window_key,
            slot,
        }
    }

    /// Advance the runtime by a single frame of `dt` seconds.
    pub fn step(&mut self, dt: f64) -> bool {
        self.rt.frame(dt)
    }

    /// Advance the runtime by `n` frames of `dt` seconds each.
    /// Returns whether the runtime still reports active animations afterward.
    pub fn pump_frames(&mut self, n: usize, dt: f64) -> bool {
        for _ in 0..n {
            let _ = self.rt.frame(dt);
        }
        self.rt.animating()
    }

    /// Force `n` view evaluations (`invalidate` + `frame(dt)`), advancing `WidgetStore`
    /// by `n` epochs even when the UI has no ongoing animations.
    pub fn pump_rendered_frames(&mut self, n: usize, dt: f64) {
        for _ in 0..n {
            self.rt.invalidate();
            let _ = self.rt.frame(dt);
        }
    }

    /// Advance by more than `WidgetStore::grace_epochs()` rendered frames so unmounted
    /// dynamic keys are reclaimed.
    pub fn pump_grace_epochs(&mut self, dt: f64) {
        let count = usize::try_from(self.store().grace_epochs().saturating_add(2))
            .expect("grace_epochs fits in usize");
        self.pump_rendered_frames(count, dt);
    }

    /// Step forward for `secs` seconds using `dt`-sized frames.
    pub fn pump_secs(&mut self, secs: f64, dt: f64) {
        if secs <= 0.0 || dt <= 0.0 {
            return;
        }
        let steps = (secs / dt).ceil().max(1.0) as usize;
        let _ = self.pump_frames(steps, dt);
    }

    /// Step frames of `dt` seconds until `!runtime.animating()` or `max_frames` is reached.
    /// Returns the number of frames stepped.
    pub fn pump_until_idle(&mut self, dt: f64, max_frames: usize) -> usize {
        let mut stepped = 0;
        while stepped < max_frames && self.rt.animating() {
            let _ = self.rt.frame(dt);
            stepped += 1;
        }
        stepped
    }

    /// Finish all active transitions immediately on the Rune runtime.
    pub fn settle_all(&mut self) {
        self.rt.settle_all();
    }

    /// Mark the runtime dirty so the next frame re-evaluates the view.
    pub fn invalidate(&mut self) {
        self.rt.invalidate();
    }

    /// Read-only access to the user state `S`.
    pub fn state(&self) -> &S {
        &self.rt.state
    }

    /// Mutable access to the user state `S`. Automatically marks the runtime dirty
    /// so the next `step` / `pump_frames` renders the updated state.
    pub fn state_mut(&mut self) -> &mut S {
        self.rt.invalidate();
        &mut self.rt.state
    }

    /// Mutate `S` through `Runtime::update` with access to Rune's `Tx`.
    pub fn update_state<R>(&mut self, f: impl FnOnce(&mut S, &mut Tx) -> R) -> R {
        let mut out = None;
        self.rt.update(|s, tx| {
            out = Some(f(s, tx));
        });
        out.expect("Runtime::update invokes closure synchronously")
    }

    /// Access the harness's isolated `WidgetStore` handle.
    pub fn store(&self) -> WidgetStore {
        self.slot.shared.borrow().store.clone()
    }

    /// Access the harness's `HeadlessHost` (to push mock files/clipboard or inspect window actions).
    pub fn host(&self) -> Rc<HeadlessHost> {
        Rc::clone(&self.slot.shared.borrow().host)
    }

    /// Read-only access to the underlying `rune::Runtime<S>`.
    pub fn runtime(&self) -> &Runtime<S> {
        &self.rt
    }

    /// Mutable access to the underlying `rune::Runtime<S>`.
    pub fn runtime_mut(&mut self) -> &mut Runtime<S> {
        &mut self.rt
    }

    /// Return the active `ThemeConfig`.
    pub fn theme_config(&self) -> ThemeConfig {
        self.slot.shared.borrow().theme_config.clone()
    }

    /// Resolve the active `AntTheme` at the current viewport width.
    pub fn theme(&self) -> AntTheme {
        let vp_w = self.rt.viewport().0;
        self.slot.shared.borrow().resolved_theme(vp_w)
    }

    /// Return the active `AntLocale`.
    pub fn locale(&self) -> AntLocale {
        self.slot.shared.borrow().locale.clone()
    }

    /// Return the active viewport dimensions `(width, height)`.
    pub fn viewport(&self) -> (f32, f32) {
        self.rt.viewport()
    }

    /// Replace the `ThemeConfig`, clear any direct `AntTheme` override, sync Rune dark mode,
    /// and re-render a `dt = 0` frame.
    pub fn set_theme_config(&mut self, config: ThemeConfig) {
        let dark = HarnessShared::is_dark(&config);
        {
            let mut shared = self.slot.shared.borrow_mut();
            shared.theme_config = config;
            shared.theme_override = None;
        }
        self.rt.set_system_dark(dark);
        self.rt.invalidate();
        let _ = self.rt.frame(0.0);
    }

    /// Override the resolved `AntTheme` directly (e.g., to toggle `theme.motion = false`),
    /// sync Rune dark mode, and re-render a `dt = 0` frame.
    pub fn set_theme(&mut self, theme: AntTheme) {
        let dark = theme.dark;
        {
            let mut shared = self.slot.shared.borrow_mut();
            shared.theme_override = Some(theme);
        }
        self.rt.set_system_dark(dark);
        self.rt.invalidate();
        let _ = self.rt.frame(0.0);
    }

    /// Switch light vs dark mode on the active theme and re-render at `dt = 0`.
    pub fn set_dark(&mut self, dark: bool) {
        {
            let mut shared = self.slot.shared.borrow_mut();
            HarnessShared::set_config_dark(&mut shared.theme_config, dark);
            if let Some(theme) = &mut shared.theme_override {
                theme.dark = dark;
            }
        }
        self.rt.set_system_dark(dark);
        self.rt.invalidate();
        let _ = self.rt.frame(0.0);
    }

    /// Switch `DensityProfile` on the active theme and re-render at `dt = 0`.
    pub fn set_density(&mut self, density: DensityProfile) {
        {
            let mut shared = self.slot.shared.borrow_mut();
            shared.theme_config.density = Some(density);
            shared.theme_override = None;
        }
        self.rt.invalidate();
        let _ = self.rt.frame(0.0);
    }

    /// Enable or disable `AntTheme::motion` (`reduced motion`) and re-render at `dt = 0`.
    pub fn set_motion(&mut self, motion: bool) {
        {
            let mut shared = self.slot.shared.borrow_mut();
            shared.theme_config.seed.motion = motion;
            if let Some(theme) = &mut shared.theme_override {
                theme.motion = motion;
            }
        }
        self.rt.invalidate();
        let _ = self.rt.frame(0.0);
    }

    /// Replace the active `AntLocale` and re-render at `dt = 0`.
    pub fn set_locale(&mut self, locale: AntLocale) {
        {
            let mut shared = self.slot.shared.borrow_mut();
            shared.locale = locale;
        }
        self.rt.invalidate();
        let _ = self.rt.frame(0.0);
    }

    /// Resize the viewport preserving the current HiDPI scale factor, and re-render at `dt = 0`.
    pub fn set_viewport(&mut self, width: f32, height: f32) {
        let scale = self.rt.window_scale();
        self.set_viewport_with_scale(width, height, scale);
    }

    /// Resize the viewport with an explicit HiDPI scale factor, and re-render at `dt = 0`.
    pub fn set_viewport_with_scale(&mut self, width: f32, height: f32, scale: f32) {
        self.rt.set_viewport((width, height), scale);
        self.rt.invalidate();
        let _ = self.rt.frame(0.0);
    }

    /// Control whether `harness` automatically wraps the view in `AntApp::new(body).build(&ui_cx)`.
    pub fn set_wrap_ant_app(&mut self, wrap: bool) {
        self.slot.shared.borrow_mut().wrap_ant_app = wrap;
        self.rt.invalidate();
        let _ = self.rt.frame(0.0);
    }

    /// Control whether `harness` automatically calls `configure_cx(cx, &theme)` before rendering.
    pub fn set_configure_cx(&mut self, enabled: bool) {
        self.slot.shared.borrow_mut().configure_cx = enabled;
        self.rt.invalidate();
        let _ = self.rt.frame(0.0);
    }

    /// Enable Rune key uniqueness / instability warnings on the underlying runtime.
    pub fn enable_key_warnings(&mut self) {
        self.rt.enable_key_warnings();
    }

    /// Snapshot rendered elements in the current frame.
    pub fn elements(&self) -> Vec<ElementInfo> {
        self.rt.elements()
    }

    /// Find the clickable center coordinates of element `key`.
    pub fn find(&self, key: &str) -> Option<(f32, f32)> {
        self.rt.find(key)
    }

    /// Return the current presented `(rect, opacity)` for `key`.
    pub fn presented(&self, key: &str) -> Option<([f32; 4], f32)> {
        self.rt.presented(key)
    }

    /// Return whether any element currently holds Rune focus.
    pub fn has_focus(&self) -> bool {
        self.rt.has_focus()
    }

    /// Return whether the runtime currently has active animations/transitions.
    pub fn animating(&self) -> bool {
        self.rt.animating()
    }

    /// Return the next scheduled wake delay from the runtime (`None` means 0-FPS idle).
    pub fn next_wake(&self) -> Option<Duration> {
        self.rt.next_wake()
    }

    /// Return duplicate keys recorded on the runtime in the latest frame.
    pub fn duplicate_keys(&self) -> &[DuplicateKey] {
        self.rt.duplicate_keys()
    }

    /// Return layout overflow warnings detected on the runtime.
    pub fn overflow_warnings(&self) -> Vec<OverflowWarning> {
        self.rt.overflow_warnings()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    use crate::host::WindowAction;
    use crate::host::WindowControlProvider;
    use rune::{col, row, text};

    #[derive(Clone, Default)]
    struct CounterState {
        count: usize,
        mount_dynamic: bool,
    }

    #[test]
    fn harness_bundles_ui_ctx_host_store_and_state_erased_events() {
        let mut h = RuneTestHarness::new(
            CounterState::default(),
            |state, ui| {
                if state.mount_dynamic {
                    let _: String =
                        ui.store()
                            .resolve_state("test-scope", "dyn-slot", None::<&String>, || {
                                "42".into()
                            });
                }
                let ok_label = ui.locale().modal.ok_text.clone();
                let mut root = col()
                    .key("root")
                    .padding(16.0)
                    .gap(8.0)
                    .child(
                        row()
                            .key("inc-btn")
                            .padding(8.0)
                            .keyboard_focus_only()
                            .on_press(|s: &mut CounterState| {
                                s.count += 1;
                            })
                            .child(text(format!("{ok_label}: {}", state.count)).key("label")),
                    );
                if state.mount_dynamic {
                    root = root.child(text("dynamic").key("dyn-el"));
                }
                root
            },
            (800.0, 600.0),
        );

        assert_eq!(h.state().count, 0);
        h.click_key("inc-btn");
        assert_eq!(h.state().count, 1);
        h.assert_no_sticky_mouse_focus();
        h.assert_no_duplicate_keys();

        // Host mock clipboard, files, and window action inspection work per-harness.
        h.host().set_clipboard_text("copied-from-test");
        assert_eq!(h.host().clipboard_text().as_deref(), Some("copied-from-test"));
        h.host().push_files(vec![PathBuf::from("demo.txt")]);
        DesktopHostExt::trigger_minimize(&h);
        assert_eq!(h.host().window_actions(), vec![WindowAction::Minimize]);

        // Isolated store GC reclamation when dynamic entry unmounts.
        assert_eq!(h.store().active_entry_count(), 0);
        h.state_mut().mount_dynamic = true;
        h.pump_rendered_frames(1, 1.0 / 60.0);
        assert_eq!(h.store().active_entry_count(), 1);
        h.state_mut().mount_dynamic = false;
        h.pump_grace_epochs(1.0 / 60.0);
        h.assert_store_gc_clean(0);
    }

    struct DesktopHostExt;
    impl DesktopHostExt {
        fn trigger_minimize<S: 'static>(h: &RuneTestHarness<S>) {
            h.host().window_action(WindowAction::Minimize);
        }
    }

    #[test]
    fn harness_locale_density_and_viewport_updates_reconfigure_theme() {
        let mut h = RuneTestHarness::new(
            (),
            |_, ui| text(ui.locale().modal.ok_text.clone()).key("ok-lbl"),
            (1024.0, 768.0),
        );
        assert!(!h.theme().dark);
        assert_eq!(h.locale().modal.ok_text, AntLocale::en_us().modal.ok_text);

        h.set_dark(true);
        h.set_density(DensityProfile::IdeDense);
        h.set_locale(AntLocale::zh_cn());
        h.set_viewport(480.0, 640.0);

        let theme = h.theme();
        assert!(theme.dark);
        assert_eq!(theme.density, DensityProfile::IdeDense);
        assert_eq!(h.locale().modal.ok_text, AntLocale::zh_cn().modal.ok_text);
        assert_eq!(h.viewport(), (480.0, 640.0));
    }
}
