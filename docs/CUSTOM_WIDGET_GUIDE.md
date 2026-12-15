# Authoring Custom Widgets, Themes, Locales & Headless Tests on `antd-primitives`

This guide documents the **zero-internal-coupling extension contract** for building custom desktop and domain widgets on top of **`antd-tokens`**, **`antd-primitives`**, and **`rune`**.

External crates and business packages do **not** need `antd-widgets`, `antd-desktop`, `antd-rune`, or any `pub(crate)` internals. You build directly against the same public context, store, token, locale, and interaction primitives that power `antd-widgets` and `antd-desktop`.

For a live, compile-tested verification of every pattern below, inspect:
- Crate-root doc-test: [crates/antd-primitives/src/lib.rs](../crates/antd-primitives/src/lib.rs)
- Black-box integration contract suite: [crates/antd-primitives/tests/custom_widget_contract.rs](../crates/antd-primitives/tests/custom_widget_contract.rs)

---

## 1. Architecture Overview & Crate Dependencies

`antd-rune` follows a strictly acyclic, five-layer Cargo workspace DAG:

```text
antd-tokens       (color math, 3-tier tokens, DensityProfile, CustomToken, AntLocale, CustomLocale)
     │
     ▼
antd-primitives   (UiCtx, OverlayCollector, WidgetStore, DesktopHost, AntApp, core icons, primitives/*, testing/*)
     │
     ├───────────────────┐
     ▼                   ▼
antd-widgets       antd-desktop         (71 standard components; 6 desktop-native suites)
     │                   │
     └─────────┬─────────┘
               ▼
          antd-pro-kit                  (composite enterprise patterns)
               │
               ▼
           antd-rune                    (umbrella facade crate)
```

### Minimal `Cargo.toml` for Custom Widget Libraries

Depend only on `antd-tokens`, `antd-primitives`, and `rune` in `[dependencies]`, and enable `antd-primitives/testing` in `[dev-dependencies]`:

```toml
[dependencies]
antd-tokens = { path = "../antd-tokens" }       # or workspace = true
antd-primitives = { path = "../antd-primitives" }
rune = { ... }

[dev-dependencies]
antd-primitives = { path = "../antd-primitives", features = ["testing"] }
```

### Universal Widget Contract

Every widget follows two conventions:
1. **Single build signature**: `pub fn build(self, cx: &UiCtx) -> El`. No separate `&AntTheme` or `&mut OverlayLayer` plumbing.
2. **Root app framing**: Window views call `configure_cx(cx, &theme)` once per frame, build a root `UiCtx`, and return `AntApp::new(body).build(&ui)`.

```rust
use std::rc::Rc;
use antd_primitives::prelude::*;
use rune::{Cx, El};

fn view(state: &AppState, cx: &mut Cx<AppState>) -> El {
    let theme = AntTheme::from_config(&state.theme_config).with_viewport(cx.window_size().0);
    configure_cx(cx, &theme);

    let ui = UiCtx::new(
        theme,
        state.locale.clone(),
        state.store.clone(),
        Rc::clone(&state.host), // e.g. Rc::new(antd_primitives::NoopHost)
    );
    let body = render_workspace(state, &ui);
    AntApp::new(body).build(&ui)
}
```

---

## 2. `UiCtx`: Scoping, 4-Tier Overlays & Overlay-Safe `cx.memo`

`UiCtx` carries five lightweight handles across the widget tree:

| Field / Accessor | Purpose |
| :--- | :--- |
| `cx.theme()` / `cx.theme_rc()` | Active resolved `AntTheme` (with live `viewport_width`). |
| `cx.locale()` / `cx.locale_rc()` | Active `AntLocale` + `LocaleExtensions`. |
| `cx.store()` | Window-scoped `WidgetStore` (`Rc<RefCell<...>>`). |
| `cx.host()` | `Rc<dyn DesktopHost>` (`NoopHost`, `HeadlessHost`, or optional `NativeHost`). |
| `cx.scope()` / `cx.scoped_key(k)` | Hierarchical `"a/b"` key prefix isolating `WidgetStore` entries. |

Use `UiCtx::standalone(&theme)` or `UiCtx::standalone_with(&theme, &locale)` only for isolated static unit tests.

