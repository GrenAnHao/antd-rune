//! Dedicated doc pages for Data Entry Part A (`auto-complete`, `cascader`, `checkbox`, `color-picker`, `date-picker`, `form`, `input`, `input-number`, `mentions`).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

pub fn render(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    match meta.slug {
        "auto-complete" => doc_auto_complete(meta, s, theme, layer),
        "cascader" => doc_cascader(meta, s, theme, layer),
        "checkbox" => doc_checkbox(meta, s, theme),
        "color-picker" => doc_color_picker(meta, s, theme, layer),
        "date-picker" => doc_date_picker(meta, s, theme, layer),
        "form" => doc_form(meta, s, theme),
        "input" => doc_input(meta, s, theme),
        "input-number" => doc_input_number(meta, s, theme),
        _ => doc_mentions(meta, s, theme, layer),
    }
}

fn doc_auto_complete(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let demo = col()
        .w(280.0)
        .gap(10.0)
        .child(
            AutoComplete::new(
                "ac-doc-1",
                &s.auto_edit,
                vec![
                    "ant-design@antgroup.com".into(),
                    "antd-rune@anomaly.co".into(),
                    "wgpu-native@rust-lang.org".into(),
                ],
            )
            .placeholder("输入关键字匹配邮箱后缀...")
            .open(s.auto_open)
            .on_edit(|st: &mut GalleryState| &mut st.auto_edit)
            .on_change(|st: &mut GalleryState, _| st.auto_open = true)
            .on_select(|st: &mut GalleryState, val, _| {
                st.auto_edit = rune::TextEdit::new(val);
            })
            .on_close(|st: &mut GalleryState, _| st.auto_open = false)
            .build(theme, layer),
        )
        .child(Text::new(format!("当前输入值: \"{}\"", s.auto_edit.text)).secondary().build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("ac-basic", "基本自动完成", "通过候选列表为自由文本输入提供即时补全建议，点击候选项写回 TextEdit。", "AutoComplete::new(\"ac\", &s.auto_edit, options).open(s.auto_open).on_edit(...).on_select(...).build(&theme, &mut layer)", demo)],
        vec![
            ApiRow::new("options", "自动补全候选字符串集合", "Vec<String>", "[]"),
            ApiRow::new("open", "候选下拉浮层显隐状态", "bool", "false"),
            ApiRow::new("on_select", "选中某条补全项回调", "Fn(&mut S, &str, &mut Tx)", "-"),
        ],
        vec![TokenRow::new("control_height", "输入框标准高度", "f32", "32.0")],
    )
}

