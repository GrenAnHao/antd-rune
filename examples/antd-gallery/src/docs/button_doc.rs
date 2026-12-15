//! Dedicated 1:1 Official Ant Design v6 `Button 按钮` documentation page.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, el, row};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Default)]
struct ButtonLocalState {
    custom_loading: bool,
    multi_open: bool,
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let local: ButtonLocalState = read_doc(cx, "state");
    let custom_loading = local.custom_loading;
    let multi_open = local.multi_open;

    // ── Demo 0 (Left #1): 语法糖 (components/button/demo/basic.tsx) ──────────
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
                    st.feedback.message.push_timed(NoticeKind::Info, "Primary Button clicked", tx);
                })
                .build(cx),
        )
        .child(
            Button::new("Default Button")
                .key("btn-sugar-def")
                .on_press_tx(|st: &mut GalleryState, tx| {
                    st.feedback.message.push_timed(NoticeKind::Info, "Default Button clicked", tx);
                })
                .build(cx),
        )
        .child(Button::new("Dashed Button").key("btn-sugar-dsh").dashed().build(cx))
        .child(Button::new("Text Button").key("btn-sugar-txt").text_btn().build(cx))
        .child(Button::new("Link Button").key("btn-sugar-lnk").link_btn().build(cx));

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
    let col_widths: [f32; 6] = [44.0, 60.0, 54.0, 44.0, 38.0, 36.0];
    let demo_matrix = col().gap(8.0).children(color_rows.into_iter().map(|(bc, ck)| {
        row().flex_wrap().gap(4.0).center_y().children(
            variants.into_iter().zip(col_widths).map(|((bv, vname), cw)| {
                el().w(cw).child(
                    Button::new(vname)
                        .key(format!("btn-mat-{ck}-{vname}"))
                        .color(bc)
                        .variant(bv)
                        .size(ComponentSize::Small)
                        .block(true)
                        .build(cx),
                )
            }),
        )
    }));

    // ── Demo 2 (Left #2): 按钮图标 (components/button/demo/icon.tsx) ─────────
    let demo_icons = col()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::icon_only(&icons::SEARCH).key("btn-ic-1").primary().shape(ButtonShape::Circle).tooltip("search").build(cx))
                .child(Button::new("A").key("btn-ic-2").primary().shape(ButtonShape::Circle).build(cx))
                .child(Button::new("Search").key("btn-ic-3").primary().icon(&icons::SEARCH).build(cx))
                .child(Button::icon_only(&icons::SEARCH).key("btn-ic-4").shape(ButtonShape::Circle).tooltip("search").build(cx))
                .child(Button::new("Search").key("btn-ic-5").icon(&icons::SEARCH).build(cx)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::icon_only(&icons::SEARCH).key("btn-ic-6").shape(ButtonShape::Circle).tooltip("search").build(cx))
                .child(Button::new("Search").key("btn-ic-7").icon(&icons::SEARCH).build(cx))
                .child(Button::icon_only(&icons::SEARCH).key("btn-ic-8").dashed().shape(ButtonShape::Circle).tooltip("search").build(cx))
                .child(Button::new("Search").key("btn-ic-9").dashed().icon(&icons::SEARCH).build(cx))
                .child(Button::icon_only(&icons::SEARCH).key("btn-ic-10").tooltip("search").build(cx)),
        );

    // ── Demo 3 (Right #2): 按钮图标位置 (5.17.0 Ribbon) ──────────────────────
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
            .build(cx),
        )
        .child(Divider::new().orientation(DividerOrientation::Left).text("Preview").plain(true).build(cx))
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::icon_only(&icons::SEARCH).key("btn-ip-1").primary().shape(ButtonShape::Circle).tooltip("search").build(cx))
                .child(Button::new("A").key("btn-ip-2").primary().shape(ButtonShape::Circle).build(cx))
                .child(Button::new("Search").key("btn-ip-3").primary().icon(&icons::SEARCH).icon_end(is_end).build(cx))
                .child(Button::icon_only(&icons::SEARCH).key("btn-ip-4").shape(ButtonShape::Circle).tooltip("search").build(cx))
                .child(Button::new("Search").key("btn-ip-5").icon(&icons::SEARCH).icon_end(is_end).build(cx)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::icon_only(&icons::SEARCH).key("btn-ip-6").shape(ButtonShape::Circle).tooltip("search").build(cx))
                .child(Button::new("Search").key("btn-ip-7").icon(&icons::SEARCH).icon_end(is_end).build(cx))
                .child(Button::new("Search").key("btn-ip-8").dashed().icon(&icons::SEARCH).icon_end(is_end).build(cx))
                .child(Button::new("Loading").key("btn-ip-load").primary().loading(true).icon_end(is_end).build(cx)),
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
            .build(cx),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::new("Primary").key("btn-sz-pri").primary().size(sz).build(cx))
                .child(Button::new("Default").key("btn-sz-def").size(sz).build(cx))
                .child(Button::new("Dashed").key("btn-sz-dsh").dashed().size(sz).build(cx))
                .child(Button::new("Link").key("btn-sz-lnk").link_btn().size(sz).build(cx)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::icon_only(&icons::DOWNLOAD).key("btn-sz-dl1").primary().size(sz).tooltip("Download").build(cx))
                .child(Button::icon_only(&icons::DOWNLOAD).key("btn-sz-dl2").primary().shape(ButtonShape::Circle).size(sz).tooltip("Download").build(cx))
                .child(Button::new("Download").key("btn-sz-dl3").primary().shape(ButtonShape::Round).icon(&icons::DOWNLOAD).size(sz).build(cx)),
        );

    // ── Demo 5 (Right #3): 不可用状态 (components/button/demo/disabled.tsx) ──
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
                        .build(cx),
                )
                .child(Text::new("切换 Disabled 状态").secondary().build(cx)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Button::new("Primary").key("btn-dis-1").primary().build(cx))
                .child(Button::new("Primary(disabled)").key("btn-dis-2").primary().disabled(dis).build(cx)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Button::new("Default").key("btn-dis-3").build(cx))
                .child(Button::new("Default(disabled)").key("btn-dis-4").disabled(dis).build(cx)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Button::new("Dashed").key("btn-dis-5").dashed().build(cx))
                .child(Button::new("Dashed(disabled)").key("btn-dis-6").dashed().disabled(dis).build(cx)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Button::new("Text").key("btn-dis-7").text_btn().build(cx))
                .child(Button::new("Text(disabled)").key("btn-dis-8").text_btn().disabled(dis).build(cx))
                .child(Button::new("Link").key("btn-dis-9").link_btn().build(cx))
                .child(Button::new("Link(disabled)").key("btn-dis-10").link_btn().disabled(dis).build(cx)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Button::new("Danger Default").key("btn-dis-11").danger(true).build(cx))
                .child(Button::new("Danger(disabled)").key("btn-dis-12").danger(true).disabled(dis).build(cx)),
        );

    // ── Demo 6 (Left #4): 加载中状态 (components/button/demo/loading.tsx) ────
    let demo_loading = col()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::new("Loading").key("btn-ld-static").primary().loading(true).build(cx))
                .child(Button::new("Loading").key("btn-ld-sm").primary().size(ComponentSize::Small).loading(true).build(cx))
                .child(Button::icon_only(&icons::POWEROFF).key("btn-ld-ic").primary().loading(true).tooltip("Loading").build(cx))
                .child(
                    Button::new("Custom Icon")
                        .key("btn-ld-custom")
                        .primary()
                        .loading(true)
                        .loading_icon(&icons::SYNC)
                        .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new(if s.button_loading { "Submitting..." } else { "Icon Start" })
                        .key("btn-ld-toggle")
                        .primary()
                        .icon(&icons::POWEROFF)
                        .loading(s.button_loading)
                        .on_press(|st: &mut GalleryState| st.button_loading = !st.button_loading)
                        .build(cx),
                )
                .child(
                    Button::new(if custom_loading { "Syncing..." } else { "Sync Loading" })
                        .key("btn-ld-sync")
                        .icon(&icons::SYNC)
                        .loading(custom_loading)
                        .loading_icon(&icons::SYNC)
                        .on_press(|st: &mut GalleryState| {
                            mutate_doc::<ButtonLocalState>(st, "button", "state", |l| l.custom_loading = true);
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Reset")
                        .key("btn-ld-reset")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| {
                            st.button_loading = false;
                            mutate_doc::<ButtonLocalState>(st, "button", "state", |l| l.custom_loading = false);
                        })
                        .build(cx),
                ),
        );

    // ── Demo 7 (Right #4): 多个按钮组合 (components/button/demo/multiple.tsx) ─
    let demo_multiple = col()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("primary")
                        .key("btn-mul-pri")
                        .primary()
                        .on_press(|st: &mut GalleryState| st.feedback.message.info("主操作 primary 已执行"))
                        .build(cx),
                )
                .child(
                    Button::new("secondary")
                        .key("btn-mul-sec")
                        .on_press(|st: &mut GalleryState| st.feedback.message.info("次操作 secondary 已执行"))
                        .build(cx),
                )
                .child(
                    Button::new("Actions")
                        .key("btn-mul-more")
                        .icon(&icons::DOWN)
                        .icon_end(true)
                        .on_press(|st: &mut GalleryState| {
                            mutate_doc::<ButtonLocalState>(st, "button", "state", |l| l.multi_open = !l.multi_open);
                        })
                        .build(cx),
                ),
        )
        .children(multi_open.then(|| {
            row()
                .gap(6.0)
                .padding(8.0)
                .radius(theme.border_radius)
                .fill(theme.color_fill_quaternary)
                .border(1.0, theme.color_border_secondary)
                .child(Button::new("1st item").key("btn-mul-it1").size(ComponentSize::Small).text_btn().on_press(|st: &mut GalleryState| { mutate_doc::<ButtonLocalState>(st, "button", "state", |l| l.multi_open = false); st.feedback.message.info("触发 1st item"); }).build(cx))
                .child(Button::new("2nd item").key("btn-mul-it2").size(ComponentSize::Small).text_btn().on_press(|st: &mut GalleryState| { mutate_doc::<ButtonLocalState>(st, "button", "state", |l| l.multi_open = false); st.feedback.message.info("触发 2nd item"); }).build(cx))
                .child(Button::new("3rd item").key("btn-mul-it3").size(ComponentSize::Small).text_btn().on_press(|st: &mut GalleryState| { mutate_doc::<ButtonLocalState>(st, "button", "state", |l| l.multi_open = false); st.feedback.message.info("触发 3rd item"); }).build(cx))
        }))
        .child(
            ButtonGroup::new()
                .key("btn-grp-demo")
                .child(Button::new("Left").key("btn-grp-left").icon(&icons::LEFT).corners([theme.border_radius, 0.0, 0.0, theme.border_radius]).border_sides([1.0, 0.0, 1.0, 1.0]).build(cx))
                .child(Button::new("Middle").key("btn-grp-mid").corners([0.0; 4]).border_sides([1.0, 0.0, 1.0, 1.0]).build(cx))
                .child(Button::new("Right").key("btn-grp-right").icon(&icons::RIGHT).icon_end(true).corners([0.0, theme.border_radius, theme.border_radius, 0.0]).build(cx))
                .build(cx),
        );

    // ── Demo 8 (Left #5): 危险与幽灵按钮 (danger.tsx + ghost.tsx) ─────────────
    let demo_danger_ghost = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Button::new("Primary").key("btn-dg-1").primary().danger(true).build(cx))
                .child(Button::new("Default").key("btn-dg-2").danger(true).build(cx))
                .child(Button::new("Dashed").key("btn-dg-3").dashed().danger(true).build(cx))
                .child(Button::new("Text").key("btn-dg-4").text_btn().danger(true).build(cx))
                .child(Button::new("Link").key("btn-dg-5").link_btn().danger(true).build(cx)),
        )
        .child(
            el().w_full()
                .padding(14.0)
                .radius(theme.border_radius)
                .fill(hex(0xBEC8C8))
                .child(
                    row()
                        .flex_wrap()
                        .gap(8.0)
                        .child(Button::new("Primary").key("btn-gh-1").primary().ghost(true).build(cx))
                        .child(Button::new("Default").key("btn-gh-2").ghost(true).build(cx))
                        .child(Button::new("Dashed").key("btn-gh-3").dashed().ghost(true).build(cx))
                        .child(Button::new("Danger").key("btn-gh-4").primary().danger(true).ghost(true).build(cx)),
                ),
        );

    // ── Demo 9 (Right #5): Block 按钮 (components/button/demo/block.tsx) ─────
    let demo_block = col()
        .w_full()
        .gap(8.0)
        .child(Button::new("Primary").key("btn-blk-pri").primary().block(true).build(cx))
        .child(Button::new("Default").key("btn-blk-def").block(true).build(cx))
        .child(Button::new("Dashed").key("btn-blk-dsh").dashed().block(true).build(cx))
        .child(Button::new("disabled").key("btn-blk-dis").disabled(true).block(true).build(cx))
        .child(Button::new("text").key("btn-blk-txt").text_btn().block(true).build(cx))
        .child(Button::new("Link").key("btn-blk-lnk").link_btn().block(true).build(cx));

    // ── Demo 10 (Left #6): 渐变按钮 (linear-gradient.tsx) ────────────────────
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
                .build(cx),
        )
        .child(
            Button::new("Button")
                .key("btn-grad-default")
                .size(ComponentSize::Large)
                .build(cx),
        );

    // ── Demo 11 (Right #6): 移除两个汉字之间的空格 (5.17.0, chinese-space.tsx) ─
    let demo_chinese_space = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Button::new("确定")
                .key("btn-cjk-nospace")
                .primary()
                .auto_insert_space(false)
                .build(cx),
        )
        .child(
            Button::new("确定")
                .key("btn-cjk-space")
                .primary()
                .auto_insert_space(true)
                .build(cx),
        );

    // ── Demo 12 (Left #7): 自定义按钮波纹 (wave.tsx) ─────────────────────────
    let demo_wave = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(Button::new("Disabled Wave").key("btn-wave-off").primary().wave(false).build(cx))
        .child(Button::new("Default Wave").key("btn-wave-def").primary().build(cx))
        .child(Button::new("Danger Wave").key("btn-wave-dng").primary().danger(true).build(cx))
        .child(
            Button::new("Gradient Wave")
                .key("btn-wave-grad")
                .primary()
                .gradient(135.0, hex(0x6253E1), hex(0x04BEFE))
                .build(cx),
        );

    // ── Demo 13: 自定义禁用按钮背景色 (custom-disabled-bg.tsx) ──────────────
    let demo_custom_disabled_bg = ConfigProvider::from_ctx(cx)
        .button_default_bg_disabled(rgba(0, 0, 0, 0.1))
        .button_dashed_bg_disabled(rgba(0, 0, 0, 0.4))
        .render_ctx(cx, |scx| {
            row()
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Button::new("Primary Button").key("btn-cdb-primary").primary().disabled(true).build(scx))
                .child(Button::new("Default Button").key("btn-cdb-default").disabled(true).build(scx))
                .child(Button::new("Dashed Button").key("btn-cdb-dashed").dashed().disabled(true).build(scx))
        });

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
            "添加 disabled(true) 属性即可让按钮处于不可用状态，覆盖 Primary / Default / Dashed / Text / Link / Danger 并自动屏蔽点击与回车事件。",
            "Button::new(\"Primary(disabled)\").primary().disabled(true).build(&theme)",
            demo_disabled,
        ),
        CodeBoxSpec::new(
            "button-loading",
            "加载中状态",
            "添加 loading(true) 即可让按钮处于加载状态并阻止重复触发；支持通过 loading_icon 自定义旋转图标。",
            "Button::new(\"Custom Icon\").primary().loading(true).loading_icon(&icons::SYNC).build(&theme)",
            demo_loading,
        ),
        CodeBoxSpec::new(
            "button-multiple",
            "多个按钮组合",
            "按钮组合使用时，推荐使用 1 个主操作 + n 个次操作，更多次要操作收纳在下拉操作区或 ButtonGroup 中。",
            "ButtonGroup::new().child(btn_left).child(btn_mid).child(btn_right).build(&theme)",
            demo_multiple,
        ),
        CodeBoxSpec::new(
            "button-danger-ghost",
            "危险与幽灵按钮",
            "危险按钮（danger）用于删除/权限变更等高风险行动点；幽灵按钮（ghost）将背景透明化，常用于有色背景或复杂海报表面。",
            "Button::new(\"Danger\").primary().danger(true).build(&theme)\nButton::new(\"Ghost\").ghost(true).build(&theme)",
            demo_danger_ghost,
        ),
        CodeBoxSpec::new(
            "button-block",
            "Block 按钮",
            "block(true) 属性将使按钮宽度自动撑满其父容器宽度，适用于移动端通栏操作与表单提交区。",
            "Button::new(\"Primary\").primary().block(true).build(&theme)",
            demo_block,
        ),
        CodeBoxSpec::new(
            "button-linear-gradient",
            "渐变按钮",
            "自定义为渐变背景按钮（1:1 复刻官方 linear-gradient(135deg, #6253e1, #04befe)，悬停 0.3s 平滑过渡至主色并支持点击弥散波纹）。",
            "Button::new(\"Gradient Button\")\n    .primary()\n    .size(ComponentSize::Large)\n    .icon(&icons::ANT_DESIGN)\n    .gradient(135.0, hex(0x6253E1), hex(0x04BEFE))\n    .build(&theme)",
            demo_gradient,
        ),
        CodeBoxSpec::new(
            "button-chinese-space",
            "移除两个汉字之间的空格",
            "根据 Ant Design 设计规范，我们默认在两个汉字之间插入一个空格（确定 → 确 定），可设置 auto_insert_space(false) 关闭。",
            "Button::new(\"确定\").primary().auto_insert_space(false).build(&theme)\nButton::new(\"确定\").primary().auto_insert_space(true).build(&theme)",
            demo_chinese_space,
        )
        .ribbon("5.17.0"),
        CodeBoxSpec::new(
            "button-wave",
            "自定义按钮波纹",
            "默认点击触发柔和外扩的高斯弥散波纹；可通过 .wave(false) 关闭指定按钮的点击波纹。",
            "Button::new(\"Disabled Wave\").primary().wave(false).build(&theme)\nButton::new(\"Default Wave\").primary().build(&theme)",
            demo_wave,
        ),
        CodeBoxSpec::new(
            "button-custom-disabled-bg",
            "自定义禁用背景色",
            "通过 ConfigProvider 配置 button_default_bg_disabled 与 button_dashed_bg_disabled 覆盖禁用态按钮背景与描边。",
            "ConfigProvider::from_ctx(cx)\n    .button_default_bg_disabled(rgba(0, 0, 0, 0.1))\n    .button_dashed_bg_disabled(rgba(0, 0, 0, 0.4))\n    .render_ctx(cx, |scx| Button::new(\"Dashed\").dashed().disabled(true).build(scx))",
            demo_custom_disabled_bg,
        ),
    ];

    let api = vec![
        ApiRow::new("auto_insert_space", "默认在两个汉字之间插入空格，设为 false 关闭", "bool", "true"),
        ApiRow::new("block", "将按钮宽度调整为其父宽度的选项", "bool", "false"),
        ApiRow::new("button_type", "设置按钮语法糖类型", "ButtonType (Default | Primary | Dashed | Text | Link)", "Default"),
        ApiRow::new("color", "设置按钮语义/预设颜色", "ButtonColor (Default | Primary | Danger | Preset(PresetColor))", "Default"),
        ApiRow::new("variant", "设置按钮视觉形态变体", "ButtonVariant (Solid | Outlined | Dashed | Filled | Text | Link)", "Outlined"),
        ApiRow::new("shape", "设置按钮圆角形状", "ButtonShape (Default | Circle | Round)", "Default"),
        ApiRow::new("size", "设置按钮尺寸", "ComponentSize (Large | Middle | Small)", "Middle"),
        ApiRow::new("icon / icon_end", "设置按钮矢量图标及前/后位置", "&'static Icon / bool", "None / false"),
        ApiRow::new("loading / loading_icon", "设置按钮载入状态与自定义加载旋转图标", "bool / Option<&'static Icon>", "false / LOADING"),
        ApiRow::new("disabled", "按钮失效状态", "bool", "false"),
        ApiRow::new("danger / ghost", "危险态 / 透明幽灵态", "bool", "false"),
        ApiRow::new("gradient / gradient_stops", "CSS 角度线性渐变背景（悬停 0.3s 平滑过渡）", "(f32, Color, Color)", "None"),
        ApiRow::new("wave", "点击外扩弥散波纹动效开关", "bool", "true"),
        ApiRow::new("on_press / on_press_tx", "点击或键盘聚焦回车回调", "Fn(&mut S) + 'static", "-"),
    ];

    let tokens = vec![
        TokenRow::new("button_font_weight", "按钮文字字重 (fontWeight)", "f32", "400.0"),
        TokenRow::new("button_primary_color", "主按钮与实心色按钮前景文字颜色 (primaryColor)", "Color", "#FFFFFF"),
        TokenRow::new("control_height", "标准按钮高度（LG=40, MD=32, SM=24）", "f32", "32.0"),
        TokenRow::new("border_radius", "默认圆角半径（LG=8, MD=6, SM=4）", "f32", "6.0"),
        TokenRow::new("color_primary", "主按钮填充与描边主色", "Color", "#1677FF"),
        TokenRow::new("color_error", "危险按钮语义红", "Color", "#FF4D4F"),
    ];

    render_doc_page(meta, s, cx, true, demos, api, tokens)
}
