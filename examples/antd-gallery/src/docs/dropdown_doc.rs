//! Dedicated 1:1 Official Ant Design v6.7.3 `Dropdown 下拉菜单` documentation page (all 15 demos).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cursor, El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct DropdownLocal {
    sel_key: String,
    loadings: [bool; 2],
}

impl Default for DropdownLocal {
    fn default() -> Self {
        Self { sel_key: "3".into(), loadings: [false, false] }
    }
}

fn link_trigger(key: &str, label: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    row()
        .key(key.to_owned())
        .role("link")
        .label(label.to_owned())
        .gap(8.0)
        .center_y()
        .cursor(Cursor::Pointer)
        .hover_group_pointer()
        .focusable(true)
        .keyboard_focus_only()
        .child(
            text(label.to_owned())
                .font(theme.font_base())
                .color(theme.primary.base)
                .group_color(theme.primary.hover),
        )
        .child(
            AntIcon::new(&icons::DOWN)
                .size(12.0)
                .color(theme.primary.base)
                .group_color(theme.primary.hover)
                .build(cx),
        )
}

fn three_link_items(prefix: &str) -> Vec<DropdownItem> {
    vec![
        DropdownItem::new(format!("{prefix}-1"), "1st menu item"),
        DropdownItem::new(format!("{prefix}-2"), "2nd menu item"),
        DropdownItem::new(format!("{prefix}-3"), "3rd menu item"),
    ]
}

