# Migrating from React `antd` to `antd-rune`

This guide maps **Ant Design (v5 / v6)** React/JSX patterns to **`antd-rune`** on **`anomalyco/rune`**, applying a desktop-first, state-owned native architecture.

Instead of React hooks (`useState`, `useEffect`, `useContext`), virtual DOM diffing, and DOM portals, `antd-rune` gives you **one owned `State` struct**, **one `view(&S, &mut Cx<S>) -> El` function**, **a unified `UiCtx` carrying theme/locale/store/host**, **window-scoped `WidgetStore` state**, and **`AntApp::new(body).build(&cx)`** wrapping overlays and feedback layers.

---

## 1. `<ConfigProvider>` & `theme.useToken()` -> `ConfigProvider`, `UiCtx` & `CustomToken`

### React (`antd`)

```tsx
import { ConfigProvider, theme } from 'antd';

export function App() {
  return (
    <ConfigProvider
      locale={zhCN}
      theme={{
        algorithm: [theme.darkAlgorithm, theme.compactAlgorithm],
        token: { colorPrimary: '#722ED1', borderRadius: 8 },
        components: { Table: { headerBg: '#1d1d1d' } },
      }}
    >
      <Page />
    </ConfigProvider>
  );
}
```

### Rust (`antd-rune`)

`ConfigProvider` synchronously resolves the three-tier token hierarchy (`SeedToken` -> `MapToken` -> `AliasToken` + `ResolvedComponentTokens`) into an immutable `AntTheme`. Bundle that resolved `AntTheme`, active `AntLocale`, window `WidgetStore`, and `Rc<dyn DesktopHost>` into a single `UiCtx`, then pass `&ui` everywhere:

```rust
use std::rc::Rc;
use antd_rune::prelude::*;

#[derive(Clone, Debug)]
struct AppChromeTokens {
    hero_bg: Color,
    control_height: f32,
}

impl CustomToken for AppChromeTokens {
    fn derive(theme: &AntTheme) -> Self {
        Self {
            hero_bg: if theme.dark { theme.color_bg_elevated } else { theme.primary.bg },
            control_height: theme.control_height,
        }
    }
}

fn build_theme(viewport_width: f32) -> AntTheme {
    ConfigProvider::new()
        .primary(PresetColor::Purple.seed())
        .dark(true)
        .density(DensityProfile::IdeDense) // Standard 32px / Compact 28px / DesktopCompact 26px / IdeDense 24px
        .border_radius(8.0)
        .components(|c| {
            c.table_header_bg = Some(hex(0x1D1D1D));
        })
        .register_token::<AppChromeTokens>()
        .resolve()
        .with_viewport(viewport_width)
}

fn view(s: &MyState, cx: &mut rune::Cx<MyState>) -> rune::El {
    let theme = build_theme(cx.window_size().0);
    configure_cx(cx, &theme);

    let ui = UiCtx::new(theme, s.locale.clone(), s.store.clone(), Rc::clone(&s.host));
    let tokens = ui.theme_ext::<AppChromeTokens>();
    let body = Button::new("Save").primary().build(&ui);
    let _ = tokens.hero_bg;

    AntApp::new(body).build(&ui)
}
```

Every component — inline widgets and overlay/popup widgets alike — shares the single `.build(&ui)` signature. No separate `OverlayLayer` plumbing is required in app code.

### Scoped Overrides & `DensityProfile`

To override tokens, `DensityProfile`, or locale for a subtree (similar to a nested `<ConfigProvider>`), derive a child `UiCtx` with `ConfigProvider::from_ctx(&ui)`:

```rust
let local_cx = ConfigProvider::from_ctx(&ui)
    .dark(true)
    .density(DensityProfile::IdeDense)
    .locale(AntLocale::en_us())
    .register_token::<AppChromeTokens>()
    .apply_to_ctx(&ui);

let dense_btn = Button::new("Dense IDE").primary().build(&local_cx);
// Use `local_cx.theme().font_tabular(size)` for monospace/tabular metric counters.
```

---

## 2. `<App>`, `message` & `notification` -> `AntApp` + `AppFeedback`

### React (`antd`)

```tsx
const { message, notification } = App.useApp();
message.success('Saved');
notification.info({ message: 'Synced', description: 'Cluster ready.' });
```

### Rust (`antd-rune`)

Keep `AppFeedback` (or standalone `MessageState` / `NotificationState`) on your `State` struct, register its overlay rendering against `&ui`, advance its timers in `AppSpec::poll`, and wrap your root tree with `AntApp::new(body).build(&ui)`:

