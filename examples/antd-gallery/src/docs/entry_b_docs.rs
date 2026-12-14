//! Dedicated doc pages for Data Entry Part B (`radio`, `rate`, `select`, `slider`, `switch`,
//! `time-picker`, `transfer`, `tree-select`, `upload`).

#[path = "entry_b_select_slider.rs"]
mod entry_b_select_slider;
#[path = "entry_b_pick_transfer.rs"]
mod entry_b_pick_transfer;

use std::cell::RefCell;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

pub(super) struct EntryBLocal {
    pub radio_disabled: bool,
    pub rate_tip_val: f32,
    pub sw_disabled: bool,
    pub sel_size: ComponentSize,
    pub sld_disabled: bool,
    pub sld_basic_range: (f32, f32),
    pub sld_int_val: f64,
    pub sld_dec_val: f64,
    pub sld_reverse: bool,
    pub sld_drag_range: (f32, f32),
    pub tr_disabled: bool,
    pub tr_oneway: TransferState,
    pub up_preview_msg: Option<String>,
}

impl Default for EntryBLocal {
    fn default() -> Self {
        Self {
            radio_disabled: true,
            rate_tip_val: 3.0,
            sw_disabled: true,
            sel_size: ComponentSize::Middle,
            sld_disabled: false,
            sld_basic_range: (20.0, 50.0),
            sld_int_val: 8.0,
            sld_dec_val: 0.42,
            sld_reverse: true,
            sld_drag_range: (20.0, 60.0),
            tr_disabled: false,
            tr_oneway: TransferState {
                target_keys: vec!["ow2".into(), "ow4".into()],
                left_checked: vec!["ow1".into()],
                right_checked: Vec::new(),
            },
            up_preview_msg: None,
        }
    }
}

thread_local! {
    pub(super) static ENTRY_B_LOCAL: RefCell<EntryBLocal> = RefCell::new(EntryBLocal::default());
}

pub fn render(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    match meta.slug {
        "radio" => doc_radio(meta, s, theme),
        "rate" => doc_rate(meta, s, theme),
        "select" => entry_b_select_slider::doc_select(meta, s, theme, layer),
        "slider" => entry_b_select_slider::doc_slider(meta, s, theme),
        "switch" => doc_switch(meta, s, theme),
        "time-picker" => entry_b_pick_transfer::doc_time_picker(meta, s, theme, layer),
        "transfer" => entry_b_pick_transfer::doc_transfer(meta, s, theme),
        "tree-select" => entry_b_pick_transfer::doc_tree_select(meta, s, theme, layer),
        _ => entry_b_pick_transfer::doc_upload(meta, s, theme),
    }
}

