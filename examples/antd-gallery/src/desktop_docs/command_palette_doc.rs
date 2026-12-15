//! Interactive Desktop Showcase for `CommandPalette` & `ShortcutRegistry` (`desktop-command-palette`).

use antd_rune::desktop::{
    CommandPalette, CommandSpec, KeyChord, PlatformTarget, ShortcutBinding, ShortcutRegistry,
};
use antd_rune::icons;
use antd_rune::locale::is_zh_cn_tag;
use antd_rune::prelude::*;
use rune::{El, Key, KeyEvent, Mods, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

pub fn build_palette_commands(is_zh: bool) -> Vec<CommandSpec> {
    vec![
        CommandSpec::new(
            "toggle-dark",
            if is_zh { "切换深色 / 浅色主题" } else { "Toggle Light / Dark Theme" },
        )
        .category(if is_zh { "主题" } else { "Appearance" })
        .icon(&icons::MOON)
        .chord(KeyChord::mod_key('d'))
        .on_execute::<GalleryState>(|st, _| {
            st.dark = !st.dark;
            st.desktop.palette_last_cmd = "toggle-dark".into();
        }),
        CommandSpec::new(
            "toggle-locale",
            if is_zh { "切换界面语言 (zh-CN / en-US)" } else { "Switch Language (en-US / zh-CN)" },
        )
        .category(if is_zh { "国际化" } else { "Locale" })
        .icon(&icons::TRANSLATION)
        .chord(KeyChord::mod_key('l'))
        .on_execute::<GalleryState>(|st, _| {
            st.toggle_locale();
            st.desktop.palette_last_cmd = "toggle-locale".into();
        }),
        CommandSpec::new(
            "cycle-density",
            if is_zh { "轮换组件密度 (Standard -> IdeDense)" } else { "Cycle Density Profile (Standard -> IdeDense)" },
        )
        .category(if is_zh { "布局" } else { "Layout" })
        .icon(&icons::SLIDERS)
        .on_execute::<GalleryState>(|st, _| {
            st.cycle_density();
            st.desktop.palette_last_cmd = "cycle-density".into();
        }),
        CommandSpec::new(
            "jump-grid",
            if is_zh { "跳转到 VirtualDataGrid 示例" } else { "Open VirtualDataGrid Showcase" },
        )
        .category(if is_zh { "导航" } else { "Navigation" })
        .icon(&icons::TABLE_ICON)
        .on_execute::<GalleryState>(|st, _| {
            st.desktop.palette_last_cmd = "jump-grid".into();
            st.open_desktop("desktop-data-grid");
        }),
        CommandSpec::new(
            "jump-dock",
            if is_zh { "跳转到 SplitWorkspace 示例" } else { "Open SplitWorkspace Showcase" },
        )
        .category(if is_zh { "导航" } else { "Navigation" })
        .icon(&icons::APPSTORE)
        .on_execute::<GalleryState>(|st, _| {
            st.desktop.palette_last_cmd = "jump-dock".into();
            st.open_desktop("desktop-dock-workspace");
        }),
    ]
}

pub fn doc_command_palette(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = is_zh_cn_tag(cx.locale().lang_tag());
    let ds = &s.desktop;

    // 1. Live CommandPalette (`Mod+K` + trigger button, fuzzy search, LRU recents) (`dcp-palette`)
    let palette_host = CommandPalette::new("dcp-palette-overlay")
        .commands(build_palette_commands(is_zh))
        .open(ds.palette_open)
        .platform(ds.palette_platform)
        .focus_return_to("dcp-open-btn")
        .on_open_change::<GalleryState>(|st, open, _| {
            st.desktop.palette_open = open;
        })
        .on_select::<GalleryState>(|st, id, _| {
            st.desktop.palette_last_cmd = id.to_owned();
        })
        .build(cx);

    let recent_ids = CommandPalette::recent_ids(cx, "dcp-palette-overlay");
    let open_hotkey_label = KeyChord::mod_key('k').format_for(ds.palette_platform, &cx.locale_ext::<antd_rune::desktop::DesktopLocale>().shortcuts);

    let d_palette = col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(palette_host)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new(format!(
                        "{} ({open_hotkey_label})",
                        if is_zh { "打开命令面板" } else { "Open Command Palette" }
                    ))
                    .key("dcp-open-btn")
                    .button_type(ButtonType::Primary)
                    .icon(&icons::SEARCH)
                    .on_press(|st: &mut GalleryState| {
                        st.desktop.palette_open = true;
                    })
                    .build(cx),
                )
                .child(
                    Segmented::new(
                        "dcp-platform-seg",
                        vec![
                            SegmentedOption::new("windows", "Windows / Linux"),
                            SegmentedOption::new("macos", "macOS"),
                        ],
                        if ds.palette_platform == PlatformTarget::Mac {
                            "macos"
                        } else {
                            "windows"
                        },
                    )
                    .on_change(|st: &mut GalleryState, v, _| {
                        st.desktop.palette_platform = if v == "macos" {
                            PlatformTarget::Mac
                        } else {
                            PlatformTarget::Windows
                        };
                    })
                    .build(cx),
                ),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .child(Tag::new(format!(
                    "{}: {}",
                    if is_zh { "最近执行" } else { "Last Executed" },
                    ds.palette_last_cmd
                )).color(TagColor::Processing).build(cx))
                .child(
                    text(format!(
                        "{}: {}",
                        if is_zh { "LRU 最近使用" } else { "Recent LRU" },
                        if recent_ids.is_empty() {
                            if is_zh { "暂无" } else { "empty" }.to_owned()
                        } else {
                            recent_ids.join(" > ")
                        }
                    ))
                    .key("dcp-recent-readout")
                    .font(theme.font_sm())
                    .color(theme.color_text_secondary)
                    .grow(1.0)
                    .min_w(0.0)
                    .wrap(),
                ),
        );

    // 2. ShortcutRegistry Scope Precedence + Conflict Diagnostics (`dcp-shortcuts`)
    let mut reg = ShortcutRegistry::new()
        .platform(ds.palette_platform)
        .with_scope_parent("editor", "workspace");
    reg.register(
        ShortcutBinding::new("global.save", KeyChord::mod_key('s'))
            .label(if is_zh { "全局保存" } else { "Global Save" })
            .global()
            .on_trigger::<GalleryState>(|st, _| {
                st.desktop.shortcut_last_trigger = "global.save".into();
            }),
    );
    reg.register(
        ShortcutBinding::new("editor.save", KeyChord::mod_key('s'))
            .label(if is_zh { "编辑器格式化并保存" } else { "Editor Format & Save" })
            .in_scope("editor")
            .on_trigger::<GalleryState>(|st, _| {
                st.desktop.shortcut_last_trigger = "editor.save".into();
            }),
    );
    reg.register(
        ShortcutBinding::new("editor.dup-1", KeyChord::mod_key('b'))
            .in_scope("editor")
            .label("Build Primary"),
    );
    reg.register(
        ShortcutBinding::new("editor.dup-2", KeyChord::mod_key('b'))
            .in_scope("editor")
            .label("Toggle Sidebar"),
    );

    let active_scope = (ds.shortcut_scope_mode == "editor").then_some("editor");
    let ctrl_s = KeyEvent {
        key: Key::Command('s'),
        mods: if ds.palette_platform == PlatformTarget::Mac {
            Mods::CMD
        } else {
            Mods::CTRL
        },
    };
    let resolved = reg
        .resolve_on(&ctrl_s, active_scope, ds.palette_platform)
        .map_or("none", |b| b.id.as_str());
    let conflicts = reg.conflicts_on(ds.palette_platform);
    let mod_s_label = KeyChord::mod_key('s').format_for(ds.palette_platform, &cx.locale_ext::<antd_rune::desktop::DesktopLocale>().shortcuts);

    let d_shortcuts = col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Segmented::new(
                        "dcp-scope-seg",
                        vec![
                            SegmentedOption::new("editor", if is_zh { "焦点作用域: editor" } else { "Focus Scope: editor" }),
                            SegmentedOption::new("global", if is_zh { "全局作用域: Global" } else { "Focus Scope: Global" }),
                        ],
                        ds.shortcut_scope_mode.clone(),
                    )
                    .on_change(|st: &mut GalleryState, val, _| {
                        st.desktop.shortcut_scope_mode = val.to_owned();
                    })
                    .build(cx),
                )
                .child(Tag::new(format!("{mod_s_label} -> {resolved}")).color(TagColor::Success).build(cx))
                .child(Tag::new(format!(
                    "{}: {}",
                    if is_zh { "同域冲突数" } else { "Conflicts" },
                    conflicts.len()
                )).color(if conflicts.is_empty() { TagColor::Default } else { TagColor::Warning }).build(cx)),
        )
        .child(
            text(format!(
                "{}: {} ({})",
                if is_zh { "检测到同作用域重复键冲突" } else { "Same-scope conflict detected" },
                conflicts
                    .first()
                    .map(|c| format!("{} vs {}", c.first_id, c.second_id))
                    .unwrap_or_else(|| "none".into()),
                ds.shortcut_last_trigger
            ))
            .key("dcp-conflict-readout")
            .font(theme.font_sm())
            .color(theme.color_text_secondary)
            .wrap(),
        );

    let demos = vec![
        CodeBoxSpec::new(
            "dcp-palette",
            if is_zh { "全局命令面板 (Mod+K + 模糊检索 + LRU)" } else { "CommandPalette (Mod+K + Fuzzy Search + LRU)" },
            if is_zh {
                "支持全局 Mod+K 或按钮触发，包含连续子序列模糊打分高亮、WidgetStore 持久化最近命令分组，以及 Escape 返回原触发焦点。"
            } else {
                "Opens via global Mod+K or trigger button with subsequence fuzzy scoring, WidgetStore LRU recents, and Escape focus return."
            },
            r#"CommandPalette::new("cmd-palette")
    .commands(specs)
    .open(state.palette_open)
    .focus_return_to("cmd-trigger")
    .on_open_change::<AppState>(|s, open, _| s.palette_open = open)
    .build(cx)"#,
            d_palette,
        ),
        CodeBoxSpec::new(
            "dcp-shortcuts",
            if is_zh { "作用域快捷键注册表与冲突诊断" } else { "ShortcutRegistry Precedence & Conflict Detection" },
            if is_zh {
                "子作用域优先于父作用域与全局热键；支持跨平台 Mod->Ctrl/⌘ 格式化与同域键位冲突静态报告。"
            } else {
                "Scoped bindings override parent/global scopes, format Mod chords per platform, and expose same-scope conflicts."
            },
            r#"let mut reg = ShortcutRegistry::new().with_scope_parent("editor", "workspace");
reg.register(ShortcutBinding::new("editor.save", KeyChord::mod_key('s')).in_scope("editor"));
let conflicts = reg.conflicts();"#,
            d_shortcuts,
        ),
    ];

    let api_rows = vec![
        ApiRow::new("hotkey", if is_zh { "面板默认唤起组合键" } else { "Activation chord" }, "Option<KeyChord>", "Mod+K"),
        ApiRow::new("max_recent", if is_zh { "最近使用条数上限" } else { "Max LRU recent entries" }, "usize", "5"),
        ApiRow::new("focus_return_to", if is_zh { "关闭后焦点回退键" } else { "Focus return element key" }, "Option<String>", "None"),
        ApiRow::new("conflicts_on", if is_zh { "按平台检测同作用域快捷键冲突" } else { "Detect duplicate chord conflicts" }, "Vec<ShortcutConflict>", "-"),
    ];

    let token_rows = vec![
        TokenRow::new("color_bg_elevated", if is_zh { "面板模态表面色" } else { "Palette modal surface" }, "Color", "colorBgElevated"),
        TokenRow::new("primary.bg", if is_zh { "高亮行与命中背景" } else { "Active row background" }, "Color", "primary.bg"),
    ];

    render_doc_page(meta, s, cx, false, demos, api_rows, token_rows)
}
