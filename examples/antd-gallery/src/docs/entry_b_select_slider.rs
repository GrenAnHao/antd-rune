//! Dedicated official Ant Design v6.7.3 doc pages for `Select` and `Slider`.

use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct SelectLocal { size: ComponentSize }
impl Default for SelectLocal {
    fn default() -> Self { Self { size: ComponentSize::Middle } }
}

#[derive(Clone)]
struct SliderLocal {
    disabled: bool,
    basic_range: (f32, f32),
    int_val: f64,
    dec_val: f64,
    reverse: bool,
    drag_range: (f32, f32),
}
impl Default for SliderLocal {
    fn default() -> Self {
        Self {
            disabled: false,
            basic_range: (20.0, 50.0),
            int_val: 8.0,
            dec_val: 0.42,
            reverse: true,
            drag_range: (20.0, 60.0),
        }
    }
}

pub(super) fn doc_select(
    meta: &ComponentMeta,
    s: &GalleryState,
    cx: &UiCtx,
) -> El {
    let sel_size = read_doc::<SelectLocal>(cx, "select").size;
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
    let grouped_opts = || {
        vec![
            SelectOption::new("jack", "Jack").group("Manager"),
            SelectOption::new("lucy", "Lucy").group("Manager"),
            SelectOption::new("yiminghe", "Yiminghe").group("Engineer"),
            SelectOption::new("chloe", "Chloe").group("Engineer"),
        ]
    };

    let d_basic = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    el().w(200.0).child(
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
                    ),
                )
                .child(
                    el().w(140.0).child(
                        Select::new("sel-doc-dis", basic_opts())
                            .value(Some("lucy"))
                            .disabled(true)
                            .build(cx),
                    ),
                )
                .child(
                    el().w(140.0).child(
                        Select::new("sel-doc-load", basic_opts())
                            .value(Some("lucy"))
                            .loading(true)
                            .build(cx),
                    ),
                ),
        );

    let d_multi = col()
        .w_full()
        .gap(10.0)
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

    let d_tags_group = col()
        .w_full()
        .gap(10.0)
        .child(
            Select::new("sel-doc-tags", tech_opts())
                .mode(SelectMode::Tags)
                .values(vec!["tokens".into()])
                .allow_clear(true)
                .placeholder("输入并回车可创建自由标签")
                .build(cx),
        )
        .child(
            Select::new("sel-doc-group", grouped_opts())
                .value(Some("lucy"))
                .searchable(true)
                .allow_clear(true)
                .build(cx),
        );

    let d_variants = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(10.0)
                .child(el().w(200.0).child(Select::new("sel-doc-v-out", basic_opts()).value(Some("lucy")).variant(Variant::Outlined).build(cx)))
                .child(el().w(200.0).child(Select::new("sel-doc-v-fill", basic_opts()).value(Some("jack")).variant(Variant::Filled).build(cx))),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(10.0)
                .child(el().w(200.0).child(Select::new("sel-doc-v-borderless", basic_opts()).value(Some("yiminghe")).variant(Variant::Borderless).build(cx)))
                .child(el().w(200.0).child(Select::new("sel-doc-v-under", basic_opts()).value(Some("lucy")).variant(Variant::Underlined).build(cx))),
        );

    let cur_sz_key = match sel_size {
        ComponentSize::Large => "Large",
        ComponentSize::Middle => "Middle",
        ComponentSize::Small => "Small",
    };
    let d_size_status = col()
        .w_full()
        .gap(10.0)
        .child(
            RadioGroup::new(
                "sel-doc-sz-pick",
                vec![
                    ChoiceOption::new("Large", "Large"),
                    ChoiceOption::new("Middle", "Middle"),
                    ChoiceOption::new("Small", "Small"),
                ],
                cur_sz_key,
            )
            .option_type(RadioOptionType::Button)
            .size(ComponentSize::Small)
            .on_change(|st: &mut GalleryState, v, _| {
                mutate_doc::<SelectLocal>(st, "select", "select", |l| {
                    l.size = match v {
                        "Large" => ComponentSize::Large,
                        "Small" => ComponentSize::Small,
                        _ => ComponentSize::Middle,
                    };
                });
            })
            .build(cx),
        )
        .child(
            Select::new("sel-doc-sz-single", basic_opts())
                .value(Some("lucy"))
                .size(sel_size)
                .prefix("User")
                .allow_clear(true)
                .build(cx),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(10.0)
                .child(el().w(200.0).child(Select::new("sel-doc-st-err", basic_opts()).value(Some("lucy")).status(ValidateStatus::Error).size(sel_size).build(cx)))
                .child(el().w(200.0).child(Select::new("sel-doc-st-warn", basic_opts()).value(Some("jack")).status(ValidateStatus::Warning).size(sel_size).build(cx))),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("sel-single", "基本使用、搜索、清除与加载", "展开后支持关键字实时过滤、上下方向键导航、Escape 关闭、一键清除及 loading / disabled 态。", "Select::new(\"sel\", opts).value(s.val.as_deref()).allow_clear(true).show_search(...).build(&theme, &mut layer)", d_basic),
            CodeBoxSpec::new("sel-multi", "多选、最大选中数与折叠标签", "多选器支持 24px 标签胶囊、max_count(3) 实时计数限制与 max_tag_count(2) 溢出折叠 +N ...。", "Select::new(\"msel\", opts).mode(SelectMode::Multiple).max_count(3).build(&theme, &mut layer)", d_multi).ribbon("5.13+"),
            CodeBoxSpec::new("sel-tags", "自由标签模式与分组选项", "Tags 模式支持输入并回车直接创建新标签；SelectOption::group 将选项按分组标题归类展示。", "Select::new(\"tags\", opts).mode(SelectMode::Tags).build(&theme, &mut layer)", d_tags_group),
            CodeBoxSpec::new("sel-variants", "四种形态变体", "支持 Outlined / Filled / Borderless / Underlined 四种 Ant Design v6 形态变体。", "Select::new(\"sel\", opts).variant(Variant::Filled).build(&theme, &mut layer)", d_variants).ribbon("5.13+"),
            CodeBoxSpec::new("sel-size-status", "三种大小、前缀与校验状态", "切换 Large (40px) / Middle (32px) / Small (24px) 实时预览，并演示 prefix 与 Error / Warning 状态。", "Select::new(\"sel\", opts).prefix(\"User\").status(ValidateStatus::Error).build(&theme, &mut layer)", d_size_status),
        ],
        vec![
            ApiRow::new("mode", "单选、多选或自由标签模式", "SelectMode (Single | Multiple | Tags)", "Single"),
            ApiRow::new("value / values", "当前选中项（单选 / 多选）", "Option<&str> / Vec<String>", "None / []"),
            ApiRow::new("options", "数据化选项列表，支持 disabled 与 group 分组", "Vec<SelectOption>", "[]"),
            ApiRow::new("variant", "形态变体 (Outlined / Filled / Borderless / Underlined)", "Variant", "Outlined"),
            ApiRow::new("size / status", "选择框尺寸 / 校验状态 (Error | Warning)", "ComponentSize / ValidateStatus", "Middle / -"),
            ApiRow::new("show_search / searchable", "受控或内置搜索过滤", "(&TextEdit, lens) / bool", "- / false"),
            ApiRow::new("allow_clear / loading / disabled", "一键清除 / 加载中图标 / 禁用态", "bool", "false"),
            ApiRow::new("max_count / max_tag_count", "最大可选数量与多选标签折叠上限", "Option<usize>", "None"),
            ApiRow::new("prefix", "选择框前缀文案", "Option<String>", "None"),
            ApiRow::new("on_choose / on_clear", "选中与清空回调", "Fn(&mut S, &str, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("optionSelectedBg / Color", "下拉选中项背景与文字色", "Color", "#E6F4FF / #1677FF"),
            TokenRow::new("optionActiveBg / Height", "悬停背景与选项行高", "Color / f32", "rgba(0,0,0,0.04) / 32.0"),
            TokenRow::new("multipleItemBg", "多选标签背景色", "Color", "rgba(0,0,0,0.06)"),
            TokenRow::new("multipleItemHeight / SM / LG", "中 / 小 / 大多选标签高度", "f32", "24.0 / 18.0 / 32.0"),
            TokenRow::new("selectorBg", "选择框默认背景色", "Color", "#FFFFFF"),
        ],
    )
}

