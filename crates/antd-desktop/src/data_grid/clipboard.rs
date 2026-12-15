//! TSV clipboard serialization (`Mod+C`) via [`DesktopHost`](antd_primitives::host::DesktopHost) and
//! localized selection summary / action footer for [`VirtualDataGrid`](super::VirtualDataGrid).

use std::rc::Rc;

use rune::{El, Key, KeyEvent, StateAccess, Tx, TxHandler, el, row, text};

use antd_primitives::context::UiCtx;
use antd_primitives::host::DesktopHost;
use antd_primitives::icons::COPY;
use antd_tokens::types::ComponentSize;

use crate::action_button::DesktopActionButton;
use crate::locale::DataGridLocale;

use super::{
    GridColumn, GridPalette, GridRows, GridShared, GridStoreState, normalized_cell_range,
    selected_cell_count, update_grid_state,
};

/// Returns `true` when `ev` represents the platform primary-modifier copy chord (`Ctrl+C` / `Cmd+C`).
pub fn is_copy_shortcut(ev: &KeyEvent) -> bool {
    if ev.mods.shift || ev.mods.alt {
        return false;
    }
    let primary = ev.mods.cmd || ev.mods.ctrl;
    ev.is_command('c')
        || (primary && matches!(&ev.key, Key::Text(t) if t.eq_ignore_ascii_case("c")))
}

/// Serializes `selected_orig_rows` across `columns` as a RFC-style TSV payload using
/// [`rune_headless::format_tsv`].
pub fn serialize_selection_tsv<T: 'static>(
    columns: &[GridColumn<T>],
    rows: &GridRows<T>,
    selected_orig_rows: &[usize],
) -> String {
    if selected_orig_rows.is_empty() || columns.is_empty() {
        return String::new();
    }
    let matrix: Vec<Vec<String>> = selected_orig_rows
        .iter()
        .filter_map(|&orig_idx| {
            rows.with_row(orig_idx, |row| {
                columns
                    .iter()
                    .map(|col| col.extract_text(row, orig_idx))
                    .collect()
            })
        })
        .collect();
    if matrix.is_empty() {
        return String::new();
    }
    rune_headless::format_tsv(&matrix)
}

/// Writes a non-empty TSV `tsv` payload through `host.write_clipboard_text(...)`.
pub fn copy_selection_to_host(host: &dyn DesktopHost, tsv: &str) -> bool {
    if tsv.is_empty() {
        return false;
    }
    host.write_clipboard_text(tsv)
}

pub(super) fn serialize_grid_selection_tsv<T: 'static>(
    shared: &GridShared<T>,
    state: &GridStoreState,
) -> String {
    if shared.columns.is_empty() || shared.display.is_empty() {
        return String::new();
    }

    if shared.cell_selection
        && let Some((a, b)) = state.cell_range
        && (a != b || state.selection.selected().len() <= 1)
    {
        let ((r0, c0), (r1, c1)) = normalized_cell_range(a, b);
        let max_r = shared.display.len().saturating_sub(1);
        let max_c = shared.columns.len().saturating_sub(1);
        let mut matrix = Vec::new();
        for d_idx in r0.min(max_r)..=r1.min(max_r) {
            let Some(orig_idx) = shared.display.orig_index(d_idx) else {
                continue;
            };
            if let Some(cells) = shared.rows.with_row(orig_idx, |row| {
                (c0.min(max_c)..=c1.min(max_c))
                    .map(|vc| shared.columns[vc].def.extract_text(row, orig_idx))
                    .collect::<Vec<_>>()
            }) {
                matrix.push(cells);
            }
        }
        return if matrix.is_empty() {
            String::new()
        } else {
            rune_headless::format_tsv(&matrix)
        };
    }

    let mut display_indices: Vec<usize> = state
        .selection
        .selected()
        .iter()
        .copied()
        .filter(|&i| i < shared.display.len())
        .collect();
    display_indices.sort_unstable();

    if display_indices.is_empty() {
        if shared.cell_selection
            && let Some((r, c)) = state.active_cell
            && let Some(orig_idx) = shared.display.orig_index(r)
            && let Some(col_res) = shared.columns.get(c)
        {
            let cell = shared
                .rows
                .with_row(orig_idx, |row| vec![vec![col_res.def.extract_text(row, orig_idx)]])
                .unwrap_or_default();
            return if cell.is_empty() {
                String::new()
            } else {
                rune_headless::format_tsv(&cell)
            };
        }
        return String::new();
    }

    let matrix: Vec<Vec<String>> = display_indices
        .into_iter()
        .filter_map(|d_idx| {
            let orig_idx = shared.display.orig_index(d_idx)?;
            shared.rows.with_row(orig_idx, |row| {
                shared
                    .columns
                    .iter()
                    .map(|col_res| col_res.def.extract_text(row, orig_idx))
                    .collect()
            })
        })
        .collect();

    if matrix.is_empty() {
        String::new()
    } else {
        rune_headless::format_tsv(&matrix)
    }
}