### Subtree Derivations

Deriving a child context shares the root `OverlayCollector` and `WidgetStore` while overriding only what changed for that subtree:

- `cx.with_theme(theme)` / `cx.with_theme_rc(rc_theme)`
- `cx.with_locale(locale)` / `cx.with_locale_rc(rc_locale)`
- `cx.with_host(host)`
- `cx.with_scope("route/panel")` — appends `"route/panel"` to `cx.scope()`.
- `cx.with_field_context(FieldScope { status, disabled, size })` — merges form-item status, monotonic `disabled` (`parent.disabled || child.disabled`), and control size (`cx.field_status()`, `cx.field_disabled()`, `cx.field_size()`).
- `ConfigProvider::from_ctx(cx).dark(true).density(DensityProfile::IdeDense).locale(AntLocale::zh_cn()).apply_to_ctx(cx)` (or `.render_ctx(cx, |sub_cx| ...)`) — inherits registered `CustomToken` derivers, `viewport_width`, and locale unless explicitly overridden.

### 4-Tier Overlay Emission

Widgets push floating elements directly onto `cx` instead of returning overlay vectors:

- `cx.push_popup(el)` — dropdowns, selects, tooltips, popovers, context menus (`OverlayTier::Popup`)
- `cx.push_modal(el)` — modals and drawers (`OverlayTier::Modal`)
- `cx.push_notification(el)` — floating notifications (`OverlayTier::Notification`)
- `cx.push_message(el)` — global toast messages (`OverlayTier::Message`)

`AntApp::new(body).build(&cx)` drains all four tiers in deterministic paint & hit-test z-order: `popups -> modals -> notifications -> messages`.

### Memoizing Subtrees Without Dropping Overlays (`cx.memo`)

Never wrap a widget subtree that calls `cx.push_popup` / `cx.push_modal` inside raw `rune::memo(...)`—on cache hits `rune::memo` skips the closure and drops overlays. Always use `cx.memo(id, deps, |sub_cx| ...)`:

```rust
let deps = (
    state.selected_id.clone(),
    cx.locale().lang_tag().to_owned(),
    cx.theme().dark,
    cx.theme().density,
);
let sidebar = cx.memo("workspace-sidebar", deps, |sub_cx| {
    ScopedPicker::new("env", options).build(sub_cx)
});
```

`cx.memo` intercepts emitted overlays into an `OverlaySlice` stored in `WidgetStore`, replays them on cache hits, and keeps nested memo cache entries alive across `finish_frame()` epochs even under `MemoVerifyMode::STRICT`.

---

## 3. `WidgetStore`: Scoped Uncontrolled State & Epoch GC

Widget crates must **never** introduce `thread_local!` or global `OnceLock<Mutex<...>>` caches for widget state. Hold one `WidgetStore` per window/app instance and access it via `cx.store()`, keyed by `(cx.scope(), key, TypeId)`:

- **`resolve_state(scope, key, controlled_opt, default_fn)`**: Unified controlled/uncontrolled resolver.
  - When `controlled_opt` is `Some(val)`, caller state strictly wins: `default_fn` is skipped, `val` is synced into the store so stale internal state cannot override controlled props, and `val.clone()` is returned.
  - When `controlled_opt` is `None`, reads or lazily initializes via `get_or_insert_with`.
- **Frame-Epoch GC**: `AntApp::build(cx)` (or explicit `cx.finish_frame()`) increments `current_epoch` and sweeps unmounted entries whose `last_seen_epoch` aged beyond `DEFAULT_GRACE_EPOCHS` (`4` frames, tunable via `set_grace_epochs`).
- **Keep-Alive Containers**: Call `cx.store().preserve_scope("tabs/keep-alive")` while a mounted subtree is temporarily hidden, and `cx.store().release_scope("tabs/keep-alive")` once it closes so normal GC resumes.
- **Trigger Width Storage**: `PopupFrame::attach_trigger_width_observer` and `store.trigger_width` / `set_trigger_width` store measured trigger widths under an internal wrapper type so they never collide with user `f32` entries at the same `(scope, key)`.

---

## 4. `CustomToken` & `CustomLocale`