fn doc_cascader(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let make_nodes = || {
        vec![
            CascaderNode::new("zhejiang", "Zhejiang 浙江").children(vec![
                CascaderNode::new("hangzhou", "Hangzhou 杭州").children(vec![
                    CascaderNode::new("xihu", "West Lake 西湖"),
                    CascaderNode::new("binjiang", "Binjiang 滨江"),
                ]),
                CascaderNode::new("ningbo", "Ningbo 宁波"),
            ]),
            CascaderNode::new("jiangsu", "Jiangsu 江苏").children(vec![
                CascaderNode::new("nanjing", "Nanjing 南京").children(vec![CascaderNode::new("zhonghuamen", "Zhong Hua Men 中华门")]),
            ]),
        ]
    };

    let d1 = col()
        .w(300.0)
        .gap(10.0)
        .child(
            Cascader::new("cas-doc-main", make_nodes(), s.cascader_path.clone())
                .open(s.cascader_open)
                .allow_clear(true)
                .on_toggle(|st: &mut GalleryState| st.cascader_open = !st.cascader_open)
                .on_close(|st: &mut GalleryState, _| st.cascader_open = false)
                .on_change(|st: &mut GalleryState, path, _| st.cascader_path = path)
                .build(theme, layer),
        )
        .child(Text::new(format!("已选路径: {}", s.cascader_path.join(" / "))).secondary().build(theme));

    let d2 = col()
        .w(300.0)
        .gap(10.0)
        .child(
            Cascader::new("cas-doc-filled", make_nodes(), s.cascader_path.clone())
                .variant(Variant::Filled)
                .build(theme, layer),
        )
        .child(
            Cascader::new("cas-doc-under", make_nodes(), s.cascader_path.clone())
                .variant(Variant::Underlined)
                .build(theme, layer),
        )
        .child(
            Cascader::new("cas-doc-dis", make_nodes(), s.cascader_path.clone())
                .disabled(true)
                .build(theme, layer),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("cas-basic", "省市区多级级联钻取", "点击输入框展开多栏级联菜单（支持 Escape 关闭、一键清除与右箭头下钻）。", "Cascader::new(\"cas\", nodes, s.path.clone()).open(s.open).allow_clear(true).on_change(|st, p, _| st.path = p).build(&theme, &mut layer)", d1),
            CodeBoxSpec::new("cas-variants", "多种形态变体与禁用态", "支持 Filled、Underlined 形态与 disabled 禁用态。", "Cascader::new(\"cas\", nodes, path).variant(Variant::Filled).build(&theme, &mut layer)", d2),
        ],
        vec![
            ApiRow::new("CascaderNode::children", "定义下级子节点列表", "Vec<CascaderNode>", "[]"),
            ApiRow::new("allow_clear / variant / status", "一键清除 / 形态变体 / 校验状态", "bool / Variant / ValidateStatus", "false / Outlined / None"),
            ApiRow::new("on_change", "选择完整路径后的回调", "Fn(&mut S, Vec<String>, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("controlItemWidth", "级联单列最小宽度", "f32", "136.0"),
            TokenRow::new("optionSelectedBg", "级联选中项高亮背景色", "Color", "#E6F4FF"),
        ],
    )
}

fn doc_checkbox(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = row()
        .gap(16.0)
        .center_y()
        .child(
            Checkbox::new("cb-doc-single", s.single_checked)
                .label("Checkbox")
                .on_change(|st: &mut GalleryState| st.single_checked = !st.single_checked)
                .build(theme),
        )
        .child(Checkbox::new("cb-doc-dis1", false).label("Disabled").disabled(true).build(theme))
        .child(Checkbox::new("cb-doc-dis2", true).label("Checked Disabled").disabled(true).build(theme));

    let all_opts = ["Apple", "Pear", "Orange"];
    let all_checked = s.checked_list.len() == all_opts.len();
    let indet = !s.checked_list.is_empty() && !all_checked;
    let d2 = col()
        .gap(12.0)
        .child(
            Checkbox::new("cb-doc-all", all_checked)
                .indeterminate(indet)
                .label("Check all (全选 / 半选)")
                .on_change(|st: &mut GalleryState| {
                    if st.checked_list.len() == 3 {
                        st.checked_list.clear();
                    } else {
                        st.checked_list = vec!["Apple".into(), "Pear".into(), "Orange".into()];
                    }
                })
                .build(theme),
        )
        .child(Divider::new().margin(4.0).build(theme))
        .child(
            CheckboxGroup::new(
                "cb-doc-grp",
                vec![
                    ChoiceOption::new("Apple", "Apple"),
                    ChoiceOption::new("Pear", "Pear"),
                    ChoiceOption::new("Orange", "Orange"),
                ],
                s.checked_list.clone(),
            )
            .on_toggle(|st: &mut GalleryState, val, _| {
                if let Some(p) = st.checked_list.iter().position(|x| x == val) {
                    st.checked_list.remove(p);
                } else {
                    st.checked_list.push(val.to_owned());
                }
            })
            .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("chk-basic", "基本用法与禁用态", "单独使用表示开关勾选状态，支持聚焦空格/点击切换与禁用态。", "Checkbox::new(\"chk\", s.checked).label(\"Checkbox\").on_change(...).build(&theme)", d1),
            CodeBoxSpec::new("chk-all", "全选与半选 (indeterminate)", "在实现全选效果时，indeterminate 属性负责表现部分选中的方块态。", "Checkbox::new(\"all\", all_checked).indeterminate(indet).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("checked", "指定当前是否选中", "bool", "false"),
            ApiRow::new("indeterminate", "设置半选状态样式", "bool", "false"),
            ApiRow::new("CheckboxGroup::vertical", "是否纵向排列多选组", "bool", "false"),
        ],
        vec![TokenRow::new("control_interactive_size", "复选方框尺寸", "f32", "16.0")],
    )
}

