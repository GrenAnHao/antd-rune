# Migrating from React `antd` to `antd-rune`

This guide maps **Ant Design (v5 / v6)** React/JSX patterns to **`antd-rune`** on **`anomalyco/rune`**, applying the state-first native architecture described in `rune/REACT.md`.

Instead of React hooks (`useState`, `useEffect`, `useContext`), virtual DOM diffing, and portals, `antd-rune` gives you **one owned `State` struct**, **one pure `view(&S, &mut Cx<S>) -> El` function**, **deterministic GPU rendering**, and **`OverlayLayer`** for floating panels and dialogs.

---

## 1. `<ConfigProvider>` & `theme.useToken()` -> `ConfigProvider` & `AntTheme`

### React (`antd`)

```tsx
import { ConfigProvider, theme } from 'antd';

export function App() {
  return (
    <ConfigProvider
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

`ConfigProvider` synchronously resolves the three-tier Ant Design token hierarchy (`SeedToken` -> `MapToken` -> `AliasToken` + `ResolvedComponentTokens`) into an immutable `AntTheme` passed down your `view`:

```rust
use antd_rune::prelude::*;

let theme = ConfigProvider::new()
    .primary(PresetColor::Purple.seed())
    .dark(true)
    .compact(true)
    .border_radius(8.0)
    .components(|c| {
        c.table_header_bg = Some(hex(0x1D1D1D));
    })
    .resolve();
```

No context cascade or CSS-in-JS runtime injection is required: pass `&theme` to `.build(&theme)`.

---

## 2. `<App>`, `message` & `notification` -> `AntApp` + `MessageState` / `NotificationState`

### React (`antd`)

```tsx
const { message, notification } = App.useApp();
message.success('Saved');
notification.info({ message: 'Synced', description: 'Cluster ready.' });
```

### Rust (`antd-rune`)

Toast and notification queues are ordinary fields on your `State` struct rendered into `OverlayLayer`:

```rust
#[derive(Default)]
struct MyState {
    messages: MessageState,
    notifications: NotificationState,
}

fn view(s: &MyState, _cx: &mut Cx<MyState>) -> El {
    let theme = AntTheme::light();
    let mut layer = OverlayLayer::new();

    s.messages.render(&theme, &mut layer, |st: &mut MyState, id| st.messages.dismiss(id));
    s.notifications.render(&theme, &mut layer, |st: &mut MyState, id| st.notifications.dismiss(id));

    let save_btn = Button::new("Save")
        .primary()
        .on_press(|st: &mut MyState| {
            st.messages.success("Saved");
            st.notifications.open(NoticeKind::Info, "Synced", "Cluster ready.");
        })
        .build(&theme);

    AntApp::new(save_btn, layer).build(&theme)
}
```

---

## 3. Controlled Inputs (`<Input>`, `<Select>`, `<DatePicker>`)

### React (`antd`)

```tsx
const [name, setName] = useState('');
<Input value={name} onChange={(e) => setName(e.target.value)} allowClear />
```

### Rust (`antd-rune`)

Rune owns text buffers (`TextEdit`) inside `State`, eliminating cursor/IME desync:

```rust
struct FormState {
    name: rune::TextEdit,
}

Input::new("user-name", &s.name)
    .placeholder("Username")
    .allow_clear(true)
    .on_edit(|st: &mut FormState| &mut st.name)
    .build(&theme)
```

For popups (`Select`, `Cascader`, `TreeSelect`, `DatePicker`, `RangePicker`, `TimePicker`, `ColorPicker`), pass `&mut layer` to `.build(&theme, &mut layer)` so floating panels mount into `OverlayLayer::popups` with click-outside scrims and anchored bounds.

---

## 4. `<Form>` & `<Form.Item>` Validation Alerts

### React (`antd`)

```tsx
<Form layout="vertical">
  <Form.Item label="Title" required validateStatus="error" help="Required field">
    <Input />
  </Form.Item>
</Form>
```

### Rust (`antd-rune`)

`FormItem::error(Option<&str>)` styles the help message in `theme.error.base` AND automatically sets `role("alert")` + `LiveRegion::Assertive` for screen readers:

```rust
Form::new()
    .layout(FormLayout::Vertical)
    .item(
        FormItem::new("title-item", Input::new("title", &s.title).on_edit(|st: &mut State| &mut st.title).build(&theme))
            .label("Order Title")
            .required(true)
            .error(s.title_error.as_deref())
            .build(&theme),
    )
    .build(&theme)
```

---

## 5. `<Modal>`, `<Drawer>` & `<Popconfirm>`

Every dialog uses `OverlayLayer::push_modal` / `push_popup`, Escape dismissal, outside-mask scrim dismissal, and `focus_return(trigger_key)`:

```rust
Modal::new("confirm-modal", s.modal_open, "Deploy Release?", body)
    .ok_text("Deploy")
    .focus_return("open-deploy-btn")
    .on_cancel(|st: &mut State, _| st.modal_open = false)
    .on_ok(|st: &mut State, _| {
        st.modal_open = false;
        st.messages.success("Deployed");
    })
    .build(&theme, &mut layer);
```

---

## 6. `<Table>` Sorting, Row Selection & Pagination

### React (`antd`)

```tsx
<Table
  rowKey="id"
  dataSource={rows}
  columns={columns}
  rowSelection={{ selectedRowKeys, onChange }}
  pagination={{ current, pageSize: 10, total }}
/>
```

### Rust (`antd-rune`)

```rust
Table::new("orders", columns, &visible_rows, |row| row.id.clone())
    .bordered(true)
    .sort_opt(s.sort)
    .row_selection(&s.selected_ids)
    .pagination(s.page, 10, visible_rows.len())
    .on_sort(|st: &mut State, col_k, _| { /* cycle Ascend -> Descend -> None */ })
    .on_toggle_row(|st: &mut State, key, _| { /* toggle single row key */ })
    .on_toggle_all(move |st: &mut State, _| { /* select or clear all visible row keys */ })
    .on_page_change(|st: &mut State, p, _| st.page = p)
    .build(&theme)
```

For row-level `Popconfirm` inside a custom table action column, collect popups into a cell `RefCell<OverlayLayer>` and append `cell_layer.borrow_mut().popups` into the page `OverlayLayer` after `.build(&theme)`.

---

## 7. Headless Testing (`@testing-library/react` -> `App::headless_runtime`)

No browser or DOM mock required. Drive events deterministically in Rust:

```rust
let mut rt = build_app().headless_runtime((1280.0, 820.0), rune::Env::new(false, 1.0));
rt.frame(0.0);
assert!(rt.duplicate_keys().is_empty());

rt.click("pro-new-wo-btn");
rt.frame(0.016);
assert!(rt.state.modal_open);

rt.key(rune::KeyEvent::from(rune::Key::Escape));
rt.frame(0.016);
assert!(!rt.state.modal_open);
```
