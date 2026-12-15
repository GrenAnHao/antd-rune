//! Interactive Desktop Showcase for `TitleBar` and `WindowFrame` (`desktop-window-chrome`).

use antd_rune::desktop::{CaptionStyle, DesktopLocale, TitleBar, WindowFrame};
use antd_rune::icons;
use antd_rune::locale::is_zh_cn_tag;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

pub fn doc_window_chrome(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = is_zh_cn_tag(cx.locale().lang_tag());
    let dl = cx.locale_ext::<DesktopLocale>();
    let ds = &s.desktop;

    let style_str = match ds.caption_style {
        CaptionStyle::Auto => "auto",
        CaptionStyle::Windows => "windows",
        CaptionStyle::MacOs => "macos",
        CaptionStyle::None => "none",
    };

    // 1. Custom TitleBar + WindowFrame with drag spacer vs interactive slots (`dw-titlebar`)
    let controls_bar = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Segmented::new(
                "dw-caption-seg",
                vec![
                    SegmentedOption::new("auto", if is_zh { "自动" } else { "Auto" }),
                    SegmentedOption::new("windows", "Windows"),
                    SegmentedOption::new("macos", "macOS"),
                ],
                style_str,
            )
            .on_change(|st: &mut GalleryState, val, _| {
                st.desktop.caption_style = match val {
                    "windows" => CaptionStyle::Windows,
                    "macos" => CaptionStyle::MacOs,
                    _ => CaptionStyle::Auto,
                };
            })
            .build(cx),
        )
        .child(
            Button::new(if ds.window_focused {
                if is_zh { "失焦预览" } else { "Simulate Unfocused" }
            } else if is_zh {
                "恢复激活态"
            } else {
                "Focus Window"
            })
            .key("dw-focus-btn")
            .size(ComponentSize::Small)
            .on_press(|st: &mut GalleryState| {
                st.desktop.window_focused = !st.desktop.window_focused;
            })
            .build(cx),
        )
        .child(
            Button::new(if ds.window_maximized {
                dl.window_chrome.restore.clone()
            } else {
                dl.window_chrome.maximize.clone()
            })
            .key("dw-max-toggle-btn")
            .size(ComponentSize::Small)
            .on_press(|st: &mut GalleryState| {
                st.desktop.window_maximized = !st.desktop.window_maximized;
                st.desktop.push_window_log(if st.desktop.window_maximized {
                    "Maximize"
                } else {
                    "Restore"
                });
            })
            .build(cx),
        );

    let active_tab_c = ds.active_win_tab.clone();
    let tb_center = Slot::render(move |scx| {
        row()
            .key("dw-center-tabs")
            .gap(4.0)
            .center_y()
            .child(
                Button::new(if is_zh { "工作区" } else { "Workspace" })
                    .key("dw-tab-workspace")
                    .size(ComponentSize::Small)
                    .button_type(if active_tab_c == "workspace" {
                        ButtonType::Primary
                    } else {
                        ButtonType::Text
                    })
                    .on_press(|st: &mut GalleryState| {
                        st.desktop.active_win_tab = "workspace".into();
                    })
                    .build(scx),
            )
            .child(
                Button::new(if is_zh { "调试台" } else { "Inspector" })
                    .key("dw-tab-inspector")
                    .size(ComponentSize::Small)
                    .button_type(if active_tab_c == "inspector" {
                        ButtonType::Primary
                    } else {
                        ButtonType::Text
                    })
                    .on_press(|st: &mut GalleryState| {
                        st.desktop.active_win_tab = "inspector".into();
                    })
                    .build(scx),
            )
    });

    let tb_trailing = Slot::render(move |scx| {
        Button::new(if is_zh { "命令" } else { "Run" })
            .key("dw-trailing-action")
            .size(ComponentSize::Small)
            .icon(&icons::PLAY_CIRCLE)
            .on_press(|st: &mut GalleryState| {
                st.desktop.push_window_log("ToolbarAction(Run)");
                st.feedback.message.success(
                    if is_zh_cn_tag(st.locale.lang_tag()) {
                        "窗口工具栏槽位已触发（未误触拖拽）"
                    } else {
                        "Trailing slot clicked cleanly without dragging window"
                    },
                );
            })
            .build(scx)
    });

    let main_tb = TitleBar::new("dw-main-bar")
        .title(if is_zh { "Ant Design Rune Desktop 编辑器" } else { "Ant Design Rune Desktop Studio" })
        .icon(&icons::DESKTOP)
        .caption_style(ds.caption_style)
        .focused(ds.window_focused)
        .maximized(ds.window_maximized)
        .double_click_maximize(true)
        .center(tb_center)
        .trailing(tb_trailing)
        .on_action::<GalleryState>(|st, act, _| {
            if act == WindowAction::ToggleMaximize {
                st.desktop.window_maximized = !st.desktop.window_maximized;
            }
            st.desktop.push_window_log(format!("{act:?}"));
        });

    let frame_body = col()
        .w_full()
        .min_w(0.0)
        .padding(16.0)
        .gap(10.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Tag::new(if ds.window_focused {
                    if is_zh { "激活焦点" } else { "Focused" }
                } else if is_zh {
                    "未激活对比度"
                } else {
                    "Unfocused"
                }).color(if ds.window_focused { TagColor::Processing } else { TagColor::Default }).build(cx))
                .child(Tag::new(if ds.window_maximized {
                    if is_zh { "已最大化 (Restore)" } else { "Maximized (Restore)" }
                } else if is_zh {
                    "常规尺寸 (Maximize)"
                } else {
                    "Windowed (Maximize)"
                }).build(cx))
                .child(
                    text(format!(
                        "{}: {}",
                        if is_zh { "当前视图" } else { "Active View" },
                        ds.active_win_tab
                    ))
                    .font(theme.font_sm())
                    .color(theme.color_text_secondary)
                    .grow(1.0)
                    .min_w(0.0),
                ),
        )
        .child(
            text(format!(
                "{}: {}",
                if is_zh { "WindowAction 事件流" } else { "WindowAction log" },
                ds.window_action_log.join(" -> ")
            ))
            .key("dw-action-log")
            .font(theme.font_sm())
            .color(theme.color_text_tertiary)
            .wrap(),
        );

    let d_titlebar = col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(controls_bar)
        .child(
            WindowFrame::new("dw-frame-main")
                .title_bar(main_tb)
                .focused(ds.window_focused)
                .maximized(ds.window_maximized)
                .body(frame_body)
                .build(cx),
        );

    // 2. macOS Traffic Lights vs Unfocused Window Contrast (`dw-macos-focus`)
    let mac_focused_c = ds.mac_window_focused;
    let mac_tb = TitleBar::new("dw-mac-bar")
        .title(if is_zh { "macOS 交通灯 + 失焦降对比" } else { "macOS Traffic Lights & Focus Contrast" })
        .icon(&icons::APPLE_FILLED)
        .caption_style(CaptionStyle::MacOs)
        .focused(ds.mac_window_focused)
        .trailing(Slot::render(move |scx| {
            Button::new(if mac_focused_c {
                if is_zh { "切换失焦" } else { "Set Inactive" }
            } else if is_zh {
                "激活窗口"
            } else {
                "Activate"
            })
            .key("dw-mac-focus-btn")
            .size(ComponentSize::Small)
            .on_press(|st: &mut GalleryState| {
                st.desktop.mac_window_focused = !st.desktop.mac_window_focused;
            })
            .build(scx)
        }))
        .on_action::<GalleryState>(|st, act, _| {
            st.desktop.push_window_log(format!("Mac:{act:?}"));
        });

    let d_macos = col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(
            WindowFrame::new("dw-frame-mac")
                .title_bar(mac_tb)
                .focused(ds.mac_window_focused)
                .body(
                    el().w_full().padding(14.0).child(
                        text(if is_zh {
                            "激活与未激活状态会自动切换标题栏背景与前景对比度，双击空白拖拽区可触发最大化/还原。"
                        } else {
                            "Active vs inactive windows automatically adjust title bar surface and icon contrast; double-clicking the drag spacer toggles maximize/restore."
                        })
                        .font(theme.font_sm())
                        .color(theme.color_text_secondary)
                        .wrap(),
                    ),
                )
                .build(cx),
        );

    let demos = vec![
        CodeBoxSpec::new(
            "dw-titlebar",
            if is_zh { "桌面窗口框架与平台标题栏" } else { "TitleBar & WindowFrame" },
            if is_zh {
                "通过独立拖拽空白 spacer 与交互槽位隔离避免误拖拽；支持 Windows 标题栏按钮、macOS 交通灯与 DesktopHost 动作回放。"
            } else {
                "Isolates sibling drag spacer from interactive leading/center/trailing slots and routes minimize/maximize/restore/close through DesktopHost."
            },
            r#"let bar = TitleBar::new("main-tb")
    .title("Ant Design Rune Studio")
    .caption_style(CaptionStyle::Auto)
    .focused(focused)
    .maximized(maximized)
    .double_click_maximize(true)
    .on_action::<AppState>(|s, act, _| s.handle_window(act));
WindowFrame::new("win").title_bar(bar).body(content).build(cx)"#,
            d_titlebar,
        ),
        CodeBoxSpec::new(
            "dw-macos-focus",
            if is_zh { "macOS 交通灯与焦点对比度" } else { "macOS Traffic Lights & Focus Contrast" },
            if is_zh {
                "支持 CaptionStyle::MacOs 交通灯配色，并根据焦点状态自动降低背景/标题对比度，本地化提示由 DesktopLocale 驱动。"
            } else {
                "Renders macOS traffic-light caption controls and unfocused contrast dimming with lazy DesktopLocale tooltips."
            },
            r#"TitleBar::new("mac-tb")
    .caption_style(CaptionStyle::MacOs)
    .focused(is_active)
    .build(cx)"#,
            d_macos,
        ),
    ];

    let api_rows = vec![
        ApiRow::new("caption_style", if is_zh { "标题栏控制按钮样式" } else { "Caption button style" }, "CaptionStyle", "Auto"),
        ApiRow::new("focused", if is_zh { "控制激活/失焦标题栏对比度" } else { "Active vs unfocused contrast" }, "Option<bool>", "None"),
        ApiRow::new("maximized", if is_zh { "最大化/还原按钮受控态" } else { "Maximized/Restore controlled state" }, "Option<bool>", "None"),
        ApiRow::new("double_click_maximize", if is_zh { "双击拖拽区切换最大化" } else { "Double-click spacer toggles maximize" }, "bool", "false"),
        ApiRow::new("on_action::<S>", if is_zh { "窗口动作回调（含 StartDrag）" } else { "WindowAction callback" }, "Fn(&mut S, WindowAction, &mut Tx)", "-"),
    ];

    let token_rows = vec![
        TokenRow::new("color_bg_container", if is_zh { "激活标题栏背景" } else { "Focused bar background" }, "Color", "colorBgContainer"),
        TokenRow::new("color_bg_layout", if is_zh { "失焦标题栏背景" } else { "Unfocused bar background" }, "Color", "colorBgLayout"),
        TokenRow::new("density", if is_zh { "随 DensityProfile 自适应高度 (40px~30px)" } else { "Adapts bar height (40px to 30px)" }, "DensityProfile", "Standard"),
    ];

    render_doc_page(meta, s, cx, false, demos, api_rows, token_rows)
}