fn sync_picked_color(st: &mut GalleryState, c: rune::Color) {
    st.picked_color = c;
    let next_hex = if c.a <= 0.001 {
        String::new()
    } else {
        antd_rune::to_hex(c)
    };
    let typed_matches = antd_rune::parse_hex(st.color_hex_edit.text.trim())
        .map(antd_rune::to_hex)
        .as_deref()
        == Some(next_hex.as_str());
    if !typed_matches {
        st.color_hex_edit = rune::TextEdit::new(next_hex);
    }
}

fn doc_color_picker(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let hex_badge = if s.picked_color.a <= 0.001 {
        "transparent".to_owned()
    } else if s.picked_color.a < 0.995 {
        format!("{} ({:.0}%)", antd_rune::to_hex(s.picked_color), s.picked_color.a * 100.0)
    } else {
        antd_rune::to_hex(s.picked_color)
    };
    let d1 = row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            ColorPicker::new("cp-doc-main", s.picked_color)
                .open(s.color_open)
                .show_text(true)
                .allow_clear(true)
                .hex_input(&s.color_hex_edit, |st: &mut GalleryState| &mut st.color_hex_edit)
                .on_toggle(|st: &mut GalleryState| st.color_open = !st.color_open)
                .on_close(|st: &mut GalleryState, _| st.color_open = false)
                .on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c))
                .build(theme, layer),
        )
        .child(
            Tag::new(hex_badge)
                .color(if s.picked_color.a <= 0.001 {
                    TagColor::Default
                } else {
                    TagColor::Custom(s.picked_color)
                })
                .build(theme),
        );

    let d2 = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            ColorPicker::new("cp-doc-sm", s.picked_color)
                .size(ComponentSize::Small)
                .on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c))
                .build(theme, layer),
        )
        .child(
            ColorPicker::new("cp-doc-md", s.picked_color)
                .size(ComponentSize::Middle)
                .on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c))
                .build(theme, layer),
        )
        .child(
            ColorPicker::new("cp-doc-lg", s.picked_color)
                .size(ComponentSize::Large)
                .on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c))
                .build(theme, layer),
        )
        .child(
            ColorPicker::new("cp-doc-dis", s.picked_color)
                .show_text(true)
                .disabled(true)
                .build(theme, layer),
        );

    let d3 = row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            ColorPicker::new("cp-doc-no-alpha", s.picked_color)
                .show_text(true)
                .disabled_alpha(true)
                .on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c))
                .build(theme, layer),
        )
        .child(
            ColorPicker::new("cp-doc-clear", s.picked_color)
                .show_text(true)
                .allow_clear(true)
                .on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c))
                .build(theme, layer),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new(
                "cp-basic",
                "基本使用（2D 调色板 · 色相 · 透明度 · HEX 输入）",
                "支持 2D 饱和度/明度画板 1:1 拖拽、平滑彩虹色相滑块、透明度滑块与步进、HEX/RGB/HSB 格式切换与输入、清除以及 16 色推荐预设（Esc 或点击外部关闭）。",
                "ColorPicker::new(\"cp\", s.picked_color)\n    .open(s.color_open)\n    .show_text(true)\n    .allow_clear(true)\n    .hex_input(&s.hex_edit, |st| &mut st.hex_edit)\n    .on_change(|st, c, _| st.picked_color = c)\n    .build(&theme, &mut layer)",
                d1,
            ),
            CodeBoxSpec::new(
                "cp-size",
                "触发器尺寸与禁用态",
                "支持 Small (24px) / Middle (32px) / Large (40px) 三档可交互触发器及禁用态（未显式传 open 时亦支持非受控弹窗开关）。",
                "ColorPicker::new(\"cp\", color).size(ComponentSize::Large).build(&theme, &mut layer)",
                d2,
            ),
            CodeBoxSpec::new(
                "cp-alpha-clear",
                "禁用透明度与清除颜色",
                "通过 disabled_alpha(true) 隐藏透明度通道，通过 allow_clear(true) 在面板右上角提供清除按钮。",
                "ColorPicker::new(\"cp\", color).disabled_alpha(true).build(&theme, &mut layer)\nColorPicker::new(\"cp\", color).allow_clear(true).build(&theme, &mut layer)",
                d3,
            ),
        ],
        vec![
            ApiRow::new("open / on_toggle / on_close", "受控开关态（省略时自动走非受控弹窗）", "bool / Fn", "Uncontrolled"),
            ApiRow::new("show_text", "是否在触发框内显示当前格式色值", "bool", "false"),
            ApiRow::new("disabled_alpha / allow_clear", "禁用透明度通道 / 允许清除为透明", "bool", "false"),
            ApiRow::new("hex_input", "绑定可编辑 HEX 文本框", "(&TextEdit, Fn)", "None"),
            ApiRow::new("size / disabled", "触发器尺寸 / 禁用态", "ComponentSize / bool", "Middle / false"),
            ApiRow::new("on_change", "拖拽画板、色相、透明度或点选预设回调", "Fn(&mut S, Color, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("colorPickerWidth", "调色板主体内容宽度", "f32", "234.0"),
            TokenRow::new("colorPickerPaletteHeight", "2D 饱和度/明度画板高度", "f32", "160.0"),
            TokenRow::new("colorPickerPresetColorSize", "预设色块尺寸", "f32", "22.0"),
        ],
    )
}