fn doc_radio(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let rad_dis = ENTRY_B_LOCAL.with(|c| c.borrow().radio_disabled);
    let opts = || {
        vec![
            ChoiceOption::new("Hangzhou", "Hangzhou"),
            ChoiceOption::new("Shanghai", "Shanghai"),
            ChoiceOption::new("Beijing", "Beijing"),
            ChoiceOption::new("Chengdu", "Chengdu").disabled(true),
        ]
    };
    let fruit_opts = || {
        vec![
            ChoiceOption::new("Apple", "Apple"),
            ChoiceOption::new("Pear", "Pear"),
            ChoiceOption::new("Orange", "Orange"),
        ]
    };

    let d_basic = col()
        .gap(12.0)
        .items_start()
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(Radio::new("rad-doc-single", "Radio", true).build(theme))
                .child(Radio::new("rad-doc-dis-off", "Disabled", false).disabled(rad_dis).build(theme))
                .child(Radio::new("rad-doc-dis-on", "Disabled Checked", true).disabled(rad_dis).build(theme)),
        )
        .child(
            Button::new("Toggle disabled")
                .key("rad-doc-toggle-dis")
                .primary()
                .size(ComponentSize::Small)
                .on_press(|_: &mut GalleryState| {
                    ENTRY_B_LOCAL.with(|c| {
                        let mut st = c.borrow_mut();
                        st.radio_disabled = !st.radio_disabled;
                    });
                })
                .build(theme),
        );

    let d_group = col()
        .gap(14.0)
        .child(
            RadioGroup::new("rad-doc-circle", opts(), s.radio_val.clone())
                .on_change(|st: &mut GalleryState, v, _| st.radio_val = v.to_owned())
                .build(theme),
        )
        .child(
            RadioGroup::new("rad-doc-vert", opts(), s.radio_val.clone())
                .vertical(true)
                .on_change(|st: &mut GalleryState, v, _| st.radio_val = v.to_owned())
                .build(theme),
        );

    let d_block = col()
        .w_full()
        .gap(12.0)
        .child(RadioGroup::new("rad-doc-blk-def", fruit_opts(), "Apple").block(true).build(theme))
        .child(
            RadioGroup::new("rad-doc-blk-solid", fruit_opts(), "Apple")
                .option_type(RadioOptionType::Button)
                .button_style(RadioButtonStyle::Solid)
                .block(true)
                .build(theme),
        )
        .child(
            RadioGroup::new("rad-doc-blk-out", fruit_opts(), "Pear")
                .option_type(RadioOptionType::Button)
                .button_style(RadioButtonStyle::Outline)
                .block(true)
                .build(theme),
        );

    let d_button = col()
        .gap(10.0)
        .child(
            RadioGroup::new("rad-doc-outline", opts(), s.radio_val.clone())
                .option_type(RadioOptionType::Button)
                .button_style(RadioButtonStyle::Outline)
                .on_change(|st: &mut GalleryState, v, _| st.radio_val = v.to_owned())
                .build(theme),
        )
        .child(
            RadioGroup::new("rad-doc-solid", opts(), s.radio_val.clone())
                .option_type(RadioOptionType::Button)
                .button_style(RadioButtonStyle::Solid)
                .on_change(|st: &mut GalleryState, v, _| st.radio_val = v.to_owned())
                .build(theme),
        )
        .child(
            RadioGroup::new("rad-doc-btn-dis", opts(), "Hangzhou")
                .option_type(RadioOptionType::Button)
                .disabled(true)
                .build(theme),
        );

    let d_size = col()
        .gap(10.0)
        .child(
            RadioGroup::new("rad-doc-lg", opts(), s.radio_val.clone())
                .option_type(RadioOptionType::Button)
                .size(ComponentSize::Large)
                .on_change(|st: &mut GalleryState, v, _| st.radio_val = v.to_owned())
                .build(theme),
        )
        .child(
            RadioGroup::new("rad-doc-md", opts(), s.radio_val.clone())
                .option_type(RadioOptionType::Button)
                .size(ComponentSize::Middle)
                .on_change(|st: &mut GalleryState, v, _| st.radio_val = v.to_owned())
                .build(theme),
        )
        .child(
            RadioGroup::new("rad-doc-sm", opts(), s.radio_val.clone())
                .option_type(RadioOptionType::Button)
                .button_style(RadioButtonStyle::Solid)
                .size(ComponentSize::Small)
                .on_change(|st: &mut GalleryState, v, _| st.radio_val = v.to_owned())
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("radio-basic", "基本与不可用", "最简单的单个单选框用法，以及通过 disabled 动态切换不可用态。", "Radio::new(\"rad\", \"Radio\", true).disabled(false).build(&theme)", d_basic),
            CodeBoxSpec::new("radio-group", "单选组合与垂直排列", "一组互斥的 16×16 圆形 Radio 配合使用，支持横向与 vertical(true) 纵向排列。", "RadioGroup::new(\"rg\", options, s.val.clone()).vertical(true).on_change(...).build(&theme)", d_group),
            CodeBoxSpec::new("radio-block", "Block 单选组合", "设置 block(true) 将 RadioGroup 宽度拉满父容器并等分选项宽度。", "RadioGroup::new(\"rg-blk\", options, \"Apple\").option_type(RadioOptionType::Button).button_style(RadioButtonStyle::Solid).block(true).build(&theme)", d_block).ribbon("5.21+"),
            CodeBoxSpec::new("radio-button", "描边、填底按钮样式与整组禁用", "相邻按钮共享 1px 内侧边框零重叠，支持 Outline / Solid 风格及整组或单项禁用。", "RadioGroup::new(\"rg-btn\", options, s.val.clone()).option_type(RadioOptionType::Button).button_style(RadioButtonStyle::Solid).build(&theme)", d_button),
            CodeBoxSpec::new("radio-size", "大、中、小三种大小", "大中小三种按钮组合，高度分别对应 40px / 32px / 24px。", "RadioGroup::new(\"rg-lg\", options, s.val.clone()).option_type(RadioOptionType::Button).size(ComponentSize::Large).build(&theme)", d_size),
        ],
        vec![
            ApiRow::new("checked / value", "当前是否选中 / RadioGroup 当前选中值", "bool / String", "false / -"),
            ApiRow::new("options", "以配置形式设置选项数组", "Vec<ChoiceOption>", "[]"),
            ApiRow::new("option_type", "默认圆点或按钮式单选", "RadioOptionType (Default | Button)", "Default"),
            ApiRow::new("button_style", "Radio.Button 描边或实心填底风格", "RadioButtonStyle (Outline | Solid)", "Outline"),
            ApiRow::new("size", "按钮尺寸（仅对 Button 样式生效）", "ComponentSize (Large | Middle | Small)", "Middle"),
            ApiRow::new("vertical", "垂直方向排列", "bool", "false"),
            ApiRow::new("block", "宽度调整为父容器 100% 并等宽分布", "bool", "false"),
            ApiRow::new("disabled", "禁用单个选项或整组单选框", "bool", "false"),
            ApiRow::new("on_change", "选项变化时的回调函数", "Fn(&mut S, &str, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("radioSize / dotSize", "单选圆框与中心白点尺寸", "f32", "16.0 / 6.0"),
            TokenRow::new("buttonBg / buttonColor", "单选按钮默认背景与文本色", "Color", "#FFFFFF / rgba(0,0,0,0.88)"),
            TokenRow::new("buttonSolidCheckedBg", "实心单选按钮激活背景色", "Color", "#1677FF"),
            TokenRow::new("buttonSolidCheckedColor", "实心单选按钮激活文本色", "Color", "#FFFFFF"),
            TokenRow::new("buttonCheckedBgDisabled", "禁用且选中状态按钮背景色", "Color", "rgba(0,0,0,0.15)"),
            TokenRow::new("buttonPaddingInline", "按钮左右内边距 (Middle / Small)", "f32", "15.0 / 7.0"),
        ],
    )
}

