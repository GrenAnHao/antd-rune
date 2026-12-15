//! Dedicated Ant Design v6 documentation page for `Input` (all 18 official visible demos).

#[path = "input_doc_more.rs"]
mod input_doc_more;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, TextEdit, TextStyle, col, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

fn title_l5(label: &str, theme: &AntTheme) -> El {
    text(label)
        .font(TextStyle::new(16.0, 600.0).lh(24.0))
        .color(theme.color_text)
}

pub fn render(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    let empty_ed = TextEdit::default();
    let compact_code_seed = TextEdit::new("0571");
    let compact_tel_seed = TextEdit::new("26888888");
    let compact_btn_seed = TextEdit::new("Combine input and button");
    let compact_addr_seed = TextEdit::new("Xihu District, Hangzhou");

    let r = theme.border_radius;
    let r_lg = theme.border_radius_lg;

    // 1. basic.tsx
    let d_basic = Input::new("inp-doc-basic", &empty_ed)
        .placeholder("Basic usage")
        .build(theme);

    // 2. size.tsx
    let d_size = col()
        .gap(16.0)
        .child(
            Input::new("inp-doc-size-lg", &empty_ed)
                .size(ComponentSize::Large)
                .placeholder("large size")
                .prefix_icon(&icons::USER)
                .build(theme),
        )
        .child(
            Input::new("inp-doc-size-md", &empty_ed)
                .size(ComponentSize::Middle)
                .placeholder("default size")
                .prefix_icon(&icons::USER)
                .build(theme),
        )
        .child(
            Input::new("inp-doc-size-sm", &empty_ed)
                .size(ComponentSize::Small)
                .placeholder("small size")
                .prefix_icon(&icons::USER)
                .build(theme),
        );

    // 3. variant.tsx
    let d_variants = col()
        .gap(12.0)
        .child(Input::new("inp-doc-v-outlined", &empty_ed).variant(Variant::Outlined).placeholder("Outlined").build(theme))
        .child(
            Input::new("inp-doc-v-filled", &empty_ed)
                .variant(Variant::Filled)
                .placeholder("Filled")
                .build(theme),
        )
        .child(Input::new("inp-doc-v-borderless", &empty_ed).variant(Variant::Borderless).placeholder("Borderless").build(theme))
        .child(Input::new("inp-doc-v-underlined", &empty_ed).variant(Variant::Underlined).placeholder("Underlined").build(theme))
        .child(SearchInput::new("inp-doc-v-search-filled", &empty_ed).variant(Variant::Filled).placeholder("Filled").build(theme));

    // 4. compact-style.tsx
    let d_compact = col()
        .w_full()
        .gap(16.0)
        .child(
            SpaceCompact::new()
                .block(true)
                .child(Input::new("inp-doc-cmp-1", &compact_tel_seed).build(theme))
                .build(theme),
        )
        .child(
            SpaceCompact::new()
                .block(true)
                .child(
                    Input::new("inp-doc-cmp-2a", &compact_code_seed)
                        .corners([r, 0.0, 0.0, r])
                        .border_sides([1.0, 0.0, 1.0, 1.0])
                        .build(theme)
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(
                    Input::new("inp-doc-cmp-2b", &compact_tel_seed)
                        .corners([0.0, r, r, 0.0])
                        .build(theme)
                        .grow(4.0)
                        .min_w(0.0),
                )
                .build(theme),
        )
        .child(
            SpaceCompact::new()
                .block(true)
                .child(
                    SpaceAddon::new("https://")
                        .corners([r, 0.0, 0.0, r])
                        .border_sides([1.0, 0.0, 1.0, 1.0])
                        .build(theme),
                )
                .child(
                    SearchInput::new("inp-doc-cmp-3", &empty_ed)
                        .placeholder("input search text")
                        .allow_clear(true)
                        .corners([0.0, r, r, 0.0])
                        .build(theme)
                        .grow(1.0)
                        .min_w(0.0),
                )
                .build(theme),
        )
        .child(
            SpaceCompact::new()
                .block(true)
                .child(
                    Input::new("inp-doc-cmp-4", &compact_btn_seed)
                        .corners([r, 0.0, 0.0, r])
                        .border_sides([1.0, 0.0, 1.0, 1.0])
                        .build(theme)
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(
                    Button::new("Submit")
                        .key("inp-doc-cmp-4-btn")
                        .primary()
                        .corners([0.0, r, r, 0.0])
                        .build(theme),
                )
                .build(theme),
        )
        .child(
            SpaceCompact::new()
                .block(true)
                .child(
                    Select::new(
                        "inp-doc-cmp-5-sel",
                        vec![
                            SelectOption::new("zhejiang", "Zhejiang"),
                            SelectOption::new("jiangsu", "Jiangsu"),
                        ],
                    )
                    .value(s.inp_compact_sel.as_deref())
                    .open(s.inp_compact_sel_open)
                    .width(106.0)
                    .corners([r, 0.0, 0.0, r])
                    .border_sides([1.0, 0.0, 1.0, 1.0])
                    .on_toggle(|st: &mut GalleryState| st.inp_compact_sel_open = !st.inp_compact_sel_open)
                    .on_close(|st: &mut GalleryState, _| st.inp_compact_sel_open = false)
                    .on_choose(|st: &mut GalleryState, v, _| st.inp_compact_sel = Some(v.to_owned()))
                    .build(theme, layer),
                )
                .child(
                    Input::new("inp-doc-cmp-5-in", &compact_addr_seed)
                        .corners([0.0, r, r, 0.0])
                        .build(theme)
                        .grow(1.0)
                        .min_w(0.0),
                )
                .build(theme),
        )
        .child(
            SpaceCompact::new()
                .block(true)
                .child(
                    SpaceAddon::icon(&icons::SEARCH)
                        .size(ComponentSize::Large)
                        .corners([r_lg, 0.0, 0.0, r_lg])
                        .border_sides([1.0, 0.0, 1.0, 1.0])
                        .build(theme),
                )
                .child(
                    Input::new("inp-doc-cmp-6a", &empty_ed)
                        .size(ComponentSize::Large)
                        .placeholder("large size")
                        .corners([0.0; 4])
                        .border_sides([1.0, 0.0, 1.0, 1.0])
                        .build(theme)
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(
                    Input::new("inp-doc-cmp-6b", &empty_ed)
                        .size(ComponentSize::Large)
                        .placeholder("another input")
                        .corners([0.0, r_lg, r_lg, 0.0])
                        .build(theme)
                        .grow(1.0)
                        .min_w(0.0),
                )
                .build(theme),
        );

    // 5. search-input.tsx
    let d_search = col()
        .w_full()
        .gap(8.0)
        .child(
            SearchInput::new("inp-doc-srch-1", &empty_ed)
                .width(200.0)
                .placeholder("input search text")
                .on_search(|st: &mut GalleryState, _| {
                    st.search_query_count += 1;
                    st.messages.info(format!("搜索触发 #{}", st.search_query_count));
                })
                .build(theme),
        )
        .child(
            SearchInput::new("inp-doc-srch-2", &empty_ed)
                .width(200.0)
                .placeholder("input search text")
                .allow_clear(true)
                .on_search(|st: &mut GalleryState, _| {
                    st.search_query_count += 1;
                    st.messages.info(format!("搜索/清空 #{}", st.search_query_count));
                })
                .build(theme),
        )
        .child(
            SpaceCompact::new()
                .block(true)
                .child(
                    SpaceAddon::new("https://")
                        .corners([r, 0.0, 0.0, r])
                        .border_sides([1.0, 0.0, 1.0, 1.0])
                        .build(theme),
                )
                .child(
                    SearchInput::new("inp-doc-srch-3", &empty_ed)
                        .placeholder("input search text")
                        .allow_clear(true)
                        .corners([0.0, r, r, 0.0])
                        .on_search(|st: &mut GalleryState, _| {
                            st.search_query_count += 1;
                            st.messages.info(format!("搜索触发 #{}", st.search_query_count));
                        })
                        .build(theme)
                        .grow(1.0)
                        .min_w(0.0),
                )
                .build(theme),
        )
        .child(
            SearchInput::new("inp-doc-srch-4", &empty_ed)
                .placeholder("input search text")
                .enter_button_icon(true)
                .on_search(|st: &mut GalleryState, _| {
                    st.search_query_count += 1;
                    st.messages.info(format!("主按钮图标搜索 #{}", st.search_query_count));
                })
                .build(theme),
        )
        .child(
            SearchInput::new("inp-doc-srch-5", &s.search_input)
                .placeholder("input search text")
                .allow_clear(true)
                .enter_button("Search")
                .size(ComponentSize::Large)
                .on_edit(|st: &mut GalleryState| &mut st.search_input)
                .on_search(|st: &mut GalleryState, _| {
                    st.search_query_count += 1;
                    st.messages.info(format!("Search: {}", st.search_input.text));
                })
                .build(theme),
        )
        .child(
            SearchInput::new("inp-doc-srch-6", &empty_ed)
                .placeholder("input search text")
                .enter_button("Search")
                .size(ComponentSize::Large)
                .suffix(AntIcon::new(&icons::AUDIO).size(16.0).color(theme.primary.base).build(theme))
                .on_search(|st: &mut GalleryState, _| {
                    st.search_query_count += 1;
                    st.messages.info(format!("语音搜索 #{}", st.search_query_count));
                })
                .build(theme),
        );

    // 6. search-input-loading.tsx
    let d_search_loading = col()
        .w_full()
        .gap(16.0)
        .child(SearchInput::new("inp-doc-srch-load-1", &empty_ed).placeholder("input search loading default").loading(true).build(theme))
        .child(SearchInput::new("inp-doc-srch-load-2", &empty_ed).placeholder("input search loading with enterButton").enter_button_icon(true).loading(true).build(theme))
        .child(SearchInput::new("inp-doc-srch-load-3", &empty_ed).placeholder("input search text").enter_button("Search").size(ComponentSize::Large).loading(true).build(theme));

    // 7. textarea.tsx
    let d_textarea = col()
        .w_full()
        .gap(16.0)
        .child(TextArea::new("inp-doc-ta-1", &empty_ed).rows(4).build(theme))
        .child(TextArea::new("inp-doc-ta-2", &empty_ed).rows(4).placeholder("maxLength is 6").max_length(6).build(theme));

    // 8. autosize-textarea.tsx
    let d_autosize = col()
        .w_full()
        .gap(24.0)
        .child(TextArea::new("inp-doc-as-1", &empty_ed).placeholder("Autosize height based on content lines").auto_size_bool(true).build(theme))
        .child(TextArea::new("inp-doc-as-2", &empty_ed).placeholder("Autosize height with minimum and maximum number of lines").auto_size(2, 6).build(theme))
        .child(
            TextArea::new("inp-doc-as-3", &s.inp_autosize_edit)
                .placeholder("Controlled autosize")
                .auto_size(3, 5)
                .on_edit(|st: &mut GalleryState| &mut st.inp_autosize_edit)
                .build(theme),
        );

    // 9. otp.tsx
    let blue_c = hex(0x1677FF);
    let red_c = hex(0xFF4D4F);
    let d_otp = col()
        .w_full()
        .gap(16.0)
        .items_start()
        .child(title_l5("With formatter (Upcase)", theme))
        .child(OtpInput::new("inp-doc-otp-1", &empty_ed).uppercase(true).build(theme))
        .child(title_l5("With Disabled", theme))
        .child(OtpInput::new("inp-doc-otp-2", &empty_ed).disabled(true).build(theme))
        .child(title_l5("With Length (8)", theme))
        .child(OtpInput::new("inp-doc-otp-3", &empty_ed).length(8).build(theme))
        .child(title_l5("With variant", theme))
        .child(OtpInput::new("inp-doc-otp-4", &empty_ed).variant(Variant::Filled).build(theme))
        .child(title_l5("With custom display character", theme))
        .child(OtpInput::new("inp-doc-otp-5", &empty_ed).mask_char("🔒").build(theme))
        .child(title_l5("With custom ReactNode separator", theme))
        .child(OtpInput::new("inp-doc-otp-6", &empty_ed).separator("/").build(theme))
        .child(title_l5("With custom function separator", theme))
        .child({
            let sep_font = theme.font_base();
            OtpInput::new("inp-doc-otp-7", &empty_ed)
                .separator_fn(move |i| {
                    Some(
                        text("—")
                            .font(sep_font)
                            .color(if i & 1 != 0 { red_c } else { blue_c }),
                    )
                })
                .build(theme)
        });

    let mut demos = vec![
        CodeBoxSpec::new(
            "inp-basic",
            "基本使用",
            "基本使用。",
            "Input::new(\"in\", &s.text).placeholder(\"Basic usage\").on_edit(|st: &mut S| &mut st.text).build(&theme)",
            d_basic,
        ),
        CodeBoxSpec::new(
            "inp-size",
            "三种大小",
            "我们为 Input 输入框定义了三种尺寸（大、中、小），高度分别为 40px、32px 和 24px。",
            "Input::new(\"lg\", &ed).size(ComponentSize::Large).placeholder(\"large size\").prefix_icon(&icons::USER).build(&theme)",
            d_size,
        ),
        CodeBoxSpec::new(
            "inp-variants",
            "形态变体",
            "Input 形态变体，可选 outlined、filled、borderless、underlined 四种形态。",
            "Input::new(\"in\", &ed).variant(Variant::Filled).placeholder(\"Filled\").build(&theme)",
            d_variants,
        )
        .ribbon("5.13.0"),
        CodeBoxSpec::new(
            "inp-compact",
            "紧凑模式",
            "使用 Space.Compact 创建紧凑模式，支持 Input、Select、SearchInput、Button 与 SpaceAddon 无缝拼接。",
            "SpaceCompact::new().block(true).child(SpaceAddon::new(\"https://\").build(theme)).child(SearchInput::new(\"s\", &ed).build(theme)).build(theme)",
            d_compact,
        ),
        CodeBoxSpec::new(
            "inp-search",
            "搜索框",
            "带有搜索按钮的输入框，支持默认图标按钮、主按钮图标 enter_button_icon(true)、主按钮文案 enterButton、前置前缀与 allowClear。",
            "SearchInput::new(\"s\", &ed).enter_button(\"Search\").size(ComponentSize::Large).allow_clear(true).build(theme)",
            d_search,
        ),
        CodeBoxSpec::new(
            "inp-search-loading",
            "搜索框 loading",
            "用于 onSearch 的时候展示 loading。",
            "SearchInput::new(\"s\", &ed).enter_button(\"Search\").size(ComponentSize::Large).loading(true).build(theme)",
            d_search_loading,
        ),
        CodeBoxSpec::new(
            "inp-textarea",
            "文本域",
            "用于多行输入。",
            "TextArea::new(\"ta\", &ed).rows(4).max_length(6).build(&theme)",
            d_textarea,
        ),
        CodeBoxSpec::new(
            "inp-autosize",
            "适应文本高度的文本域",
            "autoSize 属性适用于 textarea 节点，并且只有高度会自动变化。另外 auto_size 可以指定最小行数和最大行数。",
            "TextArea::new(\"ta\", &ed).auto_size(2, 6).build(&theme)",
            d_autosize,
        ),
        CodeBoxSpec::new(
            "inp-otp",
            "一次性密码框",
            "一次性密码输入框，支持逐格焦点、方向键切换、整串粘贴、formatter、mask 与自定义 separatorFn。",
            "OtpInput::new(\"otp\", &s.otp).length(6).uppercase(true).separator(\"/\").build(&theme)",
            d_otp,
        )
        .ribbon("5.16.0"),
    ];
    demos.extend(input_doc_more::demos_part_b(s, theme, layer));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        demos,
        vec![
            ApiRow::new("variant / size / status", "形态变体 / 三档尺寸 / 校验状态", "Variant / ComponentSize / ValidateStatus", "Outlined / Middle / None"),
            ApiRow::new("prefix / suffix / allow_clear / clear_icon", "前缀与后缀节点 / 清除按钮与自定义图标", "Option<El> / bool / Option<&Icon>", "false / None"),
            ApiRow::new("count / show_count / max_length / count_max", "CountConfig 定制计数 / 字数展示 / 硬截断 / 软上限", "CountConfig / bool / Option<usize>", "None / false"),
            ApiRow::new("styles / styles_fn", "自定义各语义化结构样式（对象或状态函数）", "InputStyles / TextAreaStyles / SearchStyles / OtpStyles", "None"),
            ApiRow::new("SearchInput::enter_button / enter_button_icon / loading", "主按钮确认文案 / 蓝底图标按钮 / 加载旋转态", "String / bool / bool", "Default / false"),
            ApiRow::new("PasswordInput::visibility_toggle / icon_render / suffix", "显隐切换 / 自定义图标渲染 / 5.27+ 后缀", "bool / Fn(bool)->El / Option<El>", "true / None"),
            ApiRow::new("TextArea::rows / auto_size / auto_size_bool / resizable", "固定行数 / 自适应行高区间 / 是否允许拖拽调高", "usize / (usize, usize) / bool", "(3, 6) / true for rows"),
            ApiRow::new("OtpInput::length / formatter / mask / separator / separator_fn", "验证码长度 / 格式化 / 掩码字符 / 分隔符或索引函数", "usize / Fn(&str)->String / String / Fn(usize)", "6 / None"),
            ApiRow::new("focus_edit / focus_uncontrolled_input", "编程式聚焦与选区定位 (Start / End / All)", "FocusCursor", "-"),
        ],
        vec![
            TokenRow::new("paddingInline / paddingInlineSM", "输入框水平内边距", "f32", "11.0 / 7.0"),
            TokenRow::new("paddingBlock / paddingBlockLG", "输入框垂直内边距", "f32", "4.0 / 7.0"),
            TokenRow::new("addonBg", "前后置拼接标签底色", "Color", "rgba(0,0,0,0.02)"),
            TokenRow::new("hoverBorderColor / activeBorderColor", "悬浮态与激活态边框色", "Color", "#4096FF / #1677FF"),
            TokenRow::new("activeShadow / errorActiveShadow", "激活态与错误态焦点光晕", "Shadow", "0 0 0 2px rgba(5,145,255,0.1)"),
        ],
    )
}