fn doc_date_picker(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let d1 = col()
        .w(240.0)
        .gap(10.0)
        .child(
            DatePicker::new("dp-doc-single", s.date_val, s.date_view)
                .open(s.date_open)
                .allow_clear(true)
                .on_toggle(|st: &mut GalleryState| st.date_open = !st.date_open)
                .on_close(|st: &mut GalleryState, _| st.date_open = false)
                .on_change(|st: &mut GalleryState, d, _| st.date_val = d)
                .on_view_change(|st: &mut GalleryState, m, _| st.date_view = m)
                .build(theme, layer),
        )
        .child(
            DatePicker::new("dp-doc-filled", s.date_val, s.date_view)
                .variant(Variant::Filled)
                .size(ComponentSize::Small)
                .build(theme, layer),
        )
        .child(
            DatePicker::new("dp-doc-err", s.date_val, s.date_view)
                .status(ValidateStatus::Error)
                .build(theme, layer),
        );

    let d2 = col()
        .w(280.0)
        .gap(10.0)
        .child(
            RangePicker::new("dp-doc-range", s.range_start, s.range_end, s.range_view)
                .open(s.range_open)
                .on_toggle(|st: &mut GalleryState| st.range_open = !st.range_open)
                .on_close(|st: &mut GalleryState, _| st.range_open = false)
                .on_pick(|st: &mut GalleryState, d, _| {
                    if st.range_start.is_none() || st.range_end.is_some() {
                        st.range_start = Some(d);
                        st.range_end = None;
                    } else {
                        st.range_end = Some(d);
                    }
                })
                .on_view_change(|st: &mut GalleryState, m, _| st.range_view = m)
                .on_clear(|st: &mut GalleryState, _| {
                    st.range_start = None;
                    st.range_end = None;
                })
                .build(theme, layer),
        )
        .child(
            RangePicker::new("dp-doc-range-dis", s.range_start, s.range_end, s.range_view)
                .disabled(true)
                .build(theme, layer),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("dp-basic", "日期选择框 (DatePicker)", "点击展开标准 24×24 日期徽章与今日边框指示器，支持年份/月份翻页、Today 快捷项、多种形态与校验状态。", "DatePicker::new(\"date\", s.date_val, s.date_view).open(s.date_open).allow_clear(true).build(&theme, &mut layer)", d1),
            CodeBoxSpec::new("dp-range", "范围选择器 (RangePicker)", "双月并排选择起始与结束日期，区间连续淡蓝底带高亮，支持 Escape 关闭。", "RangePicker::new(\"range\", s.start, s.end, s.view).open(s.range_open).on_pick(...).build(&theme, &mut layer)", d2),
        ],
        vec![
            ApiRow::new("allow_clear / size / variant", "一键清除 / 尺寸 / 四种形态", "bool / ComponentSize / Variant", "true / Middle / Outlined"),
            ApiRow::new("status / disabled", "校验状态 / 禁用态", "Option<ValidateStatus> / bool", "None / false"),
            ApiRow::new("on_view_change", "翻阅年份或月份时的面板回调", "Fn(&mut S, CalendarDate, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("cellWidth / cellHeight", "日历格宽与选中徽章高", "f32", "36.0 / 24.0"),
            TokenRow::new("cellActiveWithRangeBg", "RangePicker 区间底带色", "Color", "#E6F4FF"),
        ],
    )
}