### Deriving Typed Design Tokens (`CustomToken`)

Implement `CustomToken` to derive light/dark surfaces, accents, radii, and density-aware metrics from `&AntTheme`:

```rust
use antd_primitives::{mix, prelude::*};
use rune::Color;

#[derive(Clone, Debug, PartialEq)]
struct ScopedPickerTokens {
    accent: Color,
    selected_bg: Color,
    surface: Color,
    badge_bg: Color,
    row_height: f32,
    popup_radius: f32,
}

impl CustomToken for ScopedPickerTokens {
    fn derive(theme: &AntTheme) -> Self {
        let surface = if theme.dark {
            theme.color_bg_elevated
        } else {
            theme.color_bg_container
        };
        let badge_bg = if theme.dark {
            mix(theme.primary.bg, theme.color_bg_elevated, 0.35)
        } else {
            theme.primary.bg
        };
        Self {
            accent: theme.primary.base,
            selected_bg: theme.primary.bg,
            surface,
            badge_bg,
            row_height: theme.control_height,
            popup_radius: theme.border_radius_lg,
        }
    }
}
```

- Pre-register once on `ThemeConfig::register_token::<T>()` or `ConfigProvider::register_token::<T>()` so `AntTheme::from_config` derives and caches `Rc<T>` once per theme resolution (`ConfigProvider::from_theme` / `from_ctx` preserves registered derivers automatically).
- Read inside any widget via `cx.theme_ext::<ScopedPickerTokens>()` (or `theme.ext::<ScopedPickerTokens>()`). Unregistered tokens safely fall back to `T::derive(theme)`.
- Respect **`DensityProfile`** (`Standard` 32px, `Compact` 28px, `DesktopCompact` 26px, `IdeDense` 24px) by deriving heights/padding from `theme.control_height` / `theme.padding_*`, and format tabular telemetry/counters with `theme.font_tabular(size)` (`'tnum' 1`).

### Deriving & Overriding Localized Copy (`CustomLocale`)

Implement `CustomLocale` so your widget automatically translates when `AntLocale` switches between `en-US` and `zh-CN` (or custom tags), while still allowing caller overrides:

```rust
use antd_primitives::locale::is_zh_cn_tag;
use antd_primitives::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
struct ScopedPickerLocale {
    placeholder: String,
    empty_text: String,
    clear_label: String,
}

impl CustomLocale for ScopedPickerLocale {
    fn for_locale(lang_tag: &str) -> Self {
        if is_zh_cn_tag(lang_tag) {
            Self {
                placeholder: "请选择作用域".into(),
                empty_text: "暂无可选项".into(),
                clear_label: "清除选择".into(),
            }
        } else {
            Self {
                placeholder: "Select scope".into(),
                empty_text: "No options".into(),
                clear_label: "Clear selection".into(),
            }
        }
    }
}
```

- **Lazy `Option<String>` rule**: Store customizable default copy on widget builders as `Option<String>` (`None` by default in `::new()`), and resolve lazily inside `.build(cx)` via `cx.locale_ext::<ScopedPickerLocale>()` so runtime locale toggles take effect immediately:

```rust
let loc = cx.locale_ext::<ScopedPickerLocale>();
let placeholder = self.placeholder.unwrap_or_else(|| loc.placeholder.clone());
```

- **Caller override**: Applications override a single field or supply additional languages using `AntLocale::zh_cn().with_ext(custom_pack)` paired with `ConfigProvider::locale(...)` or `cx.with_locale(...)`.

---

## 5. Building Compliant Widgets with `primitives/*`

### Complete Pattern: `FieldChrome` + `PopupFrame` + `SelectionModel` + 3-Tier Slots

Below is the canonical structure of an interactive, keyboard-accessible custom picker using zero private internals:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopedPickerPart {
    Trigger,
    Prefix,
    ValueText,
    Suffix,
    Popup,
    OptionRow,
}

pub struct ScopedPicker {
    key: String,
    options: Vec<Slot>,
    variant: Variant,
    placeholder: Option<String>,
    prefix_icon: Option<IconSource>,
    parts: PartModifiers<ScopedPickerPart>,
}