fn placement_buttons(
    key_prefix: &str,
    rows: &[&[(Placement, &'static str)]],
    arrow: bool,
    point_at_center: bool,
    cx: &UiCtx,
) -> El {
    col().w_full().gap(8.0).children(rows.iter().map(|group| {
        row().w_full().flex_wrap().gap(8.0).children(group.iter().map(|&(pl, lbl)| {
            let mut dd = Dropdown::new(
                format!("{key_prefix}-{lbl}"),
                Button::new(lbl).key(format!("{key_prefix}-btn-{lbl}")).build(cx),
                three_link_items("pl"),
            )
            .placement(pl)
            .on_select(move |st: &mut GalleryState, k, _| {
                st.feedback.message.info(format!("{lbl} → {k}"));
            });
            if point_at_center {
                dd = dd.arrow_point_at_center(true);
            } else if arrow {
                dd = dd.arrow(true);
            }
            dd.build(cx)
        }))
    }))
}

pub fn doc_dropdown(
    meta: &ComponentMeta,
    s: &GalleryState,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let local: DropdownLocal = read_doc(cx, "state");
    let sel_key = local.sel_key;
    let loadings = local.loadings;

    // 1. 基本 (demo/basic.tsx, default trigger = hover)
    let d_basic = Dropdown::new(
        "dd-doc-basic",
        link_trigger("dd-basic-tr", "Hover me", cx),
        vec![
            DropdownItem::new("1", "1st menu item"),
            DropdownItem::new("2", "2nd menu item (disabled)")
                .icon(&icons::SMILE)
                .disabled(true),
            DropdownItem::new("3", "3rd menu item (disabled)").disabled(true),
            DropdownItem::new("4", "a danger item").danger(true),
        ],
    )
    .on_select(|st: &mut GalleryState, k, _| st.feedback.message.info(format!("选中菜单项: {k}")))
    .build(cx);

    // 2. 额外节点 (demo/extra.tsx, v5.21.0)
    let d_extra = Dropdown::new(
        "dd-doc-extra",
        link_trigger("dd-extra-tr", "Hover me", cx),
        vec![
            DropdownItem::new("1", "My Account").disabled(true),
            DropdownItem::new("2", "Profile").extra("⌘P").divider_before(),
            DropdownItem::new("3", "Billing").extra("⌘B"),
            DropdownItem::new("4", "Settings").icon(&icons::SETTING).extra("⌘S"),
        ],
    )
    .on_select(|st: &mut GalleryState, k, _| st.feedback.message.info(format!("快捷键菜单: {k}")))
    .build(cx);

    // 3. 弹出位置 (demo/placement.tsx, 12 placements in 4 rows)
    let all_rows: &[&[(Placement, &'static str)]] = &[
        &[
            (Placement::BottomLeft, "bottomLeft"),
            (Placement::Bottom, "bottom"),
            (Placement::BottomRight, "bottomRight"),
        ],
        &[
            (Placement::TopLeft, "topLeft"),
            (Placement::Top, "top"),
            (Placement::TopRight, "topRight"),
        ],
        &[
            (Placement::LeftTop, "leftTop"),
            (Placement::Left, "left"),
            (Placement::LeftBottom, "leftBottom"),
        ],
        &[
            (Placement::RightTop, "rightTop"),
            (Placement::Right, "right"),
            (Placement::RightBottom, "rightBottom"),
        ],
    ];
    let d_placement = placement_buttons("dd-pl", all_rows, false, false, cx);

    // 4. 箭头 (demo/arrow.tsx)
    let arrow_rows: &[&[(Placement, &'static str)]] = &[
        &[
            (Placement::BottomLeft, "bottomLeft"),
            (Placement::Bottom, "bottom"),
            (Placement::BottomRight, "bottomRight"),
        ],
        &[
            (Placement::TopLeft, "topLeft"),
            (Placement::Top, "top"),
            (Placement::TopRight, "topRight"),
        ],
    ];
    let d_arrow = placement_buttons("dd-arr", arrow_rows, true, false, cx);

    // 5. 其他元素 (demo/item.tsx)
    let d_item = Dropdown::new(
        "dd-doc-item",
        link_trigger("dd-item-tr", "Hover me", cx),
        vec![
            DropdownItem::new("0", "1st menu item"),
            DropdownItem::new("1", "2nd menu item"),
            DropdownItem::new("3", "3rd menu item（disabled）")
                .disabled(true)
                .divider_before(),
        ],
    )
    .on_select(|st: &mut GalleryState, k, _| st.feedback.message.info(format!("Item {k}")))
    .build(cx);

    // 6. 箭头指向中心 (demo/arrow-center.tsx)
    let d_arrow_center = placement_buttons("dd-arrc", arrow_rows, true, true, cx);

    // 7. 触发方式 (demo/trigger.tsx, trigger=['click'])
    let d_trigger = Dropdown::new(
        "dd-doc-trigger",
        link_trigger("dd-trigger-tr", "Click me", cx),
        vec![
            DropdownItem::new("0", "1st menu item"),
            DropdownItem::new("1", "2nd menu item"),
            DropdownItem::new("3", "3rd menu item").divider_before(),
        ],
    )
    .trigger(DropdownTrigger::Click)
    .on_select(|st: &mut GalleryState, k, _| st.feedback.message.info(format!("Click trigger item {k}")))
    .build(cx);

    // 8. 触发事件 (demo/event.tsx)
    let d_event = Dropdown::new(
        "dd-doc-event",
        link_trigger("dd-event-tr", "Hover me, Click menu item", cx),
        three_link_items("ev"),
    )
    .on_select(|st: &mut GalleryState, k, _| st.feedback.message.info(format!("Click on item {k}")))
    .build(cx);

    // 9. 带下拉框的按钮 (demo/dropdown-button.tsx)
    let btn_items = vec![
        DropdownItem::new("1", "1st menu item").icon(&icons::USER),
        DropdownItem::new("2", "2nd menu item").icon(&icons::USER),
        DropdownItem::new("3", "3rd menu item").icon(&icons::USER).danger(true),
        DropdownItem::new("4", "4rd menu item")
            .icon(&icons::USER)
            .danger(true)
            .disabled(true),
    ];
    let d_buttons = row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .center_y()
        .child(
            DropdownButton::new("dd-doc-split", "Dropdown", btn_items.clone())
                .icon(&icons::ELLIPSIS)
                .open(s.dropdown_btn_open)
                .on_press(|st: &mut GalleryState| st.feedback.message.info("Click on left button."))
                .on_toggle(|st: &mut GalleryState| st.dropdown_btn_open = !st.dropdown_btn_open)
                .on_close(|st: &mut GalleryState, _| st.dropdown_btn_open = false)
                .on_select(|st: &mut GalleryState, _, _| st.feedback.message.info("Click on menu item."))
                .build(cx),
        )
        .child(
            DropdownButton::new("dd-doc-user", "Dropdown", btn_items.clone())
                .icon(&icons::USER)
                .on_press(|st: &mut GalleryState| st.feedback.message.info("Click on left button."))
                .on_select(|st: &mut GalleryState, _, _| st.feedback.message.info("Click on menu item."))
                .build(cx),
        )
        .child(
            DropdownButton::new("dd-doc-dis", "Dropdown", btn_items.clone())
                .icon(&icons::ELLIPSIS)
                .disabled(true)
                .build(cx),
        )
        .child(
            Tooltip::new(
                "dd-btn-tip",
                "tooltip",
                DropdownButton::new("dd-doc-tip-btn", "With Tooltip", btn_items.clone())
                    .icon(&icons::ELLIPSIS)
                    .on_press(|st: &mut GalleryState| st.feedback.message.info("Click on left button."))
                    .on_select(|st: &mut GalleryState, _, _| st.feedback.message.info("Click on menu item."))
                    .build(cx),
            )
            .build(cx),
        )
        .child(
            Dropdown::new(
                "dd-doc-single-btn",
                Button::new("Button")
                    .key("dd-single-btn-tr")
                    .icon(&icons::DOWN)
                    .icon_end(true)
                    .on_press(|st: &mut GalleryState| st.feedback.message.info("Click on button."))
                    .build(cx),
                btn_items.clone(),
            )
            .on_select(|st: &mut GalleryState, _, _| st.feedback.message.info("Click on menu item."))
            .build(cx),
        )
        .child(
            DropdownButton::new("dd-doc-dng", "Danger", btn_items)
                .icon(&icons::ELLIPSIS)
                .danger(true)
                .on_press(|st: &mut GalleryState| st.feedback.message.warning("Danger action"))
                .on_select(|st: &mut GalleryState, k, _| st.feedback.message.warning(format!("Danger item {k}")))
                .build(cx),
        );

    // 10. 扩展菜单 (demo/custom-dropdown.tsx)
    let d_custom = Dropdown::new(
        "dd-doc-custom-pop",
        link_trigger("dd-custom-tr", "Hover me", cx),
        vec![
            DropdownItem::new("1", "1st menu item"),
            DropdownItem::new("2", "2nd menu item (disabled)").disabled(true),
            DropdownItem::new("3", "3rd menu item (disabled)").disabled(true),
        ],
    )
    .popup_footer(
        Button::new("Click me!")
            .key("dd-custom-foot-btn")
            .primary()
            .size(ComponentSize::Small)
            .on_press(|st: &mut GalleryState| st.feedback.message.success("Click me!"))
            .build(cx),
    )
    .build(cx);

    // 11. 多级菜单 (demo/sub-menu.tsx)
    let d_sub_menu = Dropdown::new(
        "dd-doc-submenu",
        link_trigger("dd-submenu-tr", "Cascading menu", cx),
        vec![
            DropdownItem::group(
                "1",
                "Group title",
                vec![
                    DropdownItem::new("1-1", "1st menu item"),
                    DropdownItem::new("1-2", "2nd menu item"),
                ],
            ),
            DropdownItem::submenu(
                "2",
                "sub menu",
                vec![
                    DropdownItem::new("2-1", "3rd menu item"),
                    DropdownItem::new("2-2", "4th menu item"),
                ],
            ),
            DropdownItem::submenu(
                "3",
                "disabled sub menu",
                vec![
                    DropdownItem::new("3-1", "5d menu item"),
                    DropdownItem::new("3-2", "6th menu item"),
                ],
            )
            .disabled(true),
        ],
    )
    .on_select(|st: &mut GalleryState, k, _| st.feedback.message.info(format!("Cascading select: {k}")))
    .build(cx);

    // 12. 菜单隐藏方式 (demo/overlay-open.tsx)
    let d_overlay_open = Dropdown::new(
        "dd-doc-stay",
        link_trigger("dd-stay-tr", "Hover me", cx),
        vec![
            DropdownItem::new("1", "Clicking me will not close the menu."),
            DropdownItem::new("2", "Clicking me will not close the menu also."),
            DropdownItem::new("3", "Clicking me will close the menu."),
        ],
    )
    .open(s.dropdown_open)
    .on_open_change(|st: &mut GalleryState, next, source, _| {
        if source == DropdownOpenSource::Trigger || next {
            st.dropdown_open = next;
        }
    })
    .on_select(|st: &mut GalleryState, k, _| {
        if k == "3" {
            st.dropdown_open = false;
        } else {
            st.feedback.message.info(format!("保持展开: {k}"));
        }
    })
    .build(cx);

    // 13. 右键菜单 (demo/context-menu.tsx)
    let d_context = Dropdown::new(
        "dd-doc-ctx",
        el().key("dd-ctx-area")
            .w_full()
            .h(200.0)
            .fill(theme.color_bg_layout)
            .center()
            .cursor(Cursor::Pointer)
            .child(
                text("Right Click on here")
                    .font(theme.font_base())
                    .color(theme.color_text_tertiary),
            ),
        vec![
            DropdownItem::new("1", "1st menu item"),
            DropdownItem::new("2", "2nd menu item"),
            DropdownItem::new("3", "3rd menu item"),
        ],
    )
    .trigger(DropdownTrigger::ContextMenu)
    .block(true)
    .on_select(|st: &mut GalleryState, k, _| st.feedback.message.info(format!("右键菜单项: {k}")))
    .build(cx);

    // 14. 加载中状态 (demo/loading.tsx)
    let load_items = vec![DropdownItem::new("1", "Submit and continue")];
    let d_loading = col()
        .w_full()
        .gap(16.0)
        .child(
            DropdownButton::new("dd-load-1", "Submit", load_items.clone())
                .primary()
                .loading(true)
                .icon(&icons::ELLIPSIS)
                .build(cx),
        )
        .child(
            DropdownButton::new("dd-load-2", "Submit", load_items.clone())
                .primary()
                .size(ComponentSize::Small)
                .loading(true)
                .icon(&icons::ELLIPSIS)
                .build(cx),
        )
        .child(
            DropdownButton::new("dd-load-3", "Submit", load_items.clone())
                .primary()
                .loading(loadings[0])
                .icon(&icons::ELLIPSIS)
                .on_press(|st: &mut GalleryState| {
                    mutate_doc::<DropdownLocal>(st, "dropdown", "state", |l| l.loadings[0] = !l.loadings[0]);
                })
                .build(cx),
        )
        .child(
            DropdownButton::new("dd-load-4", "Submit", load_items)
                .loading(loadings[1])
                .on_press(|st: &mut GalleryState| {
                    mutate_doc::<DropdownLocal>(st, "dropdown", "state", |l| l.loadings[1] = !l.loadings[1]);
                })
                .build(cx),
        );

    // 15. 菜单可选选择 (demo/selectable.tsx)
    let d_selectable = Dropdown::new(
        "dd-doc-sel",
        link_trigger("dd-sel-tr", "Selectable", cx),
        vec![
            DropdownItem::new("1", "Item 1").selected(sel_key == "1"),
            DropdownItem::new("2", "Item 2").selected(sel_key == "2"),
            DropdownItem::new("3", "Item 3").selected(sel_key == "3"),
        ],
    )
    .on_select(|st: &mut GalleryState, k, _| {
        mutate_doc::<DropdownLocal>(st, "dropdown", "state", |l| l.sel_key = k.to_owned());
    })
    .build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("dd-basic", "基本", "最简单的下拉菜单，默认悬停（Hover）触发展开，包含禁用项与危险项。", "Dropdown::new(\"dd\", trigger, items).build(&theme, layer)", d_basic),
            CodeBoxSpec::new("dd-extra", "额外节点", "使用 DropdownItem::extra 展示右侧快捷键提示（如 ⌘P / ⌘S）。", "DropdownItem::new(\"2\", \"Profile\").extra(\"⌘P\")", d_extra).ribbon("5.21.0"),
            CodeBoxSpec::new("dd-placement", "弹出位置", "支持 12 个不同方向的弹出位置（bottomLeft/topRight/leftTop/rightBottom 等）。", "Dropdown::new(\"dd\", trigger, items).placement(Placement::TopLeft).build(&theme, layer)", d_placement),
            CodeBoxSpec::new("dd-arrow", "箭头", "配置 arrow(true) 可以展示指向触发器的箭头。", "Dropdown::new(\"dd\", trigger, items).placement(pl).arrow(true).build(&theme, layer)", d_arrow),
            CodeBoxSpec::new("dd-item", "其他元素", "菜单中支持分割线（divider_before）与不可用菜单项（disabled）。", "DropdownItem::new(\"3\", \"3rd menu item\").disabled(true).divider_before()", d_item),
            CodeBoxSpec::new("dd-arrow-center", "箭头指向", "设置 arrow_point_at_center(true) 后，箭头将指向目标元素的中心。", "Dropdown::new(\"dd\", trigger, items).arrow_point_at_center(true).build(&theme, layer)", d_arrow_center),
            CodeBoxSpec::new("dd-trigger", "触发方式", "默认是移入触发菜单，设置 trigger(DropdownTrigger::Click) 改为点击触发。", "Dropdown::new(\"dd\", trigger, items).trigger(DropdownTrigger::Click).build(&theme, layer)", d_trigger),
            CodeBoxSpec::new("dd-event", "触发事件", "点击菜单项后会触发 on_select 事件回调，可以在此回调中处理对应菜单操作。", "Dropdown::new(\"dd\", trigger, items).on_select(|s, k, _| ...).build(&theme, layer)", d_event),
            CodeBoxSpec::new("dd-button", "带下拉框的按钮", "左边是功能按钮，右边是额外的相关功能菜单，支持自定义图标、禁用、危险态与 Tooltip。", "DropdownButton::new(\"dd-btn\", \"Dropdown\", items).icon(&icons::ELLIPSIS).build(&theme, layer)", d_buttons),
            CodeBoxSpec::new("dd-custom-dropdown", "扩展菜单", "使用 popup_footer 在菜单列表底部扩展自定义渲染区域。", "Dropdown::new(\"dd\", trigger, items).popup_footer(footer).build(&theme, layer)", d_custom),
            CodeBoxSpec::new("dd-sub-menu", "多级菜单", "传入分组 DropdownItem::group 与多级子菜单 DropdownItem::submenu，悬停右侧弹出次级面板。", "DropdownItem::submenu(\"2\", \"sub menu\", children)", d_sub_menu),
            CodeBoxSpec::new("dd-overlay-open", "菜单隐藏方式", "结合受控 open 与 on_open_change(open, source)，按需保持或关闭下拉菜单。", "Dropdown::new(\"dd\", trigger, items).open(s.open).on_open_change(|s, next, src, _| ...).build(&theme, layer)", d_overlay_open),
            CodeBoxSpec::new("dd-context-menu", "右键菜单", "默认移入触发，设置 trigger(DropdownTrigger::ContextMenu) 后将在右键点击位置弹出菜单。", "Dropdown::new(\"dd\", area, items).trigger(DropdownTrigger::ContextMenu).build(&theme, layer)", d_context),
            CodeBoxSpec::new("dd-loading", "加载中状态", "可为分体按钮左操作区设置 loading(true)，展现提交加载状态。", "DropdownButton::new(\"dd-load\", \"Submit\", items).primary().loading(true).build(&theme, layer)", d_loading),
            CodeBoxSpec::new("dd-selectable", "菜单可选选择", "为 DropdownItem 设置 selected(true) 呈现可单选高亮态。", "DropdownItem::new(\"3\", \"Item 3\").selected(sel == \"3\")", d_selectable),
        ],
        vec![
            ApiRow::new("trigger / triggers", "触发下拉的行为（Hover / Click / ContextMenu）", "DropdownTrigger / Vec<DropdownTrigger>", "Hover"),
            ApiRow::new("mouse_enter_delay / leave", "移入/移出延时（秒）", "f32 / f32", "0.15 / 0.10"),
            ApiRow::new("open / on_open_change", "受控显隐及变更回调 (open, source)", "Option<bool> / OpenChange", "None"),
            ApiRow::new("placement", "菜单弹出方位（12 种）", "Placement", "BottomLeft"),
            ApiRow::new("arrow / arrow_point_at_center", "是否显示箭头 / 箭头是否指向元素中心", "bool / bool", "false / false"),
            ApiRow::new("DropdownItem::group / submenu / label_slot", "分组标题项 / 多级子菜单项 / 自定义标签 Slot", "DropdownItem", "-"),
            ApiRow::new("popup_footer / popup_render / auto_close", "扩展底部节点 / 自定义弹层包装渲染 / 点击项自动关闭", "Option<El> / DropdownPopupRenderFn / bool", "None / true"),
            ApiRow::new("parts", "语义化结构样式覆盖", "PartModifiers<DropdownPart>", "Default"),
        ],
        vec![
            TokenRow::new("color_bg_elevated", "浮层容器背景色", "Color", "#FFFFFF / #1F1F1F"),
            TokenRow::new("border_radius_lg", "下拉浮层圆角半径", "f32", "8.0"),
            TokenRow::new("box_shadow_secondary", "官方三层浮层投影", "Vec<Shadow>", "boxShadowSecondary"),
            TokenRow::new("color_fill_tertiary", "普通下拉项悬停背景色", "Color", "rgba(0,0,0,0.04)"),
        ],
    )
}