fn doc_form(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let lay_key = match s.form_layout {
        FormLayout::Horizontal => "Horizontal",
        FormLayout::Vertical => "Vertical",
        FormLayout::Inline => "Inline",
    };
    let lay = s.form_layout;

    let form_demo = col()
        .gap(14.0)
        .child(
            RadioGroup::new(
                "form-doc-lay",
                vec![
                    ChoiceOption::new("Horizontal", "Horizontal"),
                    ChoiceOption::new("Vertical", "Vertical"),
                    ChoiceOption::new("Inline", "Inline"),
                ],
                lay_key,
            )
            .option_type(RadioOptionType::Button)
            .on_change(|st: &mut GalleryState, v, _| {
                st.form_layout = match v {
                    "Vertical" => FormLayout::Vertical,
                    "Inline" => FormLayout::Inline,
                    _ => FormLayout::Horizontal,
                };
            })
            .build(theme),
        )
        .child(
            Form::new()
                .key("form-doc-inst")
                .layout(lay)
                .item(
                    FormItem::new(
                        "fi-doc-name",
                        Input::new("form-doc-name-in", &s.form_name)
                            .placeholder("请输入服务名称")
                            .status_opt(s.form_error.as_ref().map(|_| ValidateStatus::Error))
                            .on_edit(|st: &mut GalleryState| &mut st.form_name)
                            .on_change(|st: &mut GalleryState, _| {
                                if !st.form_name.text.trim().is_empty() {
                                    st.form_error = None;
                                }
                            })
                            .build(theme),
                    )
                    .label("Service Name")
                    .required(true)
                    .layout(lay)
                    .error(s.form_error.as_deref())
                    .build(theme),
                )
                .item(
                    FormItem::new(
                        "fi-doc-desc",
                        Input::new("form-doc-desc-in", &s.form_desc)
                            .placeholder("服务描述")
                            .on_edit(|st: &mut GalleryState| &mut st.form_desc)
                            .build(theme),
                    )
                    .label("Description")
                    .layout(lay)
                    .extra("选填：展示在控件下方的辅助提示文案")
                    .build(theme),
                )
                .build(theme),
        )
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new("Submit 校验提交")
                        .key("form-doc-submit")
                        .primary()
                        .on_press(|st: &mut GalleryState| {
                            if st.form_name.text.trim().is_empty() {
                                st.form_error = Some("请输入必填的 Service Name！".into());
                            } else {
                                st.form_error = None;
                                st.messages.success(format!("表单校验通过: {}", st.form_name.text.trim()));
                            }
                        })
                        .build(theme),
                )
                .child(
                    Button::new("清空触发校验")
                        .key("form-doc-clear-err")
                        .danger(true)
                        .on_press(|st: &mut GalleryState| {
                            st.form_name = rune::TextEdit::default();
                            st.form_error = Some("Service Name 不能为空 (role=\"alert\")".into());
                        })
                        .build(theme),
                ),
        );

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("form-layout", "表单布局与实时校验播报", "支持 Horizontal / Vertical / Inline 三种排列模式，遵循官方必填红星、冒号间距与 24px 项底距；校验错误自动挂载 role=\"alert\" 无障碍断言区。", "Form::new().layout(s.form_layout).item(\n    FormItem::new(\"name\", input).label(\"Service Name\").required(true).error(s.err.as_deref()).build(&theme)\n).build(&theme)", form_demo)],
        vec![
            ApiRow::new("Form::layout", "表单整体布局模式", "FormLayout (Horizontal | Vertical | Inline)", "Vertical"),
            ApiRow::new("FormItem::required / colon", "必填红星标识 / 标签冒号", "bool", "false / true"),
            ApiRow::new("FormItem::error / warning / extra", "校验错误、警告与辅助文案", "Option<&str>", "None"),
        ],
        vec![
            TokenRow::new("labelRequiredMarkColor", "必填星号颜色", "Color", "#FF4D4F"),
            TokenRow::new("itemMarginBottom", "表单项底部外边距", "f32", "24.0 (Compact: 16.0)"),
        ],
    )
}