pub(super) fn doc_slider(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = read_doc::<SliderLocal>(cx, "slider");
    let (sld_dis, basic_rng, int_v, dec_v, rev, drag_rng) = (
        st.disabled,
        st.basic_range,
        st.int_val,
        st.dec_val,
        st.reverse,
        st.drag_range,
    );

    let temp_marks = |sl: Slider| {
        sl.marks(vec![(0.0, "0°C"), (26.0, "26°C"), (37.0, "37°C")])
            .mark_styled(100.0, "100°C", hex(0xFF5500), true)
    };

    let d_basic = col()
        .w_full()
        .gap(14.0)
        .child(
            Slider::new("sld-doc-basic-single", s.slider_val)
                .disabled(sld_dis)
                .on_change(|st: &mut GalleryState, v, _| st.slider_val = v)
                .build(cx),
        )
        .child(
            Slider::new_range("sld-doc-basic-range", basic_rng.0, basic_rng.1)
                .disabled(sld_dis)
                .on_range_change(|st: &mut GalleryState, lo, hi, _| {
                    mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.basic_range = (lo, hi));
                })
                .build(cx),
        )
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(text("Disabled:").font(theme.font_base()).color(theme.color_text_secondary))
                .child(
                    Switch::new("sld-doc-dis-sw", sld_dis)
                        .small(true)
                        .on_change(|st: &mut GalleryState| {
                            mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.disabled = !l.disabled);
                        })
                        .build(cx),
                )
                .child(Tag::new(format!("Range [{:.0}, {:.0}]", basic_rng.0, basic_rng.1)).preset(PresetColor::Blue).build(cx)),
        );

    let d_sync = col()
        .w_full()
        .gap(14.0)
        .child(
            row()
                .w_full()
                .gap(14.0)
                .center_y()
                .child(
                    Slider::new("sld-doc-int", int_v as f32)
                        .range(1.0, 20.0)
                        .step(1.0)
                        .on_change(|st: &mut GalleryState, v, _| {
                            mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.int_val = v as f64);
                        })
                        .build(cx)
                        .grow(1.0),
                )
                .child(
                    el().w(108.0).child(
                        InputNumber::new("sld-doc-int-num", int_v)
                            .min(1.0)
                            .max(20.0)
                            .step(1.0)
                            .on_change(|st: &mut GalleryState, v, _| {
                                mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.int_val = v);
                            })
                            .build(cx),
                    ),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(14.0)
                .center_y()
                .child(
                    Slider::new("sld-doc-dec", dec_v as f32)
                        .range(0.0, 1.0)
                        .step(0.01)
                        .on_change(|st: &mut GalleryState, v, _| {
                            mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.dec_val = v as f64);
                        })
                        .build(cx)
                        .grow(1.0),
                )
                .child(
                    el().w(108.0).child(
                        InputNumber::new("sld-doc-dec-num", dec_v)
                            .min(0.0)
                            .max(1.0)
                            .step(0.01)
                            .precision(2)
                            .on_change(|st: &mut GalleryState, v, _| {
                                mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.dec_val = v);
                            })
                            .build(cx),
                    ),
                ),
        );

    let d_marks = col()
        .w_full()
        .gap(16.0)
        .child(text("included = true").font(theme.font_strong()).color(theme.color_text))
        .child(
            temp_marks(Slider::new("sld-doc-main", s.slider_val))
                .on_change(|st: &mut GalleryState, v, _| st.slider_val = v)
                .build(cx),
        )
        .child(temp_marks(Slider::new_range("sld-doc-marks-rng", 26.0, 37.0)).build(cx))
        .child(text("included = false").font(theme.font_strong()).color(theme.color_text))
        .child(temp_marks(Slider::new("sld-doc-excl", 37.0)).included(false).build(cx))
        .child(text("marks & step = 10 / marks_only (step = null)").font(theme.font_strong()).color(theme.color_text))
        .child(temp_marks(Slider::new("sld-doc-step10", 37.0)).step(10.0).dots(true).build(cx))
        .child(temp_marks(Slider::new("sld-doc-marksonly", 37.0)).marks_only(true).build(cx));

    let d_vertical = row()
        .w_full()
        .flex_wrap()
        .gap(32.0)
        .pl(12.0)
        .py(8.0)
        .child(Slider::new("sld-doc-v1", 30.0).vertical(true).height(200.0).build(cx))
        .child(Slider::new_range("sld-doc-v2", 20.0, 50.0).vertical(true).step(10.0).height(200.0).build(cx))
        .child(temp_marks(Slider::new_range("sld-doc-v3", 26.0, 37.0)).vertical(true).height(200.0).build(cx));

    let d_tip_rev = col()
        .w_full()
        .gap(20.0)
        .pt(14.0)
        .child(
            Slider::new("sld-doc-fmt", 48.0)
                .tip_formatter(|v| format!("{v:.0}%"))
                .tooltip_open(true)
                .build(cx),
        )
        .child(
            Slider::new("sld-doc-rev-s", 30.0)
                .reverse(rev)
                .build(cx),
        )
        .child(
            Slider::new_range("sld-doc-rev-r", 20.0, 50.0)
                .reverse(rev)
                .build(cx),
        )
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(text("Reversed:").font(theme.font_base()).color(theme.color_text_secondary))
                .child(
                    Switch::new("sld-doc-rev-sw", rev)
                        .small(true)
                        .on_change(|st: &mut GalleryState| {
                            mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.reverse = !l.reverse);
                        })
                        .build(cx),
                ),
        );

    let d_drag_track = col()
        .w_full()
        .gap(12.0)
        .child(
            Slider::new_range("sld-doc-dragtrack", drag_rng.0, drag_rng.1)
                .draggable_track(true)
                .on_range_change(|st: &mut GalleryState, lo, hi, _| {
                    mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.drag_range = (lo, hi));
                })
                .build(cx),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(text("拖拽中间高亮轨道可整体平移区间，按 Escape 撤销：").font(theme.font_sm()).color(theme.color_text_secondary))
                .child(Tag::new(format!("[{:.0}, {:.0}]", drag_rng.0, drag_rng.1)).preset(PresetColor::Geekblue).build(cx)),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("sld-basic", "基本与双滑块范围", "单滑块与 Slider::new_range 双滑块模式，均支持 1:1 拖拽与 Escape 撤销，支持开关切换禁用。", "Slider::new_range(\"rng\", lo, hi).on_range_change(|st, a, b, _| ...).build(&theme)", d_basic),
            CodeBoxSpec::new("sld-input-sync", "带输入框的滑块", "与 InputNumber 双向联动，支持整数步进 (1~20) 与高精度小数步进 (0~1, step=0.01)。", "Slider::new(\"s\", v).range(0.0, 1.0).step(0.01).on_change(...).build(&theme)", d_sync),
            CodeBoxSpec::new("sld-marks", "带标签的滑块 (marks / included / step)", "演示 included=true/false、彩色加粗刻度、dots 步进圆点及 marks_only(true) 仅吸附刻度。", "Slider::new(\"sld\", v).marks(vec![(0.0, \"0°C\"), (37.0, \"37°C\")]).mark_styled(100.0, \"100°C\", hex(0xFF5500), true).build(&theme)", d_marks),
            CodeBoxSpec::new("sld-vertical", "垂直方向", "vertical(true) 垂直滑动条，支持单点、双点步进与带温度刻度的垂直范围选择。", "Slider::new_range(\"vs\", 26.0, 37.0).vertical(true).height(200.0).marks(...).build(&theme)", d_vertical),
            CodeBoxSpec::new("sld-tip-reverse", "自定义提示、常显气泡与反向坐标轴", "tip_formatter 自定义百分比格式、tooltip_open(true) 常显气泡以及 reverse(true) 反向坐标轴。", "Slider::new(\"s\", 48.0).tip_formatter(|v| format!(\"{v:.0}%\")).tooltip_open(true).build(&theme)", d_tip_rev),
            CodeBoxSpec::new("sld-draggable-track", "范围可拖拽 (draggableTrack)", "开启 draggable_track(true) 后可直接拖拽双滑块之间的高亮轨道整体平移选区。", "Slider::new_range(\"dt\", 20.0, 60.0).draggable_track(true).build(&theme)", d_drag_track),
        ],
        vec![
            ApiRow::new("Slider::new / new_range", "单滑块 / 双滑块范围构造器", "f32 / (f32, f32)", "0.0 / (0.0, 0.0)"),
            ApiRow::new("range(min, max) / step", "数值上下限区间与步长", "(f32, f32) / f32", "(0.0, 100.0) / 1.0"),
            ApiRow::new("marks / mark_styled", "轨道刻度圆点与可点击文字标签（支持自定义颜色与加粗）", "Vec<(f32, String)>", "[]"),
            ApiRow::new("included / dots / marks_only", "包含高亮轨 / 步进点 / 仅吸附刻度 (step=null)", "bool", "true / false / false"),
            ApiRow::new("vertical / height / width", "垂直方向开关与显式高/宽", "bool / Option<f32>", "false / 200.0 / auto"),
            ApiRow::new("reverse / draggable_track", "反向坐标轴 / 双滑块范围整体可拖拽", "bool", "false"),
            ApiRow::new("tooltip / tooltip_open / tip_formatter", "悬停气泡开关 / 常显控制 / 自定义格式化函数", "bool / Fn(f32) -> String", "Hover / IDENTITY"),
            ApiRow::new("disabled", "禁用滑块", "bool", "false"),
            ApiRow::new("on_change / on_range_change", "单点或双点数值变化回调", "Fn(&mut S, ...)", "-"),
        ],
        vec![
            TokenRow::new("railSize / dotSize", "滑轨粗细与刻度圆点直径", "f32", "4.0 / 8.0"),
            TokenRow::new("handleSize / handleSizeHover", "圆柄默认与悬停尺寸", "f32", "14.0 / 16.0"),
            TokenRow::new("railBg / railHoverBg", "轨道底色与悬停色", "Color", "rgba(0,0,0,0.04) / 0.06"),
            TokenRow::new("trackBg / trackHoverBg", "已滑过轨道默认与悬停色", "Color", "#91CAFF / #69B1FF"),
            TokenRow::new("handleActiveColor / Outline", "手柄激活描边与光晕色", "Color", "#1677FF / rgba(22,119,255,0.2)"),
        ],
    )
}