impl ScopedPicker {
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let tokens = cx.theme_ext::<ScopedPickerTokens>();
        let loc = cx.locale_ext::<ScopedPickerLocale>();
        let placeholder = self.placeholder.unwrap_or_else(|| loc.placeholder.clone());

        let ctrl = PopupTriggerController::new(&self.key).mode(PopupTriggerMode::Click);
        let is_open = ctrl.is_open(cx, None);
        let selection: SelectionModel = cx.store().resolve_state(
            cx.scope(),
            &format!("{}/sel", self.key),
            None,
            SelectionModel::single,
        );
        let selected_idx = selection.selected().iter().next().copied();

        let trigger_key = format!("{}/trigger", self.key);
        let mut trigger = row()
            .key(trigger_key.clone())
            .w_fit() // Hug content so anchored_fit aligns accurately
            .h(theme.control_height)
            .px(FieldChrome::default_pad_x(theme.component_size))
            .gap(6.0)
            .center_y()
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only(); // Never leave sticky focus after mouse clicks

        if let Some(icon) = self.prefix_icon {
            trigger = trigger.child(
                AntIcon::new(icon).size(14.0).color(tokens.accent).build(cx),
            );
        }
        let label_el = match selected_idx.and_then(|i| self.options.get(i)) {
            Some(slot) => slot.render_el(cx),
            None => text(placeholder).font(theme.font_base()).color(theme.color_text_placeholder),
        };
        trigger = trigger
            .child(self.parts.apply_part(ScopedPickerPart::ValueText, label_el, theme))
            .child(AntIcon::new(&antd_primitives::icons::DOWN).size(12.0).color(theme.color_text_quaternary).build(cx));

        trigger = PopupFrame::attach_trigger_width_observer(trigger, cx, &trigger_key, is_open);
        trigger = ctrl.attach_trigger(cx, trigger, is_open, false);
        trigger = FieldChrome::new(&trigger_key)
            .variant(self.variant)
            .focused(is_open)
            .track_focus_within(false)
            .apply(trigger, cx);
        let trigger = self.parts.apply_part(ScopedPickerPart::Trigger, trigger, theme);

        if is_open {
            let close = ctrl.close_handler(cx, false, None);
            let scrim = el()
                .key(format!("{}/scrim", self.key))
                .role("none")
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .on_press(close.clone());
            cx.push_popup(scrim);

            let mut popup = PopupFrame::new(format!("{}/popup", self.key), &trigger_key)
                .width_mode(PopupWidthMode::MinTrigger)
                .radius(tokens.popup_radius)
                .bg(tokens.surface)
                .focus_return(&trigger_key)
                .preserve_focus_on_press(true)
                .on_close(close);
            for (idx, opt) in self.options.iter().enumerate() {
                let row_el = row()
                    .key(format!("{}/opt-{idx}", self.key))
                    .w_full()
                    .h(theme.control_height)
                    .px(8.0)
                    .center_y()
                    .preserve_focus_on_press(true)
                    .keyboard_focus_only()
                    .child(opt.render_el(cx));
                popup = popup.child(self.parts.apply_part(ScopedPickerPart::OptionRow, row_el, theme));
            }
            cx.push_popup(self.parts.apply_part(ScopedPickerPart::Popup, popup.build(cx), theme));
        }