fn doc_input(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = col()
        .gap(10.0)
        .child(
            Input::new("inp-doc-basic", &s.text_input)
                .placeholder("Outlined 默认描边输入框")
                .prefix_icon(&icons::USER)
                .allow_clear(true)
                .on_edit(|st: &mut GalleryState| &mut st.text_input)
                .on_clear(|st: &mut GalleryState, _| st.text_input = rune::TextEdit::default())
                .build(theme),
        )
        .child(
            Input::new("inp-doc-addon", &s.text_input)
                .addon_before("https://")
                .addon_after(".ant.design")
                .on_edit(|st: &mut GalleryState| &mut st.text_input)
                .build(theme),
        )
        .child(
            Input::new("inp-doc-filled", &s.variant_input)
                .variant(Variant::Filled)
                .placeholder("Filled 填充变体")
                .on_edit(|st: &mut GalleryState| &mut st.variant_input)
                .build(theme),
        )
        .child(
            Input::new("inp-doc-borderless", &s.variant_input)
                .variant(Variant::Borderless)
                .placeholder("Borderless 无边框变体")
                .on_edit(|st: &mut GalleryState| &mut st.variant_input)
                .build(theme),
        )
        .child(
            Input::new("inp-doc-under", &s.variant_input)
                .variant(Variant::Underlined)
                .placeholder("Underlined 下划线变体")
                .on_edit(|st: &mut GalleryState| &mut st.variant_input)
                .build(theme),
        );

    let d2 = col()
        .gap(10.0)
        .child(
            SearchInput::new("inp-doc-srch", &s.search_input)
                .placeholder("input search text")
                .enter_button("Search")
                .on_edit(|st: &mut GalleryState| &mut st.search_input)
                .on_search(|st: &mut GalleryState, _| {
                    st.search_query_count += 1;
                    st.messages.info(format!("触发搜索 #{}", st.search_query_count));
                })
                .build(theme),
        )
        .child(
            PasswordInput::new("inp-doc-pwd", &s.password_input, s.password_visible)
                .placeholder("input password")
                .on_edit(|st: &mut GalleryState| &mut st.password_input)
                .on_toggle_visible(|st: &mut GalleryState| st.password_visible = !st.password_visible)
                .build(theme),
        )
        .child(
            TextArea::new("inp-doc-ta", &s.textarea)
                .auto_size(2, 4)
                .show_count(true)
                .max_length(120)
                .on_edit(|st: &mut GalleryState| &mut st.textarea)
                .build(theme),
        )
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(text("OTP:").font(theme.font_sm()).color(theme.color_text_secondary))
                .child(OtpInput::new("inp-doc-otp", &s.otp).length(6).on_edit(|st: &mut GalleryState| &mut st.otp).build(theme)),
        );

    let d3 = col()
        .gap(10.0)
        .child(
            Input::new("inp-doc-lg", &s.text_input)
                .size(ComponentSize::Large)
                .prefix_icon(&icons::USER)
                .placeholder("Large size (40px)")
                .build(theme),
        )
        .child(
            Input::new("inp-doc-sm", &s.text_input)
                .size(ComponentSize::Small)
                .prefix_icon(&icons::USER)
                .placeholder("Small size (24px)")
                .build(theme),
        )
        .child(
            Input::new("inp-doc-err", &s.text_input)
                .status(ValidateStatus::Error)
                .prefix_icon(&icons::CLOCK_CIRCLE)
                .placeholder("Error status")
                .build(theme),
        )
        .child(
            Input::new("inp-doc-warn", &s.text_input)
                .status(ValidateStatus::Warning)
                .prefix_icon(&icons::CLOCK_CIRCLE)
                .placeholder("Warning status")
                .build(theme),
        )
        .child(
            Input::new("inp-doc-dis", &s.text_input)
                .disabled(true)
                .placeholder("Disabled")
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("inp-variants", "基础输入、前后置标签与四种形态变体", "支持 Outlined / Filled / Borderless / Underlined 四种 v6 形态及无缝 addon 拼接，Underlined 仅渲染底边。", "Input::new(\"in\", &s.text).variant(Variant::Filled).allow_clear(true).on_edit(...).build(&theme)", d1).ribbon("5.13+"),
            CodeBoxSpec::new("inp-compound", "搜索框、密码框、多行文本域与 OTP 验证码", "无缝拼接 SearchInput、官方眼睛 SVG 切换 PasswordInput、自动增高计数 TextArea 与六位分段 OtpInput。", "SearchInput::new(\"s\", &s.q).enter_button(\"Search\").build(&theme)\nPasswordInput::new(\"p\", &s.pwd, s.vis).build(&theme)", d2),
            CodeBoxSpec::new("inp-status-size", "尺寸规格与自定义状态", "支持 Large (40px) / Middle (32px) / Small (24px) 三档高度以及 Error / Warning / Disabled 状态。", "Input::new(\"err\", &s.text).status(ValidateStatus::Error).build(&theme)", d3),
        ],
        vec![
            ApiRow::new("variant", "输入框形态变体", "Variant (Outlined | Filled | Borderless | Underlined)", "Outlined"),
            ApiRow::new("size / status", "控件尺寸 / 校验状态", "ComponentSize / ValidateStatus", "Middle / None"),
            ApiRow::new("allow_clear / show_count", "一键清除按钮 / 字数统计", "bool", "false"),
            ApiRow::new("addon_before / addon_after", "前置与后置拼接标签", "Option<String>", "None"),
        ],
        vec![
            TokenRow::new("paddingInline / paddingInlineSM", "输入框水平内边距", "f32", "11.0 / 7.0"),
            TokenRow::new("input_bg / addonBg", "容器背景与前后置标签底色", "Color", "#FFFFFF / #FAFAFA"),
        ],
    )
}

