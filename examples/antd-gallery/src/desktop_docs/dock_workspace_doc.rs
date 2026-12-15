//! Interactive Desktop Showcase for `SplitWorkspace` & `DockPanel` (`desktop-dock-workspace`).

use antd_rune::desktop::{DockPanel, DockTab, SplitWorkspace, WorkspaceNode};
use antd_rune::icons;
use antd_rune::locale::is_zh_cn_tag;
use antd_rune::prelude::*;
use rune::{El, TextStyle, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::desktop_docs::state::default_dock_layout;
use crate::state::GalleryState;

fn tab_body(title: &str, body: &str, theme: &AntTheme) -> El {
    col()
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .padding(12.0)
        .gap(6.0)
        .child(text(title.to_owned()).font(theme.font_strong()).color(theme.color_text))
        .child(
            text(body.to_owned())
                .font(theme.font_sm())
                .color(theme.color_text_secondary)
                .wrap(),
        )
}

pub fn doc_dock_workspace(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = is_zh_cn_tag(cx.locale().lang_tag());
    let ds = &s.desktop;

    // 1. Nested SplitWorkspace (`ddw-split-dock`) with sash drag, Escape rollback, dblclick reset, snap collapse & JSON snapshot
    let toolbar = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Button::new(if is_zh { "保存布局 JSON" } else { "Save Snapshot" })
                .key("ddw-save-json-btn")
                .size(ComponentSize::Small)
                .button_type(ButtonType::Primary)
                .icon(&icons::SAVE)
                .on_press(|st: &mut GalleryState| {
                    if let Ok(json) = st.desktop.dock_layout.to_json() {
                        st.desktop.dock_saved_json = json;
                        st.desktop.dock_last_event = "Saved JSON snapshot".into();
                    }
                })
                .build(cx),
        )
        .child(
            Button::new(if is_zh { "恢复已保存快照" } else { "Restore Snapshot" })
                .key("ddw-restore-json-btn")
                .size(ComponentSize::Small)
                .icon(&icons::EXPORT)
                .on_press(|st: &mut GalleryState| {
                    if let Ok(tree) = WorkspaceNode::from_json(&st.desktop.dock_saved_json) {
                        st.desktop.dock_layout = tree;
                        st.desktop.dock_last_event = "Restored JSON snapshot".into();
                    }
                })
                .build(cx),
        )
        .child(
            Button::new(if is_zh { "重置分栏比例" } else { "Reset Layout" })
                .key("ddw-reset-layout-btn")
                .size(ComponentSize::Small)
                .icon(&icons::RELOAD)
                .on_press(|st: &mut GalleryState| {
                    st.desktop.dock_layout = default_dock_layout();
                    st.desktop.dock_last_event = "Reset default layout".into();
                })
                .build(cx),
        )
        .child(
            Tag::new(ds.dock_last_event.clone())
                .color(TagColor::Processing)
                .build(cx),
        );

    let ws = SplitWorkspace::controlled("ddw-workspace", ds.dock_layout.clone())
        .tab_content(
            "files",
            Slot::render(|scx| {
                let th = scx.theme();
                tab_body(
                    "src/",
                    "Cargo.toml\nsrc/main.rs\nsrc/desktop_docs/\n  window_chrome_doc.rs\n  dock_workspace_doc.rs",
                    th,
                )
            }),
        )
        .tab_content(
            "outline",
            Slot::render(|scx| {
                let th = scx.theme();
                tab_body("Outline Symbols", "fn main()\nstruct DockWorkspace\nenum SplitAxis", th)
            }),
        )
        .tab_content(
            "main-rs",
            Slot::render(|scx| {
                let th = scx.theme();
                tab_body(
                    "main.rs",
                    "SplitWorkspace::controlled(\"ide\", layout)\n  .on_change::<AppState>(|s, next, _| s.layout = next)\n  .build(cx);",
                    th,
                )
            }),
        )
        .tab_content(
            "layout-json",
            Slot::render(|scx| {
                let th = scx.theme();
                tab_body("layout.json", "Draggable sash splits + snap collapse + maximize/restore persisted cleanly as JSON.", th)
            }),
        )
        .tab_content(
            "terminal",
            Slot::render(|scx| {
                let th = scx.theme();
                tab_body("Build Output", "$ cargo check --workspace\nFinished `dev` profile: 0 warnings", th)
            }),
        )
        .tab_content(
            "problems",
            Slot::render(|scx| {
                let th = scx.theme();
                tab_body("Diagnostics", "0 errors, 0 warnings across workspace", th)
            }),
        )
        .on_change::<GalleryState>(|st, next, _| {
            st.desktop.dock_layout = next;
            st.desktop.dock_last_event = "Workspace updated".into();
        })
        .build(cx);

    let d_split_dock = col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(toolbar)
        .child(
            el().key("ddw-ws-shell")
                .w_full()
                .h(380.0)
                .clip_x()
                .clip_y()
                .radius(theme.border_radius_lg)
                .border(1.0, theme.color_border_secondary)
                .child(ws),
        )
        .child(
            text(if is_zh {
                "交互说明：拖拽分隔条调整比例（按 Escape 取消并回滚），双击分隔条恢复默认比例，拖拽超过最小阈值自动吸附折叠，点击标题栏可最大化/还原单面板。"
            } else {
                "Drag sashes to resize (Escape rolls back), double-click sashes to reset ratios, drag past min-threshold to snap collapse, and maximize/restore any dock panel."
            })
            .font(theme.font_sm())
            .color(theme.color_text_secondary)
            .wrap(),
        );

    // 2. Standalone DockPanel + Serializable Layout JSON Inspector (`ddw-snapshot`)
    let standalone_panel = DockPanel::new("ddw-standalone-panel")
        .tab(
            DockTab::new(
                "logs",
                if is_zh { "实时日志" } else { "Runtime Logs" },
                Slot::render(|scx| {
                    let th = scx.theme();
                    tab_body("Telemetry Stream", "[02:14:08] DX12 Frame 0-FPS idle verified\n[02:14:09] WidgetStore sweep clean", th)
                }),
            )
            .icon(&icons::CODE)
            .closable(false),
        )
        .tab(
            DockTab::new(
                "metrics",
                if is_zh { "帧耗时" } else { "Frame Timing" },
                Slot::render(|scx| {
                    let th = scx.theme();
                    tab_body("GPU Budget", "Layout: 0.4ms | Text shaping: 0.3ms | Draw: 0.9ms", th)
                }),
            )
            .icon(&icons::DASHBOARD),
        )
        .tab(
            DockTab::new(
                "events",
                if is_zh { "快照 JSON" } else { "Snapshot JSON" },
                Slot::render({
                    let snap = ds.dock_saved_json.clone();
                    move |scx| {
                        let th = scx.theme();
                        text(snap.clone())
                            .font(TextStyle::new(12.0, 400.0).mono())
                            .color(th.color_text_secondary)
                            .selectable(true)
                            .wrap()
                    }
                }),
            )
            .icon(&icons::SETTING),
        )
        .active_tab(ds.dock_panel_active.clone())
        .maximized(ds.dock_panel_maximized)
        .collapsed(ds.dock_panel_collapsed)
        .collapsible(true)
        .maximizable(true)
        .on_tab_change::<GalleryState>(|st, id, _| {
            st.desktop.dock_panel_active = id.to_owned();
        })
        .on_maximize_change::<GalleryState>(|st, max, _| {
            st.desktop.dock_panel_maximized = max;
        })
        .on_collapse_change::<GalleryState>(|st, col_flag, _| {
            st.desktop.dock_panel_collapsed = col_flag;
        })
        .build(cx);

    let d_snapshot = col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(
            el().key("ddw-panel-box")
                .w_full()
                .h(if ds.dock_panel_collapsed { 44.0 } else { 190.0 })
                .clip_x()
                .clip_y()
                .radius(theme.border_radius)
                .border(1.0, theme.color_border_secondary)
                .child(standalone_panel),
        );

    let demos = vec![
        CodeBoxSpec::new(
            "ddw-split-dock",
            if is_zh { "嵌套 SplitWorkspace 与布局快照序列化" } else { "Nested SplitWorkspace & JSON Snapshot" },
            if is_zh {
                "递归组合横向/纵向分栏，内建 DragSession 无漂移拖拽与 Escape 回滚、双轴裁剪零反弹折叠、双击还原比例与 JSON 导入导出。"
            } else {
                "Recursive horizontal/vertical splits with zero-drift sash DragSession, Escape rollback, dual-axis snap collapse, double-click reset, and JSON snapshots."
            },
            r#"let layout = WorkspaceNode::split("root", SplitAxis::Horizontal, vec![explorer, editor_col]);
SplitWorkspace::controlled("ws", layout)
    .on_change::<AppState>(|s, next, _| s.layout = next)
    .build(cx)"#,
            d_split_dock,
        ),
        CodeBoxSpec::new(
            "ddw-snapshot",
            if is_zh { "独立 DockPanel 与可关闭/折叠/最大化标签页" } else { "Standalone DockPanel Tabs, Collapse & Maximize" },
            if is_zh {
                "支持动态标签页切换、关闭图标、折叠/展开、全工作区单面板最大化以及通过 DesktopLocale 本地化的操作提示。"
            } else {
                "Supports closable tabs, header collapse/expand, maximize/restore actions, and lazy DesktopLocale action tooltips."
            },
            r#"DockPanel::new("logs-panel")
    .tab(DockTab::new("logs", "Logs", content).closable(false))
    .collapsible(true)
    .maximizable(true)
    .build(cx)"#,
            d_snapshot,
        ),
    ];

    let api_rows = vec![
        ApiRow::new("WorkspaceNode::split", if is_zh { "构造嵌套分栏节点" } else { "Construct nested split container" }, "WorkspaceNode", "-"),
        ApiRow::new("to_json / from_json", if is_zh { "布局树序列化与恢复" } else { "Serialize/restore layout tree" }, "Result<String / Self>", "-"),
        ApiRow::new("DockPanel::collapsible", if is_zh { "启用面板折叠按钮与阈值吸附" } else { "Enable collapse toggle" }, "bool", "true"),
        ApiRow::new("SplitWorkspace::on_change", if is_zh { "拖拽/切换/最大化状态回写" } else { "Workspace tree mutation callback" }, "Fn(&mut S, WorkspaceNode, &mut Tx)", "-"),
    ];

    let token_rows = vec![
        TokenRow::new("color_bg_container", if is_zh { "工作区面板主体色" } else { "Dock panel body surface" }, "Color", "colorBgContainer"),
        TokenRow::new("color_split", if is_zh { "拖拽分隔线(Sash)基色" } else { "Split sash resting stroke" }, "Color", "colorSplit"),
    ];

    render_doc_page(meta, s, cx, false, demos, api_rows, token_rows)
}