```rust
struct MyState {
    locale: AntLocale,
    store: WidgetStore,
    host: Rc<dyn DesktopHost>,
    feedback: AppFeedback,
}

fn view(s: &MyState, cx: &mut rune::Cx<MyState>) -> rune::El {
    let theme = AntTheme::light().with_viewport(cx.window_size().0);
    configure_cx(cx, &theme);
    let ui = UiCtx::new(theme, s.locale.clone(), s.store.clone(), Rc::clone(&s.host));

    s.feedback.render(
        &ui,
        |st: &mut MyState, id| st.feedback.message.dismiss(id),
        |st: &mut MyState, id| st.feedback.notification.dismiss(id),
        |st: &mut MyState, _| st.feedback.close_modal(),
    );

    let save_btn = Button::new("Save")
        .primary()
        .on_press_tx(|st: &mut MyState, tx| {
            st.feedback.message.push_timed(NoticeKind::Success, "Saved", tx);
            st.feedback.notification.open(NoticeKind::Info, "Synced", "Cluster ready.");
        })
        .build(&ui);

    AntApp::new(save_btn).build(&ui)
}
```

In `AppSpec`, wire `poll: Some(|st, now, tx| st.feedback.tick(now, tx))` so toast auto-dismissal wakes cleanly at 0 FPS when idle.

---

## 3. `AntLocale` & `CustomLocale` (Live Runtime Switching)

### React (`antd`)

```tsx
import zhCN from 'antd/locale/zh_CN';
import enUS from 'antd/locale/en_US';
<ConfigProvider locale={isZh ? zhCN : enUS}>...</ConfigProvider>
```

### Rust (`antd-rune`)

Built-in widgets (`Empty`, `Pagination`, `Table`, `DatePicker`, `Modal`, `Popconfirm`, `Transfer`, `Select`, etc.) automatically read `cx.locale()` (`AntLocale::zh_cn()`, `AntLocale::en_us()`, or `AntLocale::from_lang_tag(tag)`). Attach your application's own localized strings via `CustomLocale`:

```rust
#[derive(Clone, Debug)]
struct MyShellLocale {
    nav_title: &'static str,
    toggle_label: &'static str,
}

impl CustomLocale for MyShellLocale {
    fn for_locale(lang_tag: &str) -> Self {
        if is_zh_cn_tag(lang_tag) {
            Self { nav_title: "组件总览", toggle_label: "English" }
        } else {
            Self { nav_title: "Components", toggle_label: "中文" }
        }
    }
}

let locale = AntLocale::zh_cn().with_ext(MyShellLocale::for_locale("zh-CN"));
let shell_loc = ui.locale_ext::<MyShellLocale>();
```

Because `CustomLocale` participates in `ui.memo(...)` dependency keys cleanly (e.g. passing `ui.locale().lang_tag().to_owned()` in the memo dependency key), switching `s.locale` updates both built-in widget copy and cached application chrome in a single frame.

---

## 4. Window-Scoped `WidgetStore` & `UiCtx::memo`

In React, uncontrolled component state lives in component hooks (`useState`) and vanishes on unmount. In `antd-rune`, uncontrolled widget state, layout measurements, and demo caches live in the window's `WidgetStore` (instead of global `thread_local!` caches), scoped via `ui.with_scope("route/settings")` and automatically reclaimed by epoch GC after `DEFAULT_GRACE_EPOCHS` (`4`) unaccessed frames:

```rust
let doc_cx = ui.with_scope("doc/button");
let active: bool = doc_cx
    .store()
    .resolve_state(doc_cx.scope(), "loading", None, || false);

// Cache expensive subtrees while preserving reactive updates when deps change:
let dep_key = (s.active_doc.as_str(), ui.locale().lang_tag().to_owned(), theme.dark);
let sider = ui.memo("sider-menu", dep_key, |sub_cx| {
    Menu::new("sider", items).build(sub_cx)
});
```

Use `ui.store().preserve_scope("tabs/keep-alive")` and `ui.store().release_scope("tabs/keep-alive")` when hiding mounted tabs that should retain internal state while unrendered. For scroll-spy `Anchor`, bind the scroll container with the same scoped `UiCtx` passed to `Anchor::new(...)` (e.g. `Anchor::bind_viewport(&doc_cx, anchor_id, scroll_body)`).

---

## 5. Controlled Inputs, Forms & Extensible Primitives (`IconSource`, `Slot`, `PartModifiers`)

### Text Inputs & Form Validation

Rune owns cursor/IME buffers (`rune::TextEdit`) inside `State`:

```rust
Form::new()
    .layout(FormLayout::Vertical)
    .item(
        FormItem::new(
            "title-item",
            Input::new("title", &s.title)
                .allow_clear(true)
                .on_edit(|st: &mut MyState| &mut st.title)
                .build(&ui),
        )
        .label("Order Title")
        .required(true)
        .error(s.title_error.as_deref()) // colors with theme.error.base + role("alert")
        .build(&ui),
    )
    .build(&ui)
```

### Overlays, `Spin`, & Interactive Panels

All overlay components mount directly onto `ui` with `.build(&ui)`:

```rust
Modal::new("confirm-modal", s.modal_open, "Deploy Release?", body)
    .ok_text("Deploy")
    .focus_return("open-deploy-btn")
    .on_cancel(|st: &mut MyState, _| st.modal_open = false)
    .on_ok(|st: &mut MyState, tx| {
        st.modal_open = false;
        st.feedback.message.push_timed(NoticeKind::Success, "Deployed", tx);
    })
    .build(&ui);

// `Spin` uses uniform `.content(...)` and `.fullscreen(true)` builders with `.build(&ui)`:
let guarded_card = Spin::new()
    .spinning(s.loading)
    .content(card_el)
    .build(&ui);
```

