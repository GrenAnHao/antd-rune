//! Dedicated 1:1 Official Ant Design v6 `Button 按钮` documentation page (Screenshot 2).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, el, row};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

pub fn render(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    // ── Demo 0 (Left #1): 语法糖 (1:1 components/button/demo/basic.tsx, official 15px paddingInline) ──
    let demo_sugar = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Button::new("Primary Button")
                .key("btn-sugar-pri")
                .primary()
                .on_press_tx(|st: &mut GalleryState, tx| {
                    st.messages.push_timed(NoticeKind::Info, "Primary Button clicked", tx);
                })
                .build(theme),
        )
        .child(Button::new("Default Button").key("btn-sugar-def").build(theme))
        .child(Button::new("Dashed Button").key("btn-sugar-dsh").dashed().build(theme))
        .child(Button::new("Text Button").key("btn-sugar-txt").text_btn().build(theme))
        .child(Button::new("Link Button").key("btn-sugar-lnk").link_btn().build(theme));

    // ── Demo 1 (Right #1): 颜色与变体 (6x6 Matrix, 5.21.0 Ribbon) ─────────────
    let color_rows: [(ButtonColor, &str); 6] = [
        (ButtonColor::Default, "def"),
        (ButtonColor::Primary, "pri"),
        (ButtonColor::Danger, "dng"),
        (ButtonColor::Preset(PresetColor::Pink), "pnk"),
        (ButtonColor::Preset(PresetColor::Purple), "pur"),
        (ButtonColor::Preset(PresetColor::Cyan), "cyn"),
    ];
    let variants: [(ButtonVariant, &str); 6] = [
        (ButtonVariant::Solid, "Solid"),
        (ButtonVariant::Outlined, "Outlined"),
        (ButtonVariant::Dashed, "Dashed"),
        (ButtonVariant::Filled, "Filled"),
        (ButtonVariant::Text, "Text"),
        (ButtonVariant::Link, "Link"),
    ];
    let col_widths: [f32; 6] = [52.0, 68.0, 62.0, 52.0, 44.0, 44.0];
    let demo_matrix = col().gap(8.0).children(color_rows.into_iter().map(|(bc, ck)| {
        row().flex_wrap().gap(6.0).center_y().children(
            variants
                .into_iter()
                .zip(col_widths)
                .map(|((bv, vname), cw)| {
                    el().w(cw).child(
                        Button::new(vname)
                            .key(format!("btn-mat-{ck}-{vname}"))
                            .color(bc)
                            .variant(bv)
                            .size(ComponentSize::Small)
                            .block(true)
                            .build(theme),
                    )
                }),
        )
    }));

    // ── Demo 2 (Left #2): 按钮图标 ────────────────────────────────────────────
    let demo_icons = col()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::icon_only(&icons::SEARCH).key("btn-ic-1").primary().shape(ButtonShape::Circle).tooltip("search").build(theme))
                .child(Button::new("A").key("btn-ic-2").primary().shape(ButtonShape::Circle).build(theme))
                .child(Button::new("Search").key("btn-ic-3").primary().icon(&icons::SEARCH).build(theme))
                .child(Button::icon_only(&icons::SEARCH).key("btn-ic-4").shape(ButtonShape::Circle).tooltip("search").build(theme))
                .child(Button::new("Search").key("btn-ic-5").icon(&icons::SEARCH).build(theme)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::icon_only(&icons::SEARCH).key("btn-ic-6").shape(ButtonShape::Circle).tooltip("search").build(theme))
                .child(Button::new("Search").key("btn-ic-7").icon(&icons::SEARCH).build(theme))
                .child(Button::icon_only(&icons::SEARCH).key("btn-ic-8").dashed().shape(ButtonShape::Circle).tooltip("search").build(theme))
                .child(Button::new("Search").key("btn-ic-9").dashed().icon(&icons::SEARCH).build(theme))
                .child(Button::icon_only(&icons::SEARCH).key("btn-ic-10").tooltip("search").build(theme)),
        );

    // ── Demo 3 (Right #2): 按钮图标位置 (start | end, 5.17.0 Ribbon) ──────────
    let is_end = s.btn_icon_pos == "end";
    let demo_icon_pos = col()
        .gap(12.0)
        .child(
            RadioGroup::new(
                "btn-pos-rg",
                vec![
                    ChoiceOption::new("start", "start"),
                    ChoiceOption::new("end", "end"),
                ],
                s.btn_icon_pos.clone(),
            )
            .option_type(RadioOptionType::Button)
            .on_change(|st: &mut GalleryState, v, _| st.btn_icon_pos = v.to_owned())
            .build(theme),
        )
        .child(Divider::new().orientation(DividerOrientation::Left).text("Preview").build(theme))
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::icon_only(&icons::SEARCH).key("btn-ip-1").primary().shape(ButtonShape::Circle).tooltip("search").build(theme))
                .child(Button::new("A").key("btn-ip-2").primary().shape(ButtonShape::Circle).build(theme))
                .child(Button::new("Search").key("btn-ip-3").primary().icon(&icons::SEARCH).icon_end(is_end).build(theme))
                .child(Button::icon_only(&icons::SEARCH).key("btn-ip-4").shape(ButtonShape::Circle).tooltip("search").build(theme))
                .child(Button::new("Search").key("btn-ip-5").icon(&icons::SEARCH).icon_end(is_end).build(theme)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::icon_only(&icons::SEARCH).key("btn-ip-6").shape(ButtonShape::Circle).tooltip("search").build(theme))
                .child(Button::new("Search").key("btn-ip-7").icon(&icons::SEARCH).icon_end(is_end).build(theme))
                .child(Button::new("Search").key("btn-ip-8").dashed().icon(&icons::SEARCH).icon_end(is_end).build(theme))
                .child(Button::new("Loading").key("btn-ip-load").primary().loading(true).icon_end(is_end).build(theme)),
        );

    // ── Demo 4 (Left #3): 按钮尺寸 (Large | Medium | Small) ───────────────────
    let size_key = match s.btn_size_demo {
        ComponentSize::Large => "Large",
        ComponentSize::Middle => "Medium",
        ComponentSize::Small => "Small",
    };
    let sz = s.btn_size_demo;
    let demo_sizes = col()
        .gap(12.0)
        .child(
            RadioGroup::new(
                "btn-size-rg",
                vec![
                    ChoiceOption::new("Large", "Large"),
                    ChoiceOption::new("Medium", "Medium"),
                    ChoiceOption::new("Small", "Small"),
                ],
                size_key,
            )
            .option_type(RadioOptionType::Button)
            .on_change(|st: &mut GalleryState, v, _| {
                st.btn_size_demo = match v {
                    "Large" => ComponentSize::Large,
                    "Small" => ComponentSize::Small,
                    _ => ComponentSize::Middle,
                };
            })
            .build(theme),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::new("Primary").key("btn-sz-pri").primary().size(sz).build(theme))
                .child(Button::new("Default").key("btn-sz-def").size(sz).build(theme))
                .child(Button::new("Dashed").key("btn-sz-dsh").dashed().size(sz).build(theme))
                .child(Button::new("Link").key("btn-sz-lnk").link_btn().size(sz).build(theme)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::icon_only(&icons::DOWNLOAD).key("btn-sz-dl1").primary().size(sz).tooltip("Download").build(theme))
                .child(Button::icon_only(&icons::DOWNLOAD).key("btn-sz-dl2").primary().shape(ButtonShape::Circle).size(sz).tooltip("Download").build(theme))
                .child(Button::new("Download").key("btn-sz-dl3").primary().shape(ButtonShape::Round).icon(&icons::DOWNLOAD).size(sz).build(theme)),
        );

    // ── Demo 5 (Right #3): 不可用状态 ─────────────────────────────────────────
    let dis = s.btn_disabled_demo;
    let demo_disabled = col()
        .gap(10.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Switch::new("btn-dis-sw", dis)
                        .small(true)
                        .label("切换禁用状态")
                        .on_change(|st: &mut GalleryState| st.btn_disabled_demo = !st.btn_disabled_demo)
                        .build(theme),
                )
                .child(Text::new("切换 Disabled 状态").secondary().build(theme)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Button::new("Primary").key("btn-dis-1").primary().build(theme))
                .child(Button::new("Primary(disabled)").key("btn-dis-2").primary().disabled(dis).build(theme)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Button::new("Default").key("btn-dis-3").build(theme))
                .child(Button::new("Default(disabled)").key("btn-dis-4").disabled(dis).build(theme)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Button::new("Dashed").key("btn-dis-5").dashed().build(theme))
                .child(Button::new("Dashed(disabled)").key("btn-dis-6").dashed().disabled(dis).build(theme)),
        );

    // ── Demo 6 (Left #4): 加载中状态 & 组合按钮 ───────────────────────────────
    let demo_loading = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::new("Loading").key("btn-ld-static").primary().loading(true).build(theme))
                .child(
                    Button::new(if s.button_loading { "Submitting..." } else { "Click me!" })
                        .key("btn-ld-toggle")
                        .primary()
                        .icon(&icons::RELOAD)
                        .loading(s.button_loading)
                        .on_press(|st: &mut GalleryState| st.button_loading = !st.button_loading)
                        .build(theme),
                )
                .child(
                    Button::new("Reset")
                        .key("btn-ld-reset")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| st.button_loading = false)
                        .build(theme),
                ),
        )
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(
                    ButtonGroup::new()
                        .key("btn-grp-demo")
                        .child(Button::new("Left").key("btn-grp-left").icon(&icons::LEFT).build(theme))
                        .child(Button::new("Middle").key("btn-grp-mid").build(theme))
                        .child(Button::new("Right").key("btn-grp-right").icon(&icons::RIGHT).icon_end(true).build(theme))
                        .build(theme),
                ),
        )
        .child(Button::new("Block Primary Button").key("btn-blk-pri").primary().block(true).build(theme));

    // ── Demo 7 (Right #4): 危险按钮与幽灵按钮 ─────────────────────────────────
    let demo_danger_ghost = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Button::new("Primary").key("btn-dg-1").primary().danger(true).build(theme))
                .child(Button::new("Default").key("btn-dg-2").danger(true).build(theme))
                .child(Button::new("Dashed").key("btn-dg-3").dashed().danger(true).build(theme))
                .child(Button::new("Text").key("btn-dg-4").text_btn().danger(true).build(theme))
                .child(Button::new("Link").key("btn-dg-5").link_btn().danger(true).build(theme)),
        )
        .child(
            el().w_full()
                .padding(14.0)
                .radius(theme.border_radius)
                .fill(hex(0x8C9AA6))
                .child(
                    row()
                        .flex_wrap()
                        .gap(8.0)
                        .child(Button::new("Primary").key("btn-gh-1").primary().ghost(true).build(theme))
                        .child(Button::new("Default").key("btn-gh-2").ghost(true).build(theme))
                        .child(Button::new("Dashed").key("btn-gh-3").dashed().ghost(true).build(theme))
                        .child(Button::new("Danger").key("btn-gh-4").primary().danger(true).ghost(true).build(theme)),
                ),
        );

    // ── Demo 8 (Left #5): 渐变按钮 (1:1 components/button/demo/linear-gradient.tsx) ──
    let demo_gradient = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Button::new("Gradient Button")
                .key("btn-grad-primary")
                .primary()
                .size(ComponentSize::Large)
                .icon(&icons::ANT_DESIGN)
                .gradient(135.0, hex(0x6253E1), hex(0x04BEFE))
                .build(theme),
        )
        .child(
            Button::new("Button")
                .key("btn-grad-default")
                .size(ComponentSize::Large)
                .build(theme),
        );

    // ── Demo 9 (Right #5): 自定义按钮波纹 (Wave 开关与多色弥散对比) ───────────────
    let demo_wave = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(Button::new("Disabled Wave").key("btn-wave-off").primary().wave(false).build(theme))
        .child(Button::new("Default Wave").key("btn-wave-def").primary().build(theme))
        .child(Button::new("Danger Wave").key("btn-wave-dng").primary().danger(true).build(theme))
        .child(
            Button::new("Gradient Wave")
                .key("btn-wave-grad")
                .primary()
                .gradient(135.0, hex(0x6253E1), hex(0x04BEFE))
                .build(theme),
        );

    let demos = vec![
        CodeBoxSpec::new(
            "button-sugar",
            "语法糖",
            "通过 type 语法糖，使用预设的按钮样式：主按钮、次按钮、虚线按钮、文本按钮和链接按钮。推荐主按钮在同一个操作区域最多出现一次。",
            "Button::new(\"Primary Button\").primary().build(&theme)\nButton::new(\"Default Button\").build(&theme)\nButton::new(\"Dashed Button\").dashed().build(&theme)\nButton::new(\"Text Button\").text_btn().build(&theme)\nButton::new(\"Link Button\").link_btn().build(&theme)",
            demo_sugar,
        ),
        CodeBoxSpec::new(
            "button-color-variant",
            "颜色与变体",
            "同时设置 color 和 variant 属性，可以衍生出更多的变体按钮（Default / Primary / Danger / Pink / Purple / Cyan × Solid / Outlined / Dashed / Filled / Text / Link）。",
            "Button::new(\"Solid\").color(ButtonColor::Default).variant(ButtonVariant::Solid).build(&theme)\nButton::new(\"Filled\").color(ButtonColor::Preset(PresetColor::Pink)).variant(ButtonVariant::Filled).build(&theme)",
            demo_matrix,
        )
        .ribbon("5.21.0"),
        CodeBoxSpec::new(
            "button-icon",
            "按钮图标",
            "可以通过 icon 属性添加图标，或使用 Button::icon_only 配合 ButtonShape::Circle 创建纯图标圆形按钮。",
            "Button::icon_only(&icons::SEARCH).primary().shape(ButtonShape::Circle).build(&theme)\nButton::new(\"Search\").primary().icon(&icons::SEARCH).build(&theme)",
            demo_icons,
        ),
        CodeBoxSpec::new(
            "button-icon-pos",
            "按钮图标位置",
            "通过 icon_end(true | false) 控制按钮图标位于文字起始端（start）或末尾端（end）。",
            "Button::new(\"Search\")\n    .primary()\n    .icon(&icons::SEARCH)\n    .icon_end(s.btn_icon_pos == \"end\")\n    .build(&theme)",
            demo_icon_pos,
        )
        .ribbon("5.17.0"),
        CodeBoxSpec::new(
            "button-size",
            "按钮尺寸",
            "按钮有大、中、小三种尺寸。通过设置 size 为 ComponentSize::{Large, Middle, Small} 分别把按钮设为 40px、32px、24px 高度。",
            "Button::new(\"Primary\").primary().size(ComponentSize::Large).build(&theme)",
            demo_sizes,
        ),
        CodeBoxSpec::new(
            "button-disabled",
            "不可用状态",
            "添加 disabled(true) 属性即可让按钮处于不可用状态，同时自动屏蔽点击与回车事件。",
            "Button::new(\"Primary(disabled)\").primary().disabled(true).build(&theme)",
            demo_disabled,
        ),
        CodeBoxSpec::new(
            "button-loading",
            "加载中状态",
            "添加 loading(true) 即可让按钮处于加载状态并阻止重复触发；配合 ButtonGroup 或 block(true) 适配工具栏与通栏布局。",
            "Button::new(\"Click me!\").primary().loading(s.button_loading)\n    .on_press(|st: &mut State| st.button_loading = true).build(&theme)",
            demo_loading,
        ),
        CodeBoxSpec::new(
            "button-danger-ghost",
            "危险与幽灵按钮",
            "危险按钮（danger）用于删除/权限变更等高风险行动点；幽灵按钮（ghost）将背景透明化，常用于有色背景或复杂海报表面。",
            "Button::new(\"Danger\").primary().danger(true).build(&theme)\nButton::new(\"Ghost\").ghost(true).build(&theme)",
            demo_danger_ghost,
        ),
        CodeBoxSpec::new(
            "button-linear-gradient",
            "渐变按钮",
            "自定义为渐变背景按钮（1:1 复刻官方 linear-gradient(135deg, #6253e1, #04befe)，悬停 0.3s 平滑过渡至主色并支持点击弥散波纹）。",
            "Button::new(\"Gradient Button\")\n    .primary()\n    .size(ComponentSize::Large)\n    .icon(&icons::ANT_DESIGN)\n    .gradient(135.0, hex(0x6253E1), hex(0x04BEFE))\n    .build(&theme)\nButton::new(\"Button\").size(ComponentSize::Large).build(&theme)",
            demo_gradient,
        ),
        CodeBoxSpec::new(
            "button-wave",
            "自定义按钮波纹",
            "默认点击触发柔和外扩的高斯弥散波纹；可通过 .wave(false) 关闭指定按钮的点击波纹。",
            "Button::new(\"Disabled Wave\").primary().wave(false).build(&theme)\nButton::new(\"Default Wave\").primary().build(&theme)",
            demo_wave,
        ),
    ];

    let api = vec![
        ApiRow::new("button_type", "设置按钮语法糖类型", "ButtonType (Default | Primary | Dashed | Text | Link)", "Default"),
        ApiRow::new("color", "设置按钮语义/预设颜色", "ButtonColor (Default | Primary | Danger | Preset(PresetColor))", "Default"),
        ApiRow::new("variant", "设置按钮视觉形态变体", "ButtonVariant (Solid | Outlined | Dashed | Filled | Text | Link)", "Outlined"),
        ApiRow::new("shape", "设置按钮圆角形状", "ButtonShape (Default | Circle | Round)", "Default"),
        ApiRow::new("size", "设置按钮尺寸", "ComponentSize (Large | Middle | Small)", "Middle"),
        ApiRow::new("icon / icon_end", "设置按钮矢量图标及前/后位置", "&'static Icon / bool", "None / false"),
        ApiRow::new("gradient / gradient_stops", "设置 CSS 角度线性渐变背景（悬停平滑淡出至主色）", "(f32, Color, Color) / (f32, Vec<(f32, Color)>)", "None"),
        ApiRow::new("loading", "设置按钮载入状态并拦截重复点击", "bool", "false"),
        ApiRow::new("disabled", "按钮失效状态", "bool", "false"),
        ApiRow::new("danger / ghost / block", "危险态、透明幽灵态、100% 宽度通栏态", "bool", "false"),
        ApiRow::new("wave", "点击外扩波纹动效开关（仿 Ant Design Wave）", "bool", "true"),
        ApiRow::new("on_press", "点击或键盘聚焦回车回调", "Fn(&mut S) + 'static", "-"),
    ];

    let tokens = vec![
        TokenRow::new("button_font_weight", "按钮文字字重", "f32", "400.0"),
        TokenRow::new("button_primary_color", "主按钮与实心色按钮前景文字颜色", "Color", "#FFFFFF"),
        TokenRow::new("control_height", "Middle 标准按钮高度（LG=40, SM=24）", "f32", "32.0"),
        TokenRow::new("border_radius", "默认圆角半径（LG=8, SM=4）", "f32", "6.0"),
    ];

    render_doc_page(meta, s, theme, true, demos, api, tokens)
}
