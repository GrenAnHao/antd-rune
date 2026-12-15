//! Interactive Desktop Showcase for `FilePicker`, `DirectoryPicker`, `PathInput`, and `FileDropZone`.

use std::path::PathBuf;

use antd_rune::desktop::{
    DirectoryPicker, FileDropZone, FilePicker, PathInput, PathPickerMode, normalize_path_str,
};
use antd_rune::icons;
use antd_rune::locale::is_zh_cn_tag;
use antd_rune::prelude::*;
use rune::{EditLens, El, TextEdit, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

fn path_lens(st: &mut GalleryState) -> &mut TextEdit {
    &mut st.desktop.path_edit
}

pub fn doc_file_picker(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = is_zh_cn_tag(cx.locale().lang_tag());
    let ds = &s.desktop;

    // 1. Native Host-backed FilePicker, DirectoryPicker, and PathInput (`dfp-pickers`)
    let file_picker = FilePicker::new("dfp-file-picker")
        .multiple(true)
        .allowed_extensions(["json", "toml", "rs"])
        .max_count(4)
        .files(ds.picked_files.clone())
        .on_change::<GalleryState>(|st, paths, _| {
            st.desktop.picked_files = paths.to_vec();
        })
        .on_error::<GalleryState>(|st, msg, _| {
            st.desktop.path_error = Some(msg.to_owned());
        })
        .build(cx);

    let dir_picker = DirectoryPicker::new("dfp-dir-picker")
        .path(ds.picked_dir.clone())
        .on_change::<GalleryState>(|st, opt_dir, _| {
            st.desktop.picked_dir = opt_dir.map(PathBuf::from);
        })
        .build(cx);

    let path_input = PathInput::new("dfp-path-input")
        .mode(PathPickerMode::File)
        .value(ds.path_edit.text.clone())
        .edit_lens(EditLens::new(path_lens))
        .allowed_extensions(["json", "toml"])
        .width(340.0)
        .on_change::<GalleryState>(|st, norm, _| {
            st.desktop.path_edit = TextEdit::new(norm);
            st.desktop.path_error = None;
        })
        .on_error::<GalleryState>(|st, msg, _| {
            st.desktop.path_error = Some(msg.to_owned());
        })
        .build(cx);

    let d_pickers = col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(file_picker)
        .child(dir_picker)
        .child(path_input)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .child(
                    Button::new(if is_zh { "注入模拟选文(Noop跳过时测试用)" } else { "Simulate Invalid Path" })
                        .key("dfp-test-invalid-btn")
                        .size(ComponentSize::Small)
                        .icon(&icons::WARNING)
                        .on_press(|st: &mut GalleryState| {
                            st.desktop.path_edit = TextEdit::new("readme.exe");
                            st.desktop.path_error = Some(if is_zh_cn_tag(st.locale.lang_tag()) {
                                "不允许的扩展名 `.exe`（支持: .json, .toml）".into()
                            } else {
                                "Unsupported extension `.exe` (allowed: .json, .toml)".into()
                            });
                        })
                        .build(cx),
                )
                .child(
                    text(ds.path_error.as_deref().unwrap_or_else(|| {
                        if is_zh { "路径规则就绪（仅允许 .json / .toml）" } else { "Path valid (.json / .toml)" }
                    }))
                    .key("dfp-path-status")
                    .font(theme.font_sm())
                    .color(if ds.path_error.is_some() {
                        theme.error.base
                    } else {
                        theme.color_text_secondary
                    })
                    .grow(1.0)
                    .min_w(0.0)
                    .wrap(),
                ),
        );

    // 2. Typed Drop-Wired FileDropZone (`dfp-dropzone`)
    let drop_zone = FileDropZone::new("dfp-drop-zone")
        .for_state::<GalleryState>()
        .allowed_extensions(["svg", "png", "json"])
        .max_count(3)
        .files(ds.dropped_files.clone())
        .on_drop_files::<GalleryState>(|st, paths, _| {
            st.desktop.dropped_files = paths.to_vec();
            st.desktop.drop_error = None;
        })
        .on_drop_rejected::<GalleryState>(|st, rejected, _| {
            st.desktop.drop_error = Some(format!(
                "Rejected {} file(s)",
                rejected.len()
            ));
        })
        .on_change::<GalleryState>(|st, paths, _| {
            st.desktop.dropped_files = paths.to_vec();
            st.desktop.drop_error = None;
        })
        .on_error::<GalleryState>(|st, msg, _| {
            st.desktop.drop_error = Some(msg.to_owned());
        })
        .build(cx);

    let files_list = ds
        .dropped_files
        .iter()
        .map(|p| normalize_path_str(p))
        .collect::<Vec<_>>()
        .join(" | ");

    let d_drop = col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(drop_zone)
        .child(
            text(format!(
                "{}: {} {}",
                if is_zh { "已规范化文件" } else { "Normalized Files" },
                if files_list.is_empty() { "-" } else { files_list.as_str() },
                ds.drop_error.as_deref().unwrap_or("")
            ))
            .key("dfp-drop-summary")
            .font(theme.font_sm())
            .color(theme.color_text_secondary)
            .wrap(),
        );

    let demos = vec![
        CodeBoxSpec::new(
            "dfp-pickers",
            if is_zh { "文件 / 目录选择器与可编辑路径框" } else { "FilePicker, DirectoryPicker & PathInput" },
            if is_zh {
                "所有文件/目录挑选全部经由 cx.host() (DesktopHost / HeadlessHost) 调度，统一路径分隔符规范化并在失焦/提交时输出本地化校验反馈。"
            } else {
                "Routes native pickers purely through cx.host() with cross-platform path normalization and localized extension validation."
            },
            r#"FilePicker::new("fp").multiple(true).allowed_extensions(["json", "toml"]).build(cx);
PathInput::new("pi").edit_lens(EditLens::new(lens)).allowed_extensions(["json"]).build(cx)"#,
            d_pickers,
        ),
        CodeBoxSpec::new(
            "dfp-dropzone",
            if is_zh { "强类型拖拽接收区 (FileDropZone)" } else { "Typed Drag-and-Drop Zone (FileDropZone)" },
            if is_zh {
                "通过 .for_state::<GalleryState>() 绑定宿主拖拽事件与悬停接受/拒绝高亮，执行扩展名白名单与 max_count 上限校验。"
            } else {
                "Binds typed host file-drop handlers via .for_state::<GalleryState>(), showing hover accept/reject borders and enforcing extension + max_count rules."
            },
            r#"FileDropZone::new("drop")
    .for_state::<AppState>()
    .allowed_extensions(["svg", "png", "json"])
    .max_count(3)
    .on_drop_files::<AppState>(|s, paths, _| s.files = paths.to_vec())
    .build(cx)"#,
            d_drop,
        ),
    ];

    let api_rows = vec![
        ApiRow::new("for_state::<S>", if is_zh { "绑定 FileDropZone 宿主拖拽状态类型" } else { "Bind FileDropZone typed drop state" }, "Self", "required for drop"),
        ApiRow::new("allowed_extensions", if is_zh { "允许的扩展名白名单" } else { "Extension allow-list" }, "Vec<String>", "[]"),
        ApiRow::new("max_count", if is_zh { "最大文件数量限制" } else { "Maximum file count" }, "Option<usize>", "None"),
        ApiRow::new("on_error::<S>", if is_zh { "本地化校验错误回调" } else { "Localized validation error callback" }, "Fn(&mut S, &str, &mut Tx)", "-"),
    ];

    let token_rows = vec![
        TokenRow::new("primary.bg", if is_zh { "拖拽合法悬停高亮" } else { "Valid drop-hover fill" }, "Color", "primary.bg"),
        TokenRow::new("error.bg", if is_zh { "拒绝扩展名/超限悬停色" } else { "Rejected drop-hover fill" }, "Color", "error.bg"),
    ];

    render_doc_page(meta, s, cx, false, demos, api_rows, token_rows)
}