### `IconSource`, `Slot`, and `PartModifiers`

- **`IconSource`**: Buttons and menu items accept `impl Into<IconSource>` — pass `&icons::SETTING` directly, or use `IconSource::svg(...)`, `IconSource::from_restricted_svg(...)`, or `IconSource::custom(|cx, size, color| ...)`.
- **`Slot`**: Defer custom child rendering until evaluated under the local `UiCtx` (`Slot::render(|scx| ...)`), preserving custom search text via `.with_search_text(...)` and realizing with `.render_el(&local_cx)`.
- **`PartModifiers`**: Customize semantic subparts without breaking built-in styles or tokens:

```rust
Button::new("Settings")
    .key("settings-btn")
    .icon(&icons::SETTING)
    .parts(PartModifiers::<ButtonPart>::new().map_root(|node, t| {
        node.border(1.5, t.primary.base)
    }))
    .build(&local_cx)
```

---

## 6. `<Table>` Sorting, Row Selection & Cell Popups

`TableColumn::custom` receives `cell_cx: &UiCtx`, so row-level `Popconfirm`, `Tooltip`, and `Dropdown` widgets call `.build(cell_cx)` directly:

```rust
let actions_col = TableColumn::custom("actions", "Actions", ColumnWidth::Fixed(148.0), |row: &WorkOrder, _, cell_cx| {
    let row_id = row.id.clone();
    Popconfirm::new(
        format!("del-{row_id}"),
        s.delete_confirm_id.as_deref() == Some(row_id.as_str()),
        format!("Delete {row_id}?"),
        Button::new("Delete").key(format!("del-btn-{row_id}")).danger(true).link().build(cell_cx),
    )
    .focus_return(format!("del-btn-{row_id}"))
    .on_confirm(|st: &mut MyState, _| { /* delete row */ })
    .on_cancel(|st: &mut MyState, _| st.delete_confirm_id = None)
    .build(cell_cx)
});

Table::new("orders", columns, &visible_rows, |row| row.id.clone())
    .bordered(true)
    .sort_opt(s.sort)
    .row_selection(&s.selected_ids)
    .pagination(s.page, 10, visible_rows.len())
    .on_sort(|st: &mut MyState, col_k, _| { /* cycle Ascend -> Descend -> None */ })
    .on_toggle_row(|st: &mut MyState, key, _| { /* toggle single row key */ })
    .on_toggle_all(move |st: &mut MyState, _| { /* select or clear all visible row keys */ })
    .on_page_change(|st: &mut MyState, p, _| st.page = p)
    .build(&ui)
```

---

## 7. `DesktopHost` & Headless Testing (`RuneTestHarness`)

Native window/platform side effects (clipboard, file pickers, window minimize/maximize/close) go through `Rc<dyn DesktopHost>`. Use `NoopHost` or your platform adapter at runtime, and `HeadlessHost` inside tests.

Enable the `testing` feature in `[dev-dependencies]` (`antd-rune = { workspace = true, features = ["testing"] }`) to use `RuneTestHarness`, `HeadlessHost`, `WidgetStore` GC assertions, and the 8-way `MatrixVariant` runner (`Light/Dark x Standard/IdeDense x en-US/zh-CN`):

```rust
use antd_rune::testing::{MatrixVariant, RuneTestHarness, assertions, run_matrix};

#[test]
fn modal_host_store_gc_and_matrix() {
    let mut h = RuneTestHarness::new(
        MyState::default(),
        |state, ui| render_my_page(state, ui),
        (1280.0, 820.0),
    );

    h.click_key("open-modal-btn");
    assert!(h.state().modal_open);
    h.assert_no_sticky_mouse_focus();
    h.assert_no_duplicate_keys();

    // Test clipboard / window actions without OS side effects via HeadlessHost:
    h.host().set_clipboard_text("release-v1");
    assert_eq!(h.host().clipboard_text().as_deref(), Some("release-v1"));

    // Verify WidgetStore epoch GC after unmounting dynamic subtrees:
    h.state_mut().show_dynamic = false;
    h.pump_grace_epochs(1.0 / 60.0);
    h.assert_store_gc_clean(0);

    // Traverse all 8 (Light/Dark x Standard/IdeDense x en-US/zh-CN) combinations:
    let report = run_matrix(
        (1280.0, 800.0),
        MyState::default,
        |_st, ui| Empty::new().key("matrix-empty").build(ui),
        |harness, variant| {
            assertions::assert_no_duplicate_keys(harness.runtime());
            if variant.density == DensityProfile::IdeDense {
                assert!((harness.theme().control_height - 24.0).abs() < 1e-4);
            }
        },
    );
    assert_eq!(report.variants.len(), 8);
}
```