fn doc_rate(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let tip_val = ENTRY_B_LOCAL.with(|c| c.borrow().rate_tip_val);
    let tip_labels = ["terrible", "bad", "normal", "good", "wonderful"];
    let cur_tip = if tip_val >= 1.0 {
        tip_labels.get((tip_val.round() as usize).saturating_sub(1)).copied().unwrap_or("")
    } else {
        ""
    };

    let d_basic = col()
        .gap(12.0)
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(Rate::new("rate-doc-sz-sm", 3.0).size(ComponentSize::Small).build(theme))
                .child(text("Small (15px)").font(theme.font_sm()).color(theme.color_text_tertiary)),
        )
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(Rate::new("rate-doc-sz-md", 3.0).size(ComponentSize::Middle).build(theme))
                .child(text("Middle (20px)").font(theme.font_sm()).color(theme.color_text_tertiary)),
        )
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(Rate::new("rate-doc-sz-lg", 4.0).size(ComponentSize::Large).build(theme))
                .child(text("Large (25px)").font(theme.font_sm()).color(theme.color_text_tertiary)),
        );

    let d_half = row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            Rate::new("rate-doc-half", s.rate_val)
                .allow_half(true)
                .on_change(|st: &mut GalleryState, v, _| st.rate_val = v)
                .build(theme),
        )
        .child(Tag::new(format!("{:.1} 星", s.rate_val)).color(TagColor::Warning).build(theme));

    let d_tooltips = row()
        .flex_wrap()
        .gap(14.0)
        .center_y()
        .child(
            Rate::new("rate-doc-tips", tip_val)
                .tooltips(tip_labels)
                .on_change(|_: &mut GalleryState, v, _| {
                    ENTRY_B_LOCAL.with(|c| c.borrow_mut().rate_tip_val = v);
                })
                .build(theme),
        )
        .child(
            text(if cur_tip.is_empty() { "未评分" } else { cur_tip })
                .font(theme.font_base())
                .color(theme.color_text_secondary),
        );

    let d_clear = col()
        .gap(12.0)
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(Rate::new("rate-doc-clr-yes", 3.0).allow_clear(true).build(theme))
                .child(text("allowClear: true（再次点击当前星清除）").font(theme.font_sm()).color(theme.color_text_secondary)),
        )
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(Rate::new("rate-doc-clr-no", 3.0).allow_clear(false).build(theme))
                .child(text("allowClear: false").font(theme.font_sm()).color(theme.color_text_secondary)),
        )
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(Rate::new("rate-doc-ro", 4.0).disabled(true).build(theme))
                .child(text("disabled: true（只读）").font(theme.font_sm()).color(theme.color_text_tertiary)),
        );

    let d_char = col()
        .gap(12.0)
        .child(
            Rate::new("rate-doc-heart", 3.5)
                .allow_half(true)
                .character_icon(&icons::HEART_FILLED)
                .color(hex(0xEB2F96))
                .build(theme),
        )
        .child(
            Rate::new("rate-doc-letter", 2.5)
                .allow_half(true)
                .character("A")
                .size(ComponentSize::Large)
                .build(theme),
        )
        .child(
            Rate::new("rate-doc-cjk", 4.0)
                .allow_half(true)
                .character("好")
                .build(theme),
        )
        .child(
            Rate::new("rate-doc-fn", 3.0)
                .character_icons(vec![
                    &icons::DISLIKE,
                    &icons::DISLIKE,
                    &icons::SMILE,
                    &icons::LIKE,
                    &icons::FIRE_FILLED,
                ])
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("rate-size", "基本与三种尺寸", "支持 Small (15px) / Middle (20px) / Large (25px) 三种尺寸评分。", "Rate::new(\"rate\", 3.0).size(ComponentSize::Large).build(&theme)", d_basic).ribbon("6.0+"),
            CodeBoxSpec::new("rate-half", "半星与键盘微调", "开启 allow_half(true) 支持点击左/右半星，并支持键盘方向键按 0.5 步进微调。", "Rate::new(\"rate\", s.rate_val).allow_half(true).on_change(|st, v, _| st.rate_val = v).build(&theme)", d_half),
            CodeBoxSpec::new("rate-tooltips", "文案展现与悬停提示", "通过 tooltips 为每一级星标配置悬停气泡与文案说明。", "Rate::new(\"rate\", v).tooltips([\"terrible\", \"bad\", \"normal\", \"good\", \"wonderful\"]).build(&theme)", d_tooltips),
            CodeBoxSpec::new("rate-clear", "清除与只读状态", "默认 allow_clear(true) 允许再次点击清除；disabled(true) 进入只读态。", "Rate::new(\"rate\", 3.0).allow_clear(false).build(&theme)", d_clear),
            CodeBoxSpec::new("rate-char", "其他字符与自定义图标", "可将星星替换为官方 SVG 图标、英文字母、中文字符或按位置映射不同图标。", "Rate::new(\"rate\", 3.5).allow_half(true).character_icon(&icons::HEART_FILLED).build(&theme)", d_char),
        ],
        vec![
            ApiRow::new("value", "当前评分数值", "f32", "0.0"),
            ApiRow::new("count", "star 总数", "usize", "5"),
            ApiRow::new("size", "星星尺寸 (Small / Middle / Large)", "ComponentSize", "Middle"),
            ApiRow::new("allow_half", "是否允许半选", "bool", "false"),
            ApiRow::new("allow_clear", "是否允许再次点击后清除", "bool", "true"),
            ApiRow::new("disabled", "只读，无法进行交互", "bool", "false"),
            ApiRow::new("tooltips", "自定义每项的悬停提示文案", "Vec<String>", "[]"),
            ApiRow::new("character / character_icon", "自定义字符或官方 SVG 图标", "String / &'static Icon", "STAR_FILLED"),
            ApiRow::new("color", "自定义点亮色值", "Color", "#FADB14"),
            ApiRow::new("on_change", "评分变化时的回调", "Fn(&mut S, f32, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("starColor", "点亮星星金色 (yellow6)", "Color", "#FADB14"),
            TokenRow::new("starBg", "未点亮星星底色", "Color", "rgba(0,0,0,0.06)"),
            TokenRow::new("starSize / SM / LG", "中 / 小 / 大星星尺寸", "f32", "20.0 / 15.0 / 25.0"),
            TokenRow::new("starHoverScale", "星星悬停缩放系数", "f32", "1.1"),
        ],
    )
}