fn doc_input_number(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            InputNumber::new("num-doc-sm", s.number_val)
                .min(0.0)
                .max(1000.0)
                .step(1.0)
                .size(ComponentSize::Small)
                .on_change(|st: &mut GalleryState, v, _| st.number_val = v)
                .build(theme),
        )
        .child(
            InputNumber::new("num-doc-1", s.number_val)
                .min(0.0)
                .max(1000.0)
                .step(1.0)
                .on_change(|st: &mut GalleryState, v, _| st.number_val = v)
                .build(theme),
        )
        .child(
            InputNumber::new("num-doc-2", s.number_val)
                .prefix("￥")
                .step(5.0)
                .size(ComponentSize::Large)
                .on_change(|st: &mut GalleryState, v, _| st.number_val = v)
                .build(theme),
        );

    let d2 = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(InputNumber::new("num-doc-filled", s.number_val).variant(Variant::Filled).build(theme))
        .child(InputNumber::new("num-doc-err", s.number_val).status(ValidateStatus::Error).build(theme))
        .child(InputNumber::new("num-doc-warn", s.number_val).status(ValidateStatus::Warning).build(theme))
        .child(InputNumber::new("num-doc-dis", s.number_val).disabled(true).build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("num-basic", "数字键直输、上下步进与三种尺寸", "聚焦后可直接键入数字 0-9、Backspace 删除、Up/Down 或右侧 1px 分栏步进器按 step 步进并自动钳制在 [min, max]。", "InputNumber::new(\"num\", s.val).min(0.0).max(1000.0).step(1.0).prefix(\"￥\").on_change(...).build(&theme)", d1),
            CodeBoxSpec::new("num-variants", "变体、状态与禁用态", "支持 Filled / Underlined / Borderless 形态、Error / Warning 校验状态与 disabled 禁用态。", "InputNumber::new(\"num\", s.val).status(ValidateStatus::Error).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("min / max / step / precision", "上下限、单步增量与小数精度", "f64 / usize", "-INF / +INF / 1.0 / 0"),
            ApiRow::new("size / variant / status / controls", "尺寸、形态、校验态与步进器开关", "ComponentSize / Variant / bool", "Middle / Outlined / true"),
            ApiRow::new("prefix", "数值前置货币或单位符号", "Option<String>", "None"),
        ],
        vec![
            TokenRow::new("handleWidth", "右侧上下步进器宽度", "f32", "22.0 (Compact: 18.0)"),
            TokenRow::new("controlWidth", "默认最小输入宽度", "f32", "104.0"),
        ],
    )
}