        self.parts.apply_root(trigger, theme)
    }
}
```

### Primitive Quick Reference

| Primitive | Responsibility & Key Rules |
| :--- | :--- |
| **`FieldChrome`** | Applies 4 Ant Design variants (`Outlined`, `Filled`, `Underlined`, `Borderless`), `ValidateStatus`, `disabled`, and `WidgetStore`-backed `focus_within` (`Filled` flips to `color_bg_container` + 1px border without an outer halo; `Underlined` has `0.0` radius and bottom-only border). Use `.apply(el, cx)` or `.shell(child, cx)`. |
| **`PopupFrame` & `PopupTriggerController`** | Anchored elevated card (`color_bg_elevated`, `border_radius_lg`, `box_shadow_secondary`, dark-mode hairline border, 12-way `Placement`, directional motion, `.focus_return`, `.on_close`). Pair with `PopupFrame::attach_trigger_width_observer` + `.w_fit()` triggers, `PopupWidthMode::MinTrigger` / `MatchTrigger`, and `wrap_popup_hover_bridge` for hover menus. Put `.preserve_focus_on_press(true)` on popup rows/search controls so multi-frame clicks never blur mid-press (never add it to standalone toggle icons). |
| **`SelectionModel`** | Headless `Single` / `Multiple` selection state machine with `click(idx, mods, is_disabled)`, `handle_key` (`Up`/`Down`/`Home`/`End`/`PageUp`/`PageDown`, `Shift` range, `Ctrl/Cmd+A`, `Space`, `Enter`), and timed prefix `typeahead_char`, skipping disabled items automatically. |
| **`DragSession`** | Zero-drift 1-D (`horizontal`, `vertical`) and 2-D (`step_2d`) drag helper. Snapshots start state on `Phase::Down` inside Rune's `Drag` scratch (`d.data` / `d.set_data_rect`), computes targets from start + travel or `d.x / d.w`, and emits `DragOutcome::Cancelled(saved_start)` on `Escape` (`d.cancelled()`) without closing enclosing popups. |
| **`MotionPrimitives` & `wave`** | Fixed-topology non-overshooting transitions: `popup_transition`, `modal_transition`, `drawer_transition`, `animated_disclosure_box` (dual-axis `.clip_soft(0.0)` + `.frame_motion(Anim::INSTANT)` on inner wrapper), `slide_anim`, `hover_anim`, `sync_picker_open_motion`, and `wave::trigger_ctx` / `wave::overlay` (soft diffused `.shadow_outside()` pulse). Every helper collapses cleanly when `theme.motion == false` and settles to 0-FPS idle (`next_wake() == None`). |
| **`ConcentricRing` & `CircularArc`** | Never use `.border(...)` on circular rings (aliases thin circles). Use `ConcentricRing` (even-parity borderless disks + `inner_over` `alpha_over` blending) and `CircularArc` (analytic 4× RGSS WGSL `sd_arc`, `clock = false` for 0-FPS static idle). |
| **`IconSource` & `AntIcon`** | Accepts `&'static Icon` (built-in `antd_primitives::icons::*`), runtime `OwnedIcon` / `Arc<Icon>`, sanitized `IconSource::from_restricted_svg`, or `IconSource::custom(|cx, size, color| ...)`. Never hand-author official Ant icon paths; preserve two-tone colors with `AntIcon::two_tone`. |
| **`Slot` & `PartModifiers<P>`** | `Slot` accepts `impl Into<Slot>` strings or `Slot::render(|cx| -> El).with_search_text(...)` for searchable/accessible rich labels. `PartModifiers<P>` defaults to empty `Vec`s (zero heap allocation) and lets callers customize `.map_root` and `.map_part(P::Variant, ...)` without breaking built-in tokens. |
| **`.keyboard_focus_only()` & `DesktopHost`** | Attach `.keyboard_focus_only()` to clickable triggers/items so mouse clicks never leave sticky focus rings while `Tab` navigation still shows the 3px `genFocusOutline` ring. Route file dialogs, clipboard, and window actions solely through `cx.host()`. |

---

## 6. Automated Headless Testing & DX12 Visual Verification

Enable `features = ["testing"]` on `antd-primitives` in `[dev-dependencies]` to run deterministic multi-frame tests without spawning an OS window.

### Headless Contract Suite with `RuneTestHarness`