fn doc_switch(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let sw_dis = ENTRY_B_LOCAL.with(|c| c.borrow().sw_disabled);

    let d_basic = Switch::new("sw-doc-1", s.switch_on)
        .on_change(|st: &mut GalleryState| st.switch_on = !st.switch_on)
        .build(theme);

    let d_disabled = col()
        .gap(8.0)
        .items_start()
        .child(Switch::new("sw-doc-dis", true).disabled(sw_dis).build(theme))
        .child(
            Button::new("Toggle disabled")
                .key("sw-doc-toggle-dis")
                .primary()
                .on_press(|_: &mut GalleryState| {
                    ENTRY_B_LOCAL.with(|c| {
                        let mut st = c.borrow_mut();
                        st.sw_disabled = !st.sw_disabled;
                    });
                })
                .build(theme),
        );

    let d_text = col()
        .gap(16.0)
        .items_start()
        .child(
            Switch::new("sw-doc-txt", true)
                .checked_children("On")
                .unchecked_children("Off")
                .build(theme),
        )
        .child(
            Switch::new("sw-doc-num", true)
                .checked_children("1")
                .unchecked_children("0")
                .build(theme),
        )
        .child(
            Switch::new("sw-doc-ic", true)
                .checked_icon(&icons::CHECK)
                .unchecked_icon(&icons::CLOSE)
                .build(theme),
        )
        .child(
            Switch::new("sw-doc-ic-txt", true)
                .checked_icon(&icons::SMILE)
                .checked_children("Happy")
                .unchecked_icon(&icons::FROWN)
                .unchecked_children("Sad")
                .build(theme),
        );

    let d_size = col()
        .gap(5.0)
        .items_start()
        .child(Switch::new("sw-doc-md", true).build(theme))
        .child(
            Switch::new("sw-doc-sm", s.switch_small_on)
                .small(true)
                .on_change(|st: &mut GalleryState| st.switch_small_on = !st.switch_small_on)
                .build(theme),
        );

    let d_loading = col()
        .gap(5.0)
        .items_start()
        .child(Switch::new("sw-doc-load", true).loading(true).build(theme))
        .child(Switch::new("sw-doc-load-sm", false).small(true).loading(true).build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("sw-basic", "基本", "最简单的用法，0.2s ease-in-out 平滑过渡把手与点击弥散 <Wave /> 波纹。", "Switch::new(\"sw\", s.on).on_change(|st| st.on = !st.on).build(&theme)", d_basic),
            CodeBoxSpec::new("sw-disabled", "不可用", "Switch 失效状态（禁用后隐藏把手阴影并屏蔽交互与波纹）。", "Switch::new(\"sw\", true).disabled(true).build(&theme)", d_disabled),
            CodeBoxSpec::new("sw-text", "文字和图标", "带有文字和图标，轨道宽度由左右最长文案与官方 SVG 图标自然撑开并平滑滑移切换。", "Switch::new(\"sw\", true).checked_icon(&icons::CHECK).unchecked_icon(&icons::CLOSE).build(&theme)", d_text),
            CodeBoxSpec::new("sw-size", "两种大小", "size=\"small\" 表示小号开关（28×16），默认为标准 44×22 尺寸。", "Switch::new(\"sw-sm\", s.on).small(true).on_change(...).build(&theme)", d_size),
            CodeBoxSpec::new("sw-loading", "加载中", "标识开关操作仍在执行中，把手内嵌官方 SPINNING LoadingOutlined 图标并屏蔽交互与阴影。", "Switch::new(\"sw\", true).loading(true).build(&theme)", d_loading),
        ],
        vec![
            ApiRow::new("checked", "指定当前是否选中", "bool", "false"),
            ApiRow::new("size / small", "开关大小 (Middle 44×22 / Small 28×16)", "ComponentSize / bool", "Middle / false"),
            ApiRow::new("disabled", "是否禁用", "bool", "false"),
            ApiRow::new("loading", "加载中的开关", "bool", "false"),
            ApiRow::new("wave", "是否开启点击弥散 <Wave /> 波纹效果", "bool", "true"),
            ApiRow::new("checked_children / unchecked_children", "开启与关闭状态内嵌文字", "Option<String>", "None"),
            ApiRow::new("checked_icon / unchecked_icon", "开启与关闭状态内嵌官方 SVG 图标", "Option<&'static Icon>", "None"),
            ApiRow::new("on_change", "变化时的回调函数（受控模式）", "Fn(&mut S)", "-"),
            ApiRow::new("on_click", "点击时的回调函数（兼容非受控点击监听）", "Fn(&mut S)", "-"),
        ],
        vec![
            TokenRow::new("trackHeight / trackHeightSM", "标准 / 小号开关轨道高度", "f32", "22.0 / 16.0"),
            TokenRow::new("trackMinWidth / SM", "标准 / 小号开关最小宽度", "f32", "44.0 / 28.0"),
            TokenRow::new("handleSize / handleSizeSM", "标准 / 小号圆形把手直径", "f32", "18.0 / 12.0"),
            TokenRow::new("trackPadding", "把手与轨道内边距", "f32", "2.0"),
            TokenRow::new("innerMinMargin / MaxMargin", "内容区域最小/最大水平留白", "f32", "9.0 / 24.0"),
            TokenRow::new("handleShadow", "开关把手底部柔和投影", "Shadow", "0 2px 4px rgba(0,35,11,0.2)"),
        ],
    )
}