pub(super) fn perform_copy<T: 'static>(
    shared: &Rc<GridShared<T>>,
    sa: StateAccess<'_>,
    tx: &mut Tx,
) -> Option<String> {
    let state = shared
        .store
        .get::<GridStoreState>(&shared.scope, &shared.key)
        .unwrap_or_else(|| GridStoreState::new(shared.selection_mode));
    let tsv = serialize_grid_selection_tsv(shared, &state);
    if tsv.is_empty() {
        return None;
    }
    let _ = copy_selection_to_host(shared.host.as_ref(), &tsv);
    if let Some(cb) = &shared.callbacks.on_copy {
        cb(sa, &tsv, tx);
    }
    Some(tsv)
}

/// Builds the bottom selection status & clipboard/reset action bar.
#[allow(clippy::too_many_arguments)]
pub(super) fn build_grid_footer<T: 'static>(
    cx: &UiCtx,
    shared: &Rc<GridShared<T>>,
    state: &GridStoreState,
    palette: &GridPalette,
    footer_h: f32,
    copy_enabled: bool,
    copy_label_override: Option<&str>,
    reset_label_override: Option<&str>,
    dl: &DataGridLocale,
) -> El {
    let theme = cx.theme();
    let cell_count = if shared.cell_selection
        && (state.cell_range.is_some() || state.selection.selected().len() <= 1)
    {
        selected_cell_count(state)
    } else {
        0
    };
    let row_count = state
        .selection
        .selected()
        .iter()
        .filter(|&&i| i < shared.display.len())
        .count();

    let summary_text = if cell_count > 0 {
        dl.format_selected_cells_count(cell_count)
    } else if row_count > 0 {
        dl.format_selected_rows_count(row_count)
    } else {
        String::new()
    };
    let has_selection = cell_count > 0 || row_count > 0;

    let mut bar = row()
        .key(format!("{}-footer", shared.key))
        .w_full()
        .h(footer_h)
        .shrink_by(0.0)
        .px(shared.cell_pad_x)
        .gap(theme.padding_xs)
        .items_center()
        .fill(palette.footer_bg)
        .border_sides([1.0, 0.0, 0.0, 0.0], palette.border_color);

    if summary_text.is_empty() {
        bar = bar.child(el().grow(1.0).min_w(0.0));
    } else {
        bar = bar.child(
            text(summary_text)
                .key(format!("{}-selection-summary", shared.key))
                .font(theme.font_tabular(shared.font_size_sm))
                .color(theme.color_text_secondary)
                .truncate()
                .grow(1.0)
                .min_w(0.0),
        );
    }

    if !state.column_widths.is_empty() {
        let reset_label = reset_label_override
            .unwrap_or(dl.reset_column_widths.as_str())
            .to_owned();
        let sh_reset = Rc::clone(shared);
        bar = bar.child(
            DesktopActionButton::new(reset_label)
                .key(format!("{}-reset-widths-btn", shared.key))
                .size(ComponentSize::Small)
                .on_press_handler(TxHandler::from_erased(move |_, tx| {
                    update_grid_state(
                        &sh_reset.store,
                        &sh_reset.scope,
                        &sh_reset.key,
                        sh_reset.selection_mode,
                        |st| st.column_widths.clear(),
                    );
                    tx.instant();
                }))
                .build(cx),
        );
    }

    if copy_enabled {
        let copy_label = copy_label_override
            .unwrap_or(dl.copy_selection.as_str())
            .to_owned();
        let sh_copy = Rc::clone(shared);
        bar = bar.child(
            DesktopActionButton::new(copy_label)
                .key(format!("{}-copy-btn", shared.key))
                .size(ComponentSize::Small)
                .icon(&COPY)
                .disabled(!has_selection)
                .on_press_handler(TxHandler::from_erased(move |sa, tx| {
                    perform_copy(&sh_copy, sa, tx);
                }))
                .build(cx),
        );
    }

    bar
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use rune::{Key, KeyEvent, Mods, PhysicalInput};

    use antd_primitives::testing::RuneTestHarness;
    use antd_tokens::locale::AntLocale;
    use antd_tokens::theme::ThemeConfig;

    use super::{is_copy_shortcut, serialize_selection_tsv};
    use crate::data_grid::{GridColumn, GridRows, VirtualDataGrid};
    use crate::locale::DesktopLocale;

    #[derive(Clone)]
    struct Row {
        id: String,
        col_a: String,
        col_b: String,
    }

    fn make_rows() -> GridRows<Row> {
        GridRows::from(vec![
            Row { id: "r0".into(), col_a: "Alpha".into(), col_b: "10".into() },
            Row { id: "r1".into(), col_a: "Beta".into(), col_b: "20".into() },
            Row { id: "r2".into(), col_a: "Gamma\tDelta".into(), col_b: "30".into() },
            Row { id: "r3".into(), col_a: "Epsilon".into(), col_b: "40".into() },
        ])
    }

    fn make_cols() -> Vec<GridColumn<Row>> {
        vec![
            GridColumn::text("id", "ID", |r: &Row| r.id.clone()).width(80.0),
            GridColumn::text("a", "Col A", |r: &Row| r.col_a.clone()).width(140.0),
            GridColumn::text("b", "Col B", |r: &Row| r.col_b.clone()).numeric(true).width(100.0),
        ]
    }

    #[test]
    fn tsv_serialization_and_shortcut_detection() {
        assert!(is_copy_shortcut(&KeyEvent { key: Key::Command('c'), mods: Mods::CMD }));
        assert!(is_copy_shortcut(&KeyEvent { key: Key::Text("c".into()), mods: Mods::CTRL }));
        assert!(!is_copy_shortcut(&KeyEvent {
            key: Key::Text("c".into()),
            mods: Mods { ctrl: true, shift: true, ..Mods::NONE },
        }));
        assert!(!is_copy_shortcut(&KeyEvent { key: Key::Text("v".into()), mods: Mods::CTRL }));

        let tsv = serialize_selection_tsv(&make_cols(), &make_rows(), &[0, 2]);
        assert!(tsv.starts_with("r0\tAlpha\t10\n"));
        assert!(tsv.contains("\"Gamma\tDelta\""));
    }

    #[test]
    fn mod_c_copies_selected_rows_and_cell_range_to_headless_host() {
        #[derive(Default)]
        struct State {
            copied: Rc<RefCell<String>>,
        }
        let copied = Rc::new(RefCell::new(String::new()));
        let mut h = RuneTestHarness::with_config(
            State { copied: Rc::clone(&copied) },
            |_, cx| {
                VirtualDataGrid::new("gcb", make_cols(), make_rows(), |r| r.id.clone())
                    .on_copy::<State>(|s, tsv, _| *s.copied.borrow_mut() = tsv.to_owned())
                    .build(cx)
            },
            (460.0, 320.0),
            ThemeConfig::default(),
            AntLocale::en_us(),
        );
        h.pump_frames(2, 0.016);

        h.click_key("gcb-c-r0-a");
        h.runtime_mut().physical_input(PhysicalInput::Modifiers(Mods::SHIFT));
        h.click_key("gcb-c-r1-a");
        h.runtime_mut().physical_input(PhysicalInput::Modifiers(Mods::NONE));
        h.pump_frames(2, 0.016);

        h.press_key_with_mods(Key::Text("c".into()), Mods::CTRL);
        h.pump_frames(2, 0.016);
        assert_eq!(h.host().clipboard_text().as_deref(), Some("r0\tAlpha\t10\nr1\tBeta\t20"));
        assert_eq!(copied.borrow().as_str(), "r0\tAlpha\t10\nr1\tBeta\t20");

        let mut hc = RuneTestHarness::with_config(
            (),
            |_, cx| {
                VirtualDataGrid::new("gcell", make_cols(), make_rows(), |r| r.id.clone())
                    .cell_selection(true)
                    .build(cx)
            },
            (460.0, 320.0),
            ThemeConfig::default(),
            AntLocale::en_us(),
        );
        hc.pump_frames(2, 0.016);
        hc.click_key("gcell-c-r1-a");
        hc.press_key_with_mods(Key::Right, Mods::SHIFT);
        hc.press_key_with_mods(Key::Command('c'), Mods::CMD);
        hc.pump_frames(2, 0.016);
        assert_eq!(hc.host().clipboard_text().as_deref(), Some("Beta\t20"));
    }

    #[test]
    fn localized_empty_text_selection_summary_and_footer_buttons() {
        let mut h_zh = RuneTestHarness::with_config(
            (),
            |_, cx| {
                VirtualDataGrid::new("gzh", make_cols(), GridRows::<Row>::from(Vec::new()), |r| r.id.clone())
                    .build(cx)
            },
            (440.0, 280.0),
            ThemeConfig::default(),
            AntLocale::zh_cn(),
        );
        h_zh.pump_frames(2, 0.016);
        let zh_loc = AntLocale::zh_cn();
        let zh_dl = &zh_loc.ext::<DesktopLocale>().data_grid;
        let texts_zh: Vec<String> = h_zh.runtime().elements().into_iter().filter_map(|e| e.text).collect();
        assert!(texts_zh.iter().any(|t| t == &zh_dl.empty_text), "missing zh empty text: {texts_zh:?}");

        let mut h_ovr = RuneTestHarness::with_config(
            (),
            |_, cx| {
                VirtualDataGrid::new("govr", make_cols(), GridRows::<Row>::from(Vec::new()), |r| r.id.clone())
                    .empty_text("Nothing here")
                    .build(cx)
            },
            (440.0, 280.0),
            ThemeConfig::default(),
            AntLocale::zh_cn(),
        );
        h_ovr.pump_frames(2, 0.016);
        assert!(h_ovr.runtime().elements().into_iter().filter_map(|e| e.text).any(|t| t == "Nothing here"));

        for (locale, expected_fn) in [
            (AntLocale::en_us(), AntLocale::en_us().ext::<DesktopLocale>().data_grid.format_selected_rows_count(3)),
            (AntLocale::zh_cn(), AntLocale::zh_cn().ext::<DesktopLocale>().data_grid.format_selected_rows_count(3)),
        ] {
            let mut hs = RuneTestHarness::with_config(
                (),
                |_, cx| {
                    VirtualDataGrid::new("gloc", make_cols(), make_rows(), |r| r.id.clone())
                        .selected_indices([0, 1, 2])
                        .build(cx)
                },
                (440.0, 300.0),
                ThemeConfig::default(),
                locale,
            );
            hs.pump_frames(2, 0.016);
            let sum = hs.runtime().elements().into_iter()
                .find(|e| e.key.as_deref() == Some("gloc-selection-summary"))
                .and_then(|e| e.text);
            assert_eq!(sum.as_deref(), Some(expected_fn.as_str()));
        }
    }
}