fn doc_mentions(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let demo = col()
        .w(360.0)
        .gap(10.0)
        .child(
            Mentions::new(
                "men-doc-main",
                &s.mentions_edit,
                vec!["afc163".into(), "zombieJ".into(), "antgroup".into(), "rune-gpu".into()],
            )
            .on_edit(|st: &mut GalleryState| &mut st.mentions_edit)
            .on_pick(|st: &mut GalleryState, user, _| {
                st.mentions_edit = rune::TextEdit::new(format!("Hello @{user} "));
            })
            .build(theme, layer),
        )
        .child(
            Mentions::new("men-doc-filled", &s.mentions_edit, vec![])
                .variant(Variant::Filled)
                .placeholder("Filled 变体提及框")
                .build(theme, layer),
        )
        .child(Text::new("提示：在输入框末尾键入 `@` 即可呼出成员候选浮层").secondary().build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("men-basic", "@ 成员提及建议", "自动检测光标处 `@` 前缀并过滤匹配用户名列表，候选下拉与输入框左边界对齐。", "Mentions::new(\"men\", &s.edit, users).on_edit(...).on_pick(...).build(&theme, &mut layer)", demo)],
        vec![
            ApiRow::new("suggestions", "可被 @ 提及的候选成员列表", "Vec<String>", "[]"),
            ApiRow::new("variant / status / disabled", "输入框形态、校验态与禁用态", "Variant / ValidateStatus / bool", "Outlined / None / false"),
            ApiRow::new("on_pick", "点选成员后的替换回调", "Fn(&mut S, &str, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("dropdownHeight", "提及候选面板最大高度", "f32", "250.0"),
            TokenRow::new("controlItemWidth", "候选面板最小宽度", "f32", "180.0"),
        ],
    )
}