```rust
use antd_primitives::prelude::*;
use antd_primitives::testing::{MotionCurveSpec, RuneTestHarness, assertions, run_matrix};
use rune::Key;

#[test]
fn picker_contract() {
    let mut h = RuneTestHarness::new(
        (),
        |_, ui| ScopedPicker::new("pick", demo_options()).build(ui),
        (800.0, 500.0),
    );
    h.runtime_mut().set_tab_visits_controls(true);

    // 1. Multi-frame pointer press-hold without sticky mouse focus
    h.click_key("pick/trigger");
    h.assert_no_sticky_mouse_focus();
    h.assert_motion_curve_and_zero_fps_idle("pick/popup", 1.0 / 60.0, 0.70);

    h.press_hold_release("pick/opt-1", 4, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    h.assert_no_sticky_mouse_focus();

    // 2. Keyboard open + Escape dismissal returns focus to trigger
    h.press_key(Key::Tab);
    h.press_key(Key::Enter);
    h.pump_until_idle(1.0 / 60.0, 30);
    h.press_key(Key::Escape);
    h.pump_until_idle(1.0 / 60.0, 30);
    h.assert_focus_returned("pick/trigger");

    // 3. 8-way Light/Dark x Standard/IdeDense x en-US/zh-CN matrix
    let report = run_matrix(
        (960.0, 640.0),
        || (),
        |_, ui| ScopedPicker::new("pick", demo_options()).build(ui),
        |harness, variant| {
            assertions::assert_no_duplicate_keys(harness.runtime());
            let _ = variant;
        },
    );
    assert_eq!(report.variants.len(), 8);
}
```

Key `RuneTestHarness` capabilities:
- **Live configuration**: `set_dark`, `set_density`, `set_motion`, `set_locale`, `set_viewport`, `set_theme_config`.
- **Multi-frame drivers**: `click_key`, `press_hold_release`, `drag_key`, `drag_and_cancel_with_escape`, `hover_bridge`, `press_key`, `type_text`, `right_click_key`.
- **Contract assertions**: `assert_no_duplicate_keys`, `assert_no_sticky_mouse_focus`, `assert_focus_returned`, `assert_motion_curve_and_zero_fps_idle`, `assert_motion_and_reduced_motion`, `assert_store_gc_clean` (paired with `pump_grace_epochs`).
- **Isolated capabilities**: `h.host()` (`HeadlessHost`) and `h.store()` (`WidgetStore`).

### Generating BOM-Free `--script` JSON & DX12 GPU Filmstrips (`--snap` / `--strip`)

Headless runtime tests verify DOM geometry, focus, GC, and animation curves, while real DX12 captures catch shader, gamma, clipping, and font-fallback regressions. Use `ScriptBuilder` to generate BOM-free UTF-8 `{"events": [...]}` payloads (preventing PowerShell UTF-8 BOM JSON parse failures):

```rust
use antd_primitives::testing::ScriptBuilder;

let mut sb = ScriptBuilder::new();
sb.move_to("pick/trigger")
    .click("pick/trigger")
    .wait(0.25)
    .click_hold("pick/opt-1", 0.08)
    .mark("picked")
    .key("Tab")
    .key("Enter")
    .key("Escape")
    .mark("closed");
sb.write_utf8_no_bom("target/picker_script.json").unwrap();
```

Build your Rune binary with `--profile test-quick` (plus `--features dev-knobs` for `antd-gallery`) so you never lock or overwrite a running `debug` binary, then capture a still PNG or motion filmstrip:

```powershell
# 1. Build safely without touching target/debug
cargo build -p my-app --profile test-quick
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# 2. Capture a still DX12 snapshot
& ".\target\test-quick\my-app.exe" --size 1280x900 --snap "snaps\custom_widget.png"

# 3. Capture a cropped motion filmstrip driven by ScriptBuilder JSON
& ".\target\test-quick\my-app.exe" --scene custom-widget --size 1280x820 `
    --script "target\picker_script.json" --start 0.10 --fps 30 --frames 24 --cols 4 `
    --strip "snaps\custom_widget_strip.png" --crop "16,16,320,240"
```

When diagnosing sub-pixel edges, gradients, or rounded-corner clipping, upscale cropped strips 2×–4× with nearest-neighbor sampling (`Image.NEAREST`) in Python Pillow and inspect the PNG directly.

---

## 7. Pre-Submission Checklist

- Zero imports from `antd_widgets`, `antd_desktop`, or `antd_rune` inside low-level extension crates.
- Zero `unsafe` (`#![forbid(unsafe_code)]`), zero `thread_local!` caches, and zero compiler warnings under `cargo check --workspace --all-targets`.
- Every `.rs` source and test file stays strictly under **800 lines**.
- Passes:
  - `cargo check -p antd-primitives --no-default-features`
  - `cargo test -p antd-primitives --no-default-features`
  - `cargo test -p antd-primitives --features testing --test custom_widget_contract`
  - `cargo test --workspace --doc`
