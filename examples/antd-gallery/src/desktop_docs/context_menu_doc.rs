//! Interactive Desktop Showcase for `ContextMenu` / `ContextMenuArea` (`desktop-context-menu`).

use antd_rune::desktop::{ContextMenu, ContextMenuArea, ContextMenuItem, StandardEditAction};
use antd_rune::icons;
use antd_rune::locale::is_zh_cn_tag;
use antd_rune::prelude::*;
use rune::{Cursor, El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

pub fn doc_context_menu(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = is_zh_cn_tag(cx.locale().lang_tag());
    let ds = &s.desktop;

    // 1. Right-click pointer-anchored ContextMenuArea with edit shortcuts & check/radio state (`dcm-area`)
    let items_primary = vec![
        ContextMenuItem::edit(StandardEditAction::Cut),
        ContextMenuItem::edit(StandardEditAction::Copy),
        ContextMenuItem::edit(StandardEditAction::Paste),
        ContextMenuItem::divider(),
        ContextMenuItem::checkbox("show-ruler", if is_zh { "显示标尺" } else { "Show Ruler" })
            .checked(ds.cm_show_ruler)
            .close_on_select(false)
            .on_checked_change::<GalleryState>(|st, val, _| {
                st.desktop.cm_show_ruler = val;
                st.desktop.push_cm_log(format!("Ruler={val}"));
            }),
        ContextMenuItem::checkbox("word-wrap", if is_zh { "自动折行" } else { "Word Wrap" })
            .checked(ds.cm_word_wrap)
            .close_on_select(false)
            .on_checked_change::<GalleryState>(|st, val, _| {
                st.desktop.cm_word_wrap = val;
                st.desktop.push_cm_log(format!("Wrap={val}"));
            }),
        ContextMenuItem::divider(),
        ContextMenuItem::group("grp-density", if is_zh { "密度单选" } else { "Density" }),
        ContextMenuItem::radio("standard", "density", "Standard (32px)")
            .checked(ds.cm_density_choice == "standard")
            .on_checked_change::<GalleryState>(|st, _, _| {
                st.desktop.cm_density_choice = "standard".into();
                st.desktop.push_cm_log("Density=standard");
            }),
        ContextMenuItem::radio("ide-dense", "density", "IdeDense (24px)")
            .checked(ds.cm_density_choice == "ide-dense")
            .on_checked_change::<GalleryState>(|st, _, _| {
                st.desktop.cm_density_choice = "ide-dense".into();
                st.desktop.push_cm_log("Density=ide-dense");
            }),
        ContextMenuItem::divider(),
        ContextMenuItem::edit(StandardEditAction::Delete),
    ];

    let target_box = col()
        .key("dcm-surface-inner")
        .w_full()
        .min_w(0.0)
        .padding(20.0)
        .gap(8.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_fill_alter)
        .border(1.0, theme.color_border_secondary)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    text(if is_zh {
                        "在此区域右键点击（或聚焦后按 Shift+F10）弹出指针锚定上下文菜单"
                    } else {
                        "Right-click inside this region (or press Shift+F10 when focused) to open the pointer-anchored ContextMenu"
                    })
                    .font(theme.font_strong())
                    .color(theme.color_text)
                    .grow(1.0)
                    .min_w(0.0)
                    .wrap(),
                ),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .child(Tag::new(format!(
                    "{}: {}",
                    if is_zh { "标尺" } else { "Ruler" },
                    ds.cm_show_ruler
                )).build(cx))
                .child(Tag::new(format!(
                    "{}: {}",
                    if is_zh { "折行" } else { "Wrap" },
                    ds.cm_word_wrap
                )).build(cx))
                .child(Tag::new(format!(
                    "{}: {}",
                    if is_zh { "模式" } else { "Density" },
                    ds.cm_density_choice
                )).color(TagColor::Processing).build(cx)),
        )
        .child(
            text(format!(
                "{}: {} | {}",
                if is_zh { "最近触发" } else { "Last Event" },
                ds.cm_last_action,
                ds.cm_action_log.join(", ")
            ))
            .key("dcm-log-text")
            .font(theme.font_sm())
            .color(theme.color_text_secondary)
            .wrap(),
        );

    let area = ContextMenuArea::new("dcm-primary-area", target_box)
        .menu(
            ContextMenu::new("dcm-primary-menu")
                .items(items_primary)
                .on_select::<GalleryState>(|st, id, _| {
                    st.desktop.push_cm_log(format!("Select:{id}"));
                }),
        )
        .build(cx);

    // 2. Cascading Submenu + Viewport Edge Flip (`dcm-edit-submenu`)
    let cascade_menu = ContextMenu::new("dcm-cascade-menu")
        .item(ContextMenuItem::edit(StandardEditAction::Rename))
        .item(ContextMenuItem::submenu(
            "export-sub",
            if is_zh { "导出格式" } else { "Export As" },
            vec![
                ContextMenuItem::new("exp-json", "JSON Snapshot").icon(&icons::CODE),
                ContextMenuItem::new("exp-tsv", "TSV Spreadsheet").icon(&icons::TABLE_ICON),
                ContextMenuItem::submenu(
                    "exp-img",
                    if is_zh { "光栅图像" } else { "Raster Image" },
                    vec![
                        ContextMenuItem::new("exp-png", "PNG (2x)"),
                        ContextMenuItem::new("exp-svg", "SVG Vector"),
                    ],
                ),
            ],
        ))
        .item(ContextMenuItem::divider())
        .item(ContextMenuItem::edit(StandardEditAction::SelectAll))
        .on_select::<GalleryState>(|st, id, _| {
            st.desktop.push_cm_log(format!("Sub:{id}"));
        });

    let edge_box = row()
        .key("dcm-edge-target")
        .w_full()
        .px(16.0)
        .py(18.0)
        .radius(theme.border_radius)
        .fill(theme.color_bg_layout)
        .border(1.0, theme.color_border)
        .justify_between()
        .center_y()
        .cursor(Cursor::Pointer)
        .child(
            text(if is_zh {
                "靠近右边缘右键可自动向左翻转子菜单（含悬停保护桥）"
            } else {
                "Right-click near the right edge to verify automatic submenu edge flipping & hover bridge"
            })
            .font(theme.font_base())
            .color(theme.color_text)
            .grow(1.0)
            .min_w(0.0)
            .wrap(),
        );
    let d_cascade = cascade_menu.attach(cx, edge_box);

    let demos = vec![
        CodeBoxSpec::new(
            "dcm-area",
            if is_zh { "指针锚定右键菜单与复选/单选项" } else { "ContextMenuArea & Check/Radio Items" },
            if is_zh {
                "支持标准编辑动作本地化（剪切/复制/粘贴/重命名/删除）、复选框、单选组及 Shift+F10 键盘触发与 Escape 焦点恢复。"
            } else {
                "Built-in localized StandardEditAction presets, check/radio menu items, Shift+F10 keyboard trigger, and Escape focus restoration."
            },
            r#"ContextMenuArea::new("editor-area", canvas)
    .menu(
        ContextMenu::new("editor-cm")
            .item(ContextMenuItem::edit(StandardEditAction::Copy))
            .item(ContextMenuItem::checkbox("ruler", "Show Ruler").checked(show))
            .on_select::<AppState>(|s, id, _| s.log(id)),
    )
    .build(cx)"#,
            area,
        ),
        CodeBoxSpec::new(
            "dcm-edit-submenu",
            if is_zh { "多级子菜单与视口边缘自适应翻转" } else { "Cascading Submenu & Edge Flip" },
            if is_zh {
                "通过 PopupFrame::hover_bridge_shell 提供对角线悬停容错桥，并在靠近屏幕右/底边缘时自动翻转展开方向。"
            } else {
                "Combines PopupFrame::hover_bridge_shell diagonal tolerance with automatic left/right submenu flipping near viewport edges."
            },
            r#"ContextMenu::new("export-cm")
    .item(ContextMenuItem::submenu("export", "Export", children))
    .attach(cx, target)"#,
            col().w_full().min_w(0.0).gap(8.0).child(d_cascade).child(
                el().key("dcm-cascade-hint").child(
                    text(if is_zh {
                        "提示：按下 Alt/ArrowRight 可逐级展开，Escape 关闭并返回触发焦点。"
                    } else {
                        "Tip: Use ArrowRight/Enter to traverse nested submenus and Escape to close and restore focus."
                    })
                    .font(theme.font_sm())
                    .color(theme.color_text_tertiary)
                    .wrap(),
                ),
            ),
        ),
    ];

    let api_rows = vec![
        ApiRow::new("attach(cx, el)", if is_zh { "向任意节点挂载右键菜单" } else { "Attach context menu to any El" }, "El", "-"),
        ApiRow::new("standard_edit()", if is_zh { "追加 Cut/Copy/Paste/SelectAll/Delete" } else { "Append localized standard edit items" }, "Self", "-"),
        ApiRow::new("ContextMenuItem::submenu", if is_zh { "多级级联子菜单" } else { "Cascading submenu item" }, "ContextMenuItem", "-"),
        ApiRow::new("on_select::<S>", if is_zh { "菜单项选中回调" } else { "Item selection callback" }, "Fn(&mut S, &str, &mut Tx)", "-"),
    ];

    let token_rows = vec![
        TokenRow::new("color_bg_elevated", if is_zh { "浮层菜单背景" } else { "Menu popup surface" }, "Color", "colorBgElevated"),
        TokenRow::new("box_shadow_secondary", if is_zh { "二级弹出投影" } else { "Popup shadow" }, "Shadow", "boxShadowSecondary"),
    ];

    render_doc_page(meta, s, cx, false, demos, api_rows, token_rows)
}
