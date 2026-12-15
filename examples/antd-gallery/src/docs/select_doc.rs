//! Dedicated Ant Design v6.7.3 documentation page for `Select` (all 22 official interactive demos).

use antd_rune::data_entry::select::{MaxTagCount, SelectLabeledValue};
use antd_rune::prelude::*;
use rune::{El, TextEdit, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct SelectLocal {
    size: ComponentSize,
    coord_prov: String,
    coord_city: String,
    labeled: SelectLabeledValue,
    hide_vals: Vec<String>,
    user_query: String,
    custom_items: Vec<String>,
    placement: Placement,
}

impl Default for SelectLocal {
    fn default() -> Self {
        Self {
            size: ComponentSize::Middle,
            coord_prov: "Zhejiang".into(),
            coord_city: "Hangzhou".into(),
            labeled: SelectLabeledValue::new("green", "Green (30)"),
            hide_vals: Vec::new(),
            user_query: String::new(),
            custom_items: vec!["jack".into(), "lucy".into()],
            placement: Placement::TopLeft,
        }
    }
}

fn tokenize_csv_quotes(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in raw.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                let t = cur.trim();
                if !t.is_empty() {
                    out.push(t.to_owned());
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    let tail = cur.trim();
    if !tail.is_empty() {
        out.push(tail.to_owned());
    }
    out
}

pub fn doc_select(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let loc = read_doc::<SelectLocal>(cx, "select");
    let basic_opts = || {
        vec![
            SelectOption::new("jack", "Jack"),
            SelectOption::new("lucy", "Lucy"),
            SelectOption::new("yiminghe", "Yiminghe"),
            SelectOption::new("disabled", "Disabled").disabled(true),
        ]
    };
    let tech_opts = || {
        vec![
            SelectOption::new("tokens", "Design Tokens v6"),
            SelectOption::new("a11y", "AccessKit Native"),
            SelectOption::new("wgpu", "WGPU DX12 / Metal"),
            SelectOption::new("motion", "Spring Motion"),
            SelectOption::new("layout", "Flex & Grid Engine"),
        ]
    };
    let country_opts = || {
        vec![
            SelectOption::new("china", "China").field("emoji", "🇨🇳").field("desc", "China (中国)"),
            SelectOption::new("usa", "USA").field("emoji", "🇺🇸").field("desc", "USA (美国)"),
            SelectOption::new("japan", "Japan").field("emoji", "🇯🇵").field("desc", "Japan (日本)"),
            SelectOption::new("korea", "Korea").field("emoji", "🇰🇷").field("desc", "Korea (韩国)"),
        ]
    };
    let num_opts = || {
        vec![
            SelectOption::new("1", "Not Identified"),
            SelectOption::new("2", "Closed"),
            SelectOption::new("3", "Communicated"),
            SelectOption::new("4", "Identified"),
            SelectOption::new("5", "Resolved"),
            SelectOption::new("6", "Cancelled"),
        ]
    };

    let d_basic = row().flex_wrap().gap(10.0).center_y()
        .child(el().w(200.0).child(
            Select::new("sel-doc-single", basic_opts())
                .value(s.select_val.as_deref())
                .open(s.select_open)
                .allow_clear(true)
                .show_search(&s.select_search, |st: &mut GalleryState| &mut st.select_search)
                .on_toggle(|st: &mut GalleryState| st.select_open = !st.select_open)
                .on_close(|st: &mut GalleryState, _| st.select_open = false)
                .on_choose(|st: &mut GalleryState, v, _| st.select_val = Some(v.to_owned()))
                .on_clear(|st: &mut GalleryState, _| st.select_val = None)
                .build(cx),
        ))
        .child(el().w(140.0).child(Select::new("sel-doc-dis", basic_opts()).value(Some("lucy")).disabled(true).build(cx)))
        .child(el().w(140.0).child(Select::new("sel-doc-load", basic_opts()).value(Some("lucy")).loading(true).build(cx)));

    let d_filter_opt = el().w(220.0).child(
        Select::new("sel-doc-filter-opt", basic_opts())
            .searchable(true)
            .filter_option_fn(|q, opt| opt.label.to_ascii_lowercase().starts_with(&q.to_ascii_lowercase()))
            .placeholder("Prefix-match filter")
            .build(cx),
    );

    let d_multi_field = el().w(300.0).child(
        Select::new("sel-doc-multi-field", country_opts())
            .mode(SelectMode::Multiple)
            .searchable(true)
            .option_filter_props(vec!["label".into(), "value".into(), "desc".into()])
            .option_render(|cx, opt| {
                row().gap(6.0).center_y()
                    .child(text(opt.get_field("emoji").unwrap_or("")).font(cx.theme().font_base()))
                    .child(text(opt.get_field("desc").unwrap_or(&opt.label)).font(cx.theme().font_base()))
            })
            .placeholder("按国家名或中文拼音搜索")
            .build(cx),
    );

    let d_opt_render = el().w(300.0).child(
        Select::new("sel-doc-opt-render", country_opts())
            .mode(SelectMode::Multiple)
            .values(vec!["china".into()])
            .option_render(|cx, opt| {
                row().gap(8.0).center_y()
                    .child(text(opt.get_field("emoji").unwrap_or("")).font(cx.theme().font_base()))
                    .child(text(opt.get_field("desc").unwrap_or(&opt.label)).font(cx.theme().font_base()).color(cx.theme().color_text))
            })
            .build(cx),
    );

    let d_search_sort = el().w(220.0).child(
        Select::new("sel-doc-sort", num_opts())
            .searchable(true)
            .placeholder("Search to Select (sorted)")
            .filter_sort(|a, b| a.label.to_ascii_lowercase().cmp(&b.label.to_ascii_lowercase()))
            .build(cx),
    );

    let d_multi = col().w_full().gap(10.0)
        .child(
            Select::new("sel-doc-multi", tech_opts())
                .mode(SelectMode::Multiple)
                .values(s.multi_sel_vals.clone())
                .open(s.multi_sel_open)
                .allow_clear(true)
                .on_toggle(|st: &mut GalleryState| st.multi_sel_open = !st.multi_sel_open)
                .on_close(|st: &mut GalleryState, _| st.multi_sel_open = false)
                .on_clear(|st: &mut GalleryState, _| st.multi_sel_vals.clear())
                .on_choose(|st: &mut GalleryState, v, _| {
                    if let Some(p) = st.multi_sel_vals.iter().position(|x| x == v) {
                        st.multi_sel_vals.remove(p);
                    } else {
                        st.multi_sel_vals.push(v.to_owned());
                    }
                })
                .build(cx),
        )
        .child(
            Select::new("sel-doc-maxcount", tech_opts())
                .mode(SelectMode::Multiple)
                .values(vec!["tokens".into(), "wgpu".into()])
                .max_count(3)
                .allow_clear(true)
                .placeholder("最多选择 3 项 (maxCount=3)")
                .build(cx),
        )
        .child(
            Select::new("sel-doc-maxtag", tech_opts())
                .mode(SelectMode::Multiple)
                .values(vec!["tokens".into(), "a11y".into(), "wgpu".into(), "motion".into()])
                .max_tag_count(2)
                .allow_clear(true)
                .build(cx),
        );

    let grouped_opts = vec![
        SelectOption::new("jack", "Jack").group("Manager"),
        SelectOption::new("lucy", "Lucy").group("Manager"),
        SelectOption::new("yiminghe", "Yiminghe").group("Engineer"),
        SelectOption::new("chloe", "Chloe").group("Engineer"),
    ];
    let d_tags_group = col().w_full().gap(10.0)
        .child(Select::new("sel-doc-tags", tech_opts()).mode(SelectMode::Tags).values(vec!["tokens".into()]).allow_clear(true).build(cx))
        .child(Select::new("sel-doc-group", grouped_opts).value(Some("lucy")).searchable(true).allow_clear(true).build(cx));

    let cities = match loc.coord_prov.as_str() {
        "Jiangsu" => vec![SelectOption::new("Nanjing", "Nanjing"), SelectOption::new("Suzhou", "Suzhou"), SelectOption::new("Zhenjiang", "Zhenjiang")],
        _ => vec![SelectOption::new("Hangzhou", "Hangzhou"), SelectOption::new("Ningbo", "Ningbo"), SelectOption::new("Wenzhou", "Wenzhou")],
    };
    let d_coord = row().flex_wrap().gap(10.0)
        .child(el().w(140.0).child(
            Select::new("sel-doc-coord-p", vec![SelectOption::new("Zhejiang", "Zhejiang"), SelectOption::new("Jiangsu", "Jiangsu")])
                .value(Some(loc.coord_prov.as_str()))
                .on_choose(|st: &mut GalleryState, v, _| {
                    mutate_doc::<SelectLocal>(st, "select", "select", |l| {
                        l.coord_prov = v.to_owned();
                        l.coord_city = if v == "Jiangsu" { "Nanjing" } else { "Hangzhou" }.into();
                    });
                })
                .build(cx),
        ))
        .child(el().w(140.0).child(
            Select::new("sel-doc-coord-c", cities)
                .value(Some(loc.coord_city.as_str()))
                .on_choose(|st: &mut GalleryState, v, _| {
                    mutate_doc::<SelectLocal>(st, "select", "select", |l| l.coord_city = v.to_owned());
                })
                .build(cx),
        ));

    let d_label_val = col().gap(8.0)
        .child(el().w(200.0).child(
            Select::new("sel-doc-liv", vec![SelectOption::new("jack", "Jack (100)"), SelectOption::new("green", "Green (30)"), SelectOption::new("lucy", "Lucy (101)")])
                .labeled_value(Some(loc.labeled.clone()))
                .on_choose_labeled(|st: &mut GalleryState, lv, _| {
                    mutate_doc::<SelectLocal>(st, "select", "select", |l| l.labeled = lv);
                })
                .build(cx),
        ))
        .child(Text::new(format!("labelInValue: value={:?}, label={:?}", loc.labeled.value, loc.labeled.label)).secondary().build(cx));

    let d_auto_tok = el().w_full().max_w(360.0).child(
        Select::new("sel-doc-autotok", tech_opts())
            .mode(SelectMode::Tags)
            .token_separators(vec![",".into()])
            .placeholder("输入逗号 `,` 自动切分标签")
            .build(cx),
    );

    let d_cust_tok = el().w_full().max_w(360.0).child(
        Select::new("sel-doc-custtok", vec![SelectOption::new("New York", "New York"), SelectOption::new("San Francisco, CA", "San Francisco, CA")])
            .mode(SelectMode::Tags)
            .tokenizer(tokenize_csv_quotes)
            .placeholder("支持带引号分词（回车生成，如 \"San Francisco, CA\", Austin）")
            .build(cx),
    );

    let all_users = ["alice", "bob", "charlie", "david", "elena"];
    let matched_users: Vec<SelectOption> = all_users.iter()
        .filter(|u| loc.user_query.is_empty() || u.contains(&loc.user_query.to_ascii_lowercase()))
        .map(|u| SelectOption::new(*u, format!("@{u}")).field("mail", format!("{u}@antd.dev")))
        .collect();
    let d_users = el().w(300.0).child(
        Select::new("sel-doc-users", matched_users)
            .mode(SelectMode::Multiple)
            .searchable(true)
            .filter_option(false)
            .not_found_slot(Slot::render(|cx| row().gap(6.0).center().child(Spin::new().size(ComponentSize::Small).build(cx)).child(text("No user match").font(cx.theme().font_sm()))))
            .on_search(|st: &mut GalleryState, q, _| {
                mutate_doc::<SelectLocal>(st, "select", "select", |l| l.user_query = q.to_owned());
            })
            .option_render(|cx, opt| row().gap(8.0).center_y().child(AntIcon::new(&icons::USER).size(12.0).color(cx.theme().primary.base).build(cx)).child(text(opt.label.clone()).font(cx.theme().font_base())).child(text(opt.get_field("mail").unwrap_or("")).font(cx.theme().font_sm()).color(cx.theme().color_text_tertiary)))
            .placeholder("Select users (filterOption=false)")
            .build(cx),
    );

    let d_suffix = row().flex_wrap().gap(10.0)
        .child(el().w(160.0).child(Select::new("sel-doc-suf-1", basic_opts()).value(Some("lucy")).suffix_icon(&icons::SMILE).build(cx)))
        .child(el().w(160.0).child(Select::new("sel-doc-suf-2", basic_opts()).value(Some("jack")).prefix("Prefix").suffix_icon(&icons::FROWN).build(cx)));

    let custom_opts: Vec<SelectOption> = loc.custom_items.iter().map(|i| SelectOption::new(i.clone(), i.clone())).collect();
    let d_custom_menu = el().w(300.0).child(
        Select::new("sel-doc-custom-popup", custom_opts)
            .placeholder("custom dropdown render")
            .popup_render(move |cx, menu| {
                let ne = TextEdit::default();
                col().w_full().child(menu)
                    .child(Divider::new().margin(4.0).build(cx))
                    .child(row().px(8.0).pb(6.0).gap(8.0).center_y()
                        .child(el().grow(1.0).min_w(0.0).child(
                            Input::new("sel-doc-add-in", &ne).size(ComponentSize::Small).placeholder("Please enter item").build(cx),
                        ))
                        .child(Button::new("Add item").icon(&icons::PLUS).size(ComponentSize::Small).variant(ButtonVariant::Text)
                            .on_press(|st: &mut GalleryState| {
                                mutate_doc::<SelectLocal>(st, "select", "select", |l| {
                                    let idx = l.custom_items.len() + 1;
                                    l.custom_items.push(format!("New item {idx}"));
                                });
                            })
                            .build(cx)))
            })
            .build(cx),
    );

    let d_hide_sel = el().w_full().max_w(340.0).child(
        Select::new("sel-doc-hide-sel", vec![SelectOption::new("Apples", "Apples"), SelectOption::new("Nails", "Nails"), SelectOption::new("Bananas", "Bananas"), SelectOption::new("Helicopters", "Helicopters")])
            .mode(SelectMode::Multiple)
            .hide_selected(true)
            .values(loc.hide_vals.clone())
            .on_change_values(|st: &mut GalleryState, vals, _| {
                mutate_doc::<SelectLocal>(st, "select", "select", |l| l.hide_vals = vals);
            })
            .placeholder("Inserted are removed")
            .build(cx),
    );

    let d_variants = col().w_full().gap(10.0)
        .child(row().flex_wrap().gap(10.0)
            .child(el().w(200.0).child(Select::new("sel-doc-v-out", basic_opts()).value(Some("lucy")).variant(Variant::Outlined).build(cx)))
            .child(el().w(200.0).child(Select::new("sel-doc-v-fill", basic_opts()).value(Some("jack")).variant(Variant::Filled).build(cx))))
        .child(row().flex_wrap().gap(10.0)
            .child(el().w(200.0).child(Select::new("sel-doc-v-borderless", basic_opts()).value(Some("yiminghe")).variant(Variant::Borderless).build(cx)))
            .child(el().w(200.0).child(Select::new("sel-doc-v-under", basic_opts()).value(Some("lucy")).variant(Variant::Underlined).build(cx))));

    let color_opts = vec![SelectOption::new("gold", "Gold"), SelectOption::new("lime", "Lime"), SelectOption::new("green", "Green"), SelectOption::new("cyan", "Cyan")];
    let d_tag_render = el().w(320.0).child(
        Select::new("sel-doc-tag-render", color_opts)
            .mode(SelectMode::Multiple)
            .values(vec!["gold".into(), "cyan".into()])
            .tag_render(|cx, props| {
                let t = cx.theme();
                let (bg, fg, bd) = match props.value.as_str() {
                    "gold" => (hex(0xFFFBE6), hex(0xD48806), hex(0xFFE58F)),
                    "lime" => (hex(0xFCFFE6), hex(0x7CB305), hex(0xEAFF8F)),
                    "green" => (t.success.bg, t.success.base, t.success.border),
                    _ => (t.primary.bg, t.primary.base, t.primary.border),
                };
                let mut chip = row().h(22.0).px(8.0).gap(4.0).center_y()
                    .radius(t.border_radius_sm).fill(bg).border(1.0, bd).border_layout()
                    .child(text(props.label).font(t.font_sm()).color(fg));
                if props.closable {
                    chip = chip.child(
                        el().w(12.0).h(12.0).center().cursor(rune::Cursor::Pointer)
                            .preserve_focus_on_press(true).on_press(props.on_close)
                            .child(AntIcon::new(&icons::CLOSE).size(9.0).color(fg).build(cx)),
                    );
                }
                chip
            })
            .build(cx),
    );

    let d_lbl_render = el().w(240.0).child(
        Select::new("sel-doc-lbl-render", vec![SelectOption::new("1", "Option 1"), SelectOption::new("2", "Option 2")])
            .value(Some("invalid"))
            .label_render(|cx, opt, val| match opt {
                Some(o) => text(format!("Selected: {}", o.label)).font(cx.theme().font_base()).color(cx.theme().primary.base),
                None => text(format!("No option match ({val})")).font(cx.theme().font_base()).color(cx.theme().warning.base),
            })
            .build(cx),
    );

    let resp_opts: Vec<SelectOption> = (10..30).map(|i| SelectOption::new(format!("r-{i}"), format!("Long Item {i}"))).collect();
    let d_resp = el().w_full().max_w(360.0).child(
        Select::new("sel-doc-resp", resp_opts)
            .mode(SelectMode::Multiple)
            .values(vec!["r-10".into(), "r-11".into(), "r-12".into(), "r-13".into(), "r-14".into(), "r-15".into()])
            .max_tag_count(MaxTagCount::Responsive)
            .max_tag_placeholder(|cx, omitted| text(format!("+ {} hidden", omitted.len())).font(cx.theme().font_sm()).color(cx.theme().primary.base))
            .build(cx),
    );

    let big_opts: Vec<SelectOption> = (0..10_000).map(|i| SelectOption::new(format!("b-{i}"), format!("Item {i:05} ({i:x})"))).collect();
    let d_big = el().w(300.0).child(Select::new("sel-doc-big", big_opts).virtual_scroll(true).searchable(true).placeholder("10,000 items (virtual)").build(cx));

    let cur_sz_key = match loc.size { ComponentSize::Large => "Large", ComponentSize::Small => "Small", _ => "Middle" };
    let d_size_status = col().w_full().gap(10.0)
        .child(RadioGroup::new("sel-doc-sz-pick", vec![ChoiceOption::new("Large", "Large"), ChoiceOption::new("Middle", "Middle"), ChoiceOption::new("Small", "Small")], cur_sz_key).option_type(RadioOptionType::Button).size(ComponentSize::Small).on_change(|st: &mut GalleryState, v, _| { mutate_doc::<SelectLocal>(st, "select", "select", |l| l.size = match v { "Large" => ComponentSize::Large, "Small" => ComponentSize::Small, _ => ComponentSize::Middle }); }).build(cx))
        .child(Select::new("sel-doc-sz-single", basic_opts()).value(Some("lucy")).size(loc.size).prefix("User").allow_clear(true).build(cx))
        .child(row().flex_wrap().gap(10.0)
            .child(el().w(200.0).child(Select::new("sel-doc-st-err", basic_opts()).value(Some("lucy")).status(ValidateStatus::Error).size(loc.size).build(cx)))
            .child(el().w(200.0).child(Select::new("sel-doc-st-warn", basic_opts()).value(Some("jack")).status(ValidateStatus::Warning).size(loc.size).build(cx))));

    let plc_key = match loc.placement { Placement::TopRight => "TopRight", Placement::BottomLeft => "BottomLeft", Placement::BottomRight => "BottomRight", _ => "TopLeft" };
    let d_placement = col().gap(10.0)
        .child(RadioGroup::new("sel-doc-plc-rg", vec![ChoiceOption::new("TopLeft", "topLeft"), ChoiceOption::new("TopRight", "topRight"), ChoiceOption::new("BottomLeft", "bottomLeft"), ChoiceOption::new("BottomRight", "bottomRight")], plc_key).option_type(RadioOptionType::Button).size(ComponentSize::Small).on_change(|st: &mut GalleryState, v, _| { mutate_doc::<SelectLocal>(st, "select", "select", |l| l.placement = match v { "TopRight" => Placement::TopRight, "BottomLeft" => Placement::BottomLeft, "BottomRight" => Placement::BottomRight, _ => Placement::TopLeft }); }).build(cx))
        .child(el().w(160.0).child(Select::new("sel-doc-plc-sel", vec![SelectOption::new("Hangzhou", "Hangzhou"), SelectOption::new("Ningbo", "Ningbo")]).value(Some("Hangzhou")).placement(loc.placement).build(cx)));

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("sel-single", "基本使用、搜索、清除与加载", "展开后支持关键字实时过滤、上下方向键导航、Escape 关闭、一键清除及 loading / disabled 态。", "Select::new(\"sel\", opts).allow_clear(true).show_search(...).build(cx)", d_basic),
            CodeBoxSpec::new("sel-search-filter-option", "自定义搜索规则 (filterOption)", "通过 `filter_option_fn` 定制模糊匹配或前缀匹配逻辑。", "Select::new(\"sel\", opts).searchable(true).filter_option_fn(|q, o| ...).build(cx)", d_filter_opt),
            CodeBoxSpec::new("sel-search-multi-field", "多字段筛选 (optionFilterProp)", "通过 `option_filter_props` 同时在 label、value 与自定义字段上执行关键字匹配。", "Select::new(\"sel\", opts).option_filter_props(vec![\"label\", \"desc\"]).build(cx)", d_multi_field),
            CodeBoxSpec::new("sel-multi", "多选、最大选中数与折叠标签", "多选器支持 24px 标签胶囊、max_count 与 max_tag_count 溢出折叠。", "Select::new(\"msel\", opts).mode(SelectMode::Multiple).max_count(3).build(cx)", d_multi).ribbon("5.13+"),
            CodeBoxSpec::new("sel-option-render", "自定义下拉选项渲染 (optionRender)", "通过 `option_render` 插槽自定义下拉选项行内的国旗、主副文案排版。", "Select::new(\"sel\", opts).option_render(|cx, o| ...).build(cx)", d_opt_render),
            CodeBoxSpec::new("sel-search-sort", "带排序的搜索 (filterSort)", "通过 `filter_sort` 对过滤后的选项按字母序重排。", "Select::new(\"sel\", opts).filter_sort(|a, b| a.label.cmp(&b.label)).build(cx)", d_search_sort),
            CodeBoxSpec::new("sel-tags", "自由标签模式与分组选项", "Tags 模式支持回车直接创建标签；SelectOption::group 归类分组展示。", "Select::new(\"tags\", opts).mode(SelectMode::Tags).build(cx)", d_tags_group),
            CodeBoxSpec::new("sel-coordinate", "联动选择器 (coordinate)", "省市两级 Select 联动更新下游可选项与默认城市。", "Select::new(\"city\", cities).value(Some(city)).build(cx)", d_coord),
            CodeBoxSpec::new("sel-label-in-value", "获得选项文本 (labelInValue)", "开启 `label_in_value` 后，`on_choose_labeled` 返回完整的 `{ value, label }` 结构体。", "Select::new(\"sel\", opts).labeled_value(...).on_choose_labeled(...).build(cx)", d_label_val),
            CodeBoxSpec::new("sel-automatic-tokenization", "自动分词 (tokenSeparators)", "Tags 模式下配置 `token_separators`（如逗号）输入即自动生成标签。", "Select::new(\"sel\", opts).mode(SelectMode::Tags).token_separators(vec![\",\"]).build(cx)", d_auto_tok),
            CodeBoxSpec::new("sel-custom-tokenization", "自定义分词 (tokenizer)", "通过 `tokenizer` 回调按引号 CSV 等自定义规则拆分多标签。", "Select::new(\"sel\", opts).mode(SelectMode::Tags).tokenizer(tokenize_csv_quotes).build(cx)", d_cust_tok),
            CodeBoxSpec::new("sel-select-users", "异步搜索用户 (on_search)", "关闭本地过滤 `filter_option(false)` 并搭配 `not_found_slot` 加载指示与头像行。", "Select::new(\"sel\", opts).filter_option(false).on_search(...).build(cx)", d_users),
            CodeBoxSpec::new("sel-suffix", "前后缀自定义图标 (suffix / prefix)", "通过 `suffix_icon` 与 `prefix` 替换选择框箭头及前缀内容。", "Select::new(\"sel\", opts).suffix_icon(&icons::SMILE).build(cx)", d_suffix),
            CodeBoxSpec::new("sel-custom-dropdown", "扩展下拉菜单 (popupRender)", "使用 `popup_render` 在下拉列表尾部挂载分隔线、输入框与新增按钮。", "Select::new(\"sel\", opts).popup_render(|cx, menu| ...).build(cx)", d_custom_menu),
            CodeBoxSpec::new("sel-hide-selected", "隐藏已选择选项 (hideSelected)", "开启 `hide_selected(true)` 在下拉菜单中过滤掉已被选中的选项。", "Select::new(\"sel\", opts).mode(SelectMode::Multiple).hide_selected(true).build(cx)", d_hide_sel),
            CodeBoxSpec::new("sel-variants", "四种形态变体", "支持 Outlined / Filled / Borderless / Underlined 四种 Ant Design v6 形态。", "Select::new(\"sel\", opts).variant(Variant::Filled).build(cx)", d_variants).ribbon("5.13+"),
            CodeBoxSpec::new("sel-custom-tag-render", "自定义标签渲染 (tagRender)", "自定义多选胶囊标签色彩与关闭按钮回调。", "Select::new(\"sel\", opts).tag_render(|cx, props| ...).build(cx)", d_tag_render),
            CodeBoxSpec::new("sel-custom-label-render", "自定义选中内容渲染 (labelRender)", "自定义触发器内回填展示，当值不在数据源中时渲染平滑兜底文案。", "Select::new(\"sel\", opts).label_render(|cx, opt, v| ...).build(cx)", d_lbl_render),
            CodeBoxSpec::new("sel-responsive", "响应式最大标签数 (MaxTagCount::Responsive)", "依据触发器实测宽度动态折叠超出标签并配合 `max_tag_placeholder` 展示隐藏数量。", "Select::new(\"sel\", opts).max_tag_count(MaxTagCount::Responsive).build(cx)", d_resp),
            CodeBoxSpec::new("sel-big-data", "大数据虚拟滚动 (virtual_scroll)", "10,000+ 选项通过 `El::virtual_rows_erased` 仅挂载视口及缓冲节点，零卡顿滚动。", "Select::new(\"sel\", big_opts).virtual_scroll(true).build(cx)", d_big),
            CodeBoxSpec::new("sel-size-status", "三种大小、前缀与校验状态", "切换 Large / Middle / Small 尺寸，并演示 prefix 与 Error / Warning 状态。", "Select::new(\"sel\", opts).prefix(\"User\").status(ValidateStatus::Error).build(cx)", d_size_status),
            CodeBoxSpec::new("sel-placement", "弹出位置 (placement)", "通过 `placement` 切换 TopLeft / TopRight / BottomLeft / BottomRight 弹出方向与滑入动效。", "Select::new(\"sel\", opts).placement(Placement::TopLeft).build(cx)", d_placement),
        ],
        vec![
            ApiRow::new("mode / value / values / labeled_value", "单选/多选/标签模式与受控值（含 labelInValue）", "SelectMode / Option<&str> / Vec<String>", "Single"),
            ApiRow::new("virtual_scroll / hide_selected", "虚拟列表窗口化开关与隐藏已选项开关", "Option<bool> / bool", "None (>64自动) / false"),
            ApiRow::new("token_separators / tokenizer", "Tags 自动分词分隔符与自定义分词回调", "Vec<String> / Fn(&str) -> Vec<String>", "-"),
            ApiRow::new("option_filter_props / filter_option_fn / filter_sort", "多字段过滤属性、自定义筛选与排序器", "Vec<String> / Fn / Ordering", "-"),
            ApiRow::new("option_render / label_render / tag_render / popup_render", "下拉行、选中值、多选标签与浮层外壳 Slot 定制", "Fn(&UiCtx, ...)", "-"),
            ApiRow::new("max_count / max_tag_count / max_tag_placeholder", "最大可选数与固定/响应式折叠标签", "Option<usize> / MaxTagCount", "None"),
            ApiRow::new("prefix / suffix / suffix_icon / placement", "前缀、自定义后缀插槽/图标与 12 向弹出方位", "Slot / IconSource / Placement", "BottomLeft"),
            ApiRow::new("parts / map_part / map_root", "SelectPart 类型安全部位修饰钩子", "PartModifiers<SelectPart>", "-"),
        ],
        vec![
            TokenRow::new("optionSelectedBg / Color", "下拉选中项背景与文字色", "Color", "#E6F4FF / #1677FF"),
            TokenRow::new("optionActiveBg / Height", "悬停背景与选项行高", "Color / f32", "rgba(0,0,0,0.04) / 32.0"),
            TokenRow::new("multipleItemBg", "多选标签背景色", "Color", "rgba(0,0,0,0.06)"),
            TokenRow::new("selectorBg", "选择框默认背景色", "Color", "#FFFFFF"),
        ],
    )
}
