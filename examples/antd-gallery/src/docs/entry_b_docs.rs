//! Dedicated doc pages for Data Entry Part B (`radio`, `rate`, `select`, `slider`, `switch`, `time-picker`, `transfer`, `tree-select`, `upload`).

use antd_rune::prelude::*;
use rune::{El, col, row};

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
        "radio" => doc_radio(meta, s, theme),
        "rate" => doc_rate(meta, s, theme),
        "select" => doc_select(meta, s, theme, layer),
        "slider" => doc_slider(meta, s, theme),
        "switch" => doc_switch(meta, s, theme),
        "time-picker" => doc_time_picker(meta, s, theme, layer),
        "transfer" => doc_transfer(meta, s, theme),
        "tree-select" => doc_tree_select(meta, s, theme, layer),
        _ => doc_upload(meta, s, theme),
    }
}

fn doc_radio(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let opts = || {
        vec![
            ChoiceOption::new("Hangzhou", "Hangzhou"),
            ChoiceOption::new("Shanghai", "Shanghai"),
            ChoiceOption::new("Beijing", "Beijing"),
            ChoiceOption::new("Chengdu", "Chengdu").disabled(true),
        ]
    };

    let d1 = col()
        .gap(12.0)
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

    let d2 = col()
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
            CodeBoxSpec::new("radio-group", "单选组合 (Radio.Group)", "一组互斥的 16×16 圆形 Radio 配合使用，支持横向与纵向排列。", "RadioGroup::new(\"rg\", options, s.val.clone()).on_change(...).build(&theme)", d1),
            CodeBoxSpec::new("radio-button", "填底与描边按钮样式 (Radio.Button)", "相邻按钮共享 1px 内侧边框零重叠，支持 Outline / Solid 风格及 Small / Middle / Large 三种尺寸。", "RadioGroup::new(\"rg-btn\", options, s.val.clone())\n    .option_type(RadioOptionType::Button)\n    .button_style(RadioButtonStyle::Solid)\n    .build(&theme)", d2),
        ],
        vec![
            ApiRow::new("option_type", "默认圆点或按钮式单选", "RadioOptionType (Default | Button)", "Default"),
            ApiRow::new("button_style", "按钮单选选中风格", "RadioButtonStyle (Outline | Solid)", "Outline"),
            ApiRow::new("size / vertical", "按钮尺寸与纵向排列开关", "ComponentSize / bool", "Middle / false"),
        ],
        vec![
            TokenRow::new("radio_size / dot_size", "单选圆框与中心白点尺寸", "f32", "16.0 / 6.0"),
            TokenRow::new("button_solid_checked_bg", "实心单选按钮激活背景色", "Color", "#1677FF"),
        ],
    )
}

fn doc_rate(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = row()
        .gap(16.0)
        .center_y()
        .child(
            Rate::new("rate-doc-half", s.rate_val)
                .allow_half(true)
                .on_change(|st: &mut GalleryState, v, _| st.rate_val = v)
                .build(theme),
        )
        .child(Tag::new(format!("{:.1} 星", s.rate_val)).color(TagColor::Warning).build(theme));

    let d2 = col()
        .gap(10.0)
        .child(Rate::new("rate-doc-sm", 3.5).size(ComponentSize::Small).allow_half(true).disabled(true).build(theme))
        .child(Rate::new("rate-doc-ro", 4.0).disabled(true).build(theme))
        .child(Rate::new("rate-doc-lg", 4.5).size(ComponentSize::Large).allow_half(true).disabled(true).build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("rate-half", "半星评价与键盘微调 (allow_half)", "支持点击左半区选中 x.5 半星、右半区选中整星，支持键盘左右方向键按 0.5 步进微调。", "Rate::new(\"rate\", s.rate_val).allow_half(true).on_change(|st, v, _| st.rate_val = v).build(&theme)", d1),
            CodeBoxSpec::new("rate-readonly", "三种尺寸与只读展示", "支持 Small (15px) / Middle (20px) / Large (25px) 与 disabled(true) 只读评分展示。", "Rate::new(\"rate-ro\", 4.0).disabled(true).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("count", "star 总数", "usize", "5"),
            ApiRow::new("allow_half / allow_clear", "允许半选 / 再次点击清除", "bool", "false / true"),
            ApiRow::new("size / disabled", "星星尺寸 / 只读禁用态", "ComponentSize / bool", "Middle / false"),
        ],
        vec![
            TokenRow::new("star_color", "点亮星星金色色值", "Color", "#FADB14"),
            TokenRow::new("star_size / star_bg", "标准星标尺寸 / 未点亮底色", "f32 / Color", "20.0 / rgba(0,0,0,0.06)"),
        ],
    )
}

fn doc_select(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let basic_opts = || {
        vec![
            SelectOption::new("jack", "Jack"),
            SelectOption::new("lucy", "Lucy"),
            SelectOption::new("yiminghe", "Yiminghe"),
            SelectOption::new("disabled", "Disabled").disabled(true),
        ]
    };

    let d1 = col()
        .w(240.0)
        .gap(10.0)
        .child(
            Select::new("sel-doc-single", basic_opts())
                .value(s.select_val.as_deref())
                .open(s.select_open)
                .allow_clear(true)
                .show_search(&s.select_search, |st: &mut GalleryState| &mut st.select_search)
                .on_toggle(|st: &mut GalleryState| st.select_open = !st.select_open)
                .on_close(|st: &mut GalleryState, _| st.select_open = false)
                .on_choose(|st: &mut GalleryState, v, _| st.select_val = Some(v.to_owned()))
                .on_clear(|st: &mut GalleryState, _| st.select_val = None)
                .build(theme, layer),
        )
        .child(
            Select::new("sel-doc-dis", basic_opts())
                .value(Some("lucy"))
                .disabled(true)
                .build(theme, layer),
        );

    let d2 = col()
        .w(280.0)
        .gap(10.0)
        .child(
            Select::new(
                "sel-doc-multi",
                vec![
                    SelectOption::new("tokens", "Design Tokens v6"),
                    SelectOption::new("a11y", "AccessKit Native"),
                    SelectOption::new("wgpu", "WGPU DX12 / Metal"),
                    SelectOption::new("motion", "Spring Motion"),
                ],
            )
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
            .build(theme, layer),
        );

    let d3 = col()
        .w(260.0)
        .gap(8.0)
        .child(Select::new("sel-doc-v-out", basic_opts()).value(Some("lucy")).variant(Variant::Outlined).build(theme, layer))
        .child(Select::new("sel-doc-v-fill", basic_opts()).value(Some("jack")).variant(Variant::Filled).build(theme, layer))
        .child(Select::new("sel-doc-v-under", basic_opts()).value(Some("yiminghe")).variant(Variant::Underlined).build(theme, layer))
        .child(Select::new("sel-doc-v-err", basic_opts()).value(Some("lucy")).status(ValidateStatus::Error).size(ComponentSize::Small).build(theme, layer));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("sel-single", "带搜索框、清除与禁用态", "展开后支持关键字实时过滤、Escape 关闭与右侧一键清空，自动对齐触发框宽度。", "Select::new(\"sel\", opts).value(s.val.as_deref()).allow_clear(true).show_search(...).build(&theme, &mut layer)", d1),
            CodeBoxSpec::new("sel-multi", "多选标签模式 (SelectMode::Multiple)", "多选器在框内渲染 24px 胶囊标签与关闭 `×`，下拉列表右侧显示主色对勾。", "Select::new(\"msel\", opts).mode(SelectMode::Multiple).values(s.vals.clone()).build(&theme, &mut layer)", d2),
            CodeBoxSpec::new("sel-variants", "四种形态变体、尺寸与校验态", "支持 Outlined / Filled / Borderless / Underlined 四种 v6 变体、24/32/40 尺寸及 Error/Warning 状态。", "Select::new(\"sel\", opts).variant(Variant::Filled).size(ComponentSize::Small).build(&theme, &mut layer)", d3).ribbon("5.13+"),
        ],
        vec![
            ApiRow::new("mode", "单选、多选或自由标签模式", "SelectMode (Single | Multiple | Tags)", "Single"),
            ApiRow::new("variant / size / status", "形态变体 / 控件尺寸 / 校验状态", "Variant / ComponentSize / ValidateStatus", "Outlined / Middle / -"),
            ApiRow::new("show_search / allow_clear", "弹层搜索过滤 / 一键清除", "(&TextEdit, Fn) / bool", "- / false"),
        ],
        vec![
            TokenRow::new("option_selected_bg", "下拉选中项背景色", "Color", "#E6F4FF"),
            TokenRow::new("multiple_item_height / bg", "多选标签高度与底色", "f32 / Color", "24.0 / rgba(0,0,0,0.06)"),
        ],
    )
}

fn doc_slider(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = col()
        .w_full()
        .gap(16.0)
        .child(
            row()
                .w_full()
                .gap(14.0)
                .center_y()
                .child(
                    Slider::new("sld-doc-main", s.slider_val)
                        .marks(vec![(0.0, "0°C"), (37.0, "37°C"), (100.0, "100°C")])
                        .on_change(|st: &mut GalleryState, v, _| st.slider_val = v)
                        .build(theme)
                        .grow(1.0),
                )
                .child(Tag::new(format!("{:.0}°C", s.slider_val)).preset(PresetColor::Blue).build(theme)),
        )
        .child(Slider::new("sld-doc-dis", s.slider_val).disabled(true).build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("sld-marks", "带刻度圆点、气泡提示与 1:1 拖拽滑动条", "自适应容器宽度 1:1 跟随鼠标拖拽，悬停显示数值气泡与光晕，支持 Escape 撤销本次拖拽及方向键微调。", "Slider::new(\"sld\", s.val).marks(vec![(0.0, \"0°C\"), (37.0, \"37°C\"), (100.0, \"100°C\")]).on_change(...).build(&theme)", d1)],
        vec![
            ApiRow::new("range(min, max) / step", "数值上下限区间与步长", "(f32, f32) / f32", "(0.0, 100.0) / 1.0"),
            ApiRow::new("width / tooltip", "显式宽度（默认自适应父宽）与悬停数值气泡", "Option<f32> / bool", "None / true"),
            ApiRow::new("marks", "按比例对齐的轨道刻度圆点与可点击文字", "Vec<(f32, String)>", "[]"),
        ],
        vec![
            TokenRow::new("rail_size / handle_size", "轨道高度与圆柄直径", "f32", "4.0 / 14.0"),
            TokenRow::new("track_bg / track_hover_bg", "已滑过轨道默认与悬停色", "Color", "#91CAFF / #69B1FF"),
        ],
    )
}

fn doc_switch(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            Switch::new("sw-doc-1", s.switch_on)
                .label("主开关")
                .on_change(|st: &mut GalleryState| st.switch_on = !st.switch_on)
                .build(theme),
        )
        .child(
            Switch::new("sw-doc-txt", s.switch_on)
                .checked_children("开启")
                .unchecked_children("关闭")
                .label("文字开关")
                .on_change(|st: &mut GalleryState| st.switch_on = !st.switch_on)
                .build(theme),
        )
        .child(
            Switch::new("sw-doc-sm", s.switch_small_on)
                .small(true)
                .label("迷你开关")
                .on_change(|st: &mut GalleryState| st.switch_small_on = !st.switch_small_on)
                .build(theme),
        )
        .child(Switch::new("sw-doc-load", true).loading(true).label("加载中开关").build(theme))
        .child(Switch::new("sw-doc-dis", false).disabled(true).label("禁用开关").build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("sw-basic", "基本用法、文字自适应、小尺寸与加载中", "标准 44×22 / 迷你 28×16 尺寸，文字开关按中英文宽度自动撑宽，loading 态在白色把手内驱动 GPU 旋转加载图标。", "Switch::new(\"sw\", s.on).checked_children(\"开启\").unchecked_children(\"关闭\").on_change(...).build(&theme)", d1)],
        vec![
            ApiRow::new("small", "小号开关 (28×16)", "bool", "false (44×22)"),
            ApiRow::new("checked_children / unchecked_children", "开启与关闭状态内嵌文案", "Option<String>", "None"),
            ApiRow::new("loading / disabled", "加载锁定态 / 禁用态", "bool", "false"),
        ],
        vec![
            TokenRow::new("track_height / handle_size", "轨道高度与圆形把手直径", "f32", "22.0 / 18.0"),
            TokenRow::new("color_text_quaternary", "未选中开关轨道默认色", "Color", "rgba(0,0,0,0.25)"),
        ],
    )
}

fn doc_time_picker(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let demo = row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            el_w(
                180.0,
                TimePicker::new("tp-doc-main", s.time_val)
                    .open(s.time_open)
                    .on_toggle(|st: &mut GalleryState| st.time_open = !st.time_open)
                    .on_close(|st: &mut GalleryState, _| st.time_open = false)
                    .on_change(|st: &mut GalleryState, t, _| st.time_val = Some(t))
                    .on_clear(|st: &mut GalleryState, _| st.time_val = None)
                    .build(theme, layer),
            ),
        )
        .child(
            el_w(
                156.0,
                TimePicker::new("tp-doc-hm", Some(TimeValue::new(9, 30, 0)))
                    .show_seconds(false)
                    .variant(Variant::Filled)
                    .build(theme, layer),
            ),
        );

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("tp-basic", "时 / 分 / 秒三列时间选择", "点击弹出 HH : mm : ss 滚动列面板，底部附带 Now 当前时间快捷项与 OK 确认按钮。", "TimePicker::new(\"tp\", s.time_val).open(s.time_open).on_change(...).build(&theme, &mut layer)", demo)],
        vec![
            ApiRow::new("TimeValue::new(h, m, s)", "24 小时制时间结构", "(u8, u8, u8)", "00:00:00"),
            ApiRow::new("on_change", "点选时/分/秒数值回调", "Fn(&mut S, TimeValue, &mut Tx)", "-"),
        ],
        vec![TokenRow::new("time_column_width", "单列数字选择宽度", "f32", "56.0")],
    )
}

fn el_w(w: f32, child: El) -> El {
    rune::el().w(w).child(child)
}

fn doc_transfer(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let demo = Transfer::new(
        "tr-doc-main",
        vec![
            TransferItem::new("k1", "content1 · Button"),
            TransferItem::new("k2", "content2 · Select"),
            TransferItem::new("k3", "content3 · Table"),
            TransferItem::new("k4", "content4 · Modal"),
            TransferItem::new("k5", "content5 · Tree").disabled(true),
        ],
    )
    .titles("Source 源列表", "Target 目标列表")
    .on_toggle_item(|st: &mut GalleryState, right, k, _| {
        if right { st.transfer.toggle_right(k); } else { st.transfer.toggle_left(k); }
    })
    .on_move(|st: &mut GalleryState, to_right, _| {
        if to_right { st.transfer.move_to_right(); } else { st.transfer.move_to_left(); }
    })
    .build(&s.transfer, theme);

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("tr-basic", "双栏穿梭框与头部三态全选", "40px 头部含三态全选与条目计数，选中行呈现主色浅底高亮，中间提供 Small 主色 `>` / `<` 穿梭按钮。", "Transfer::new(\"tr\", items).titles(\"Source\", \"Target\").on_toggle_item(...).on_move(...).build(&s.transfer, &theme)", demo)],
        vec![
            ApiRow::new("titles / disabled", "左右双栏标题与整体禁用开关", "(&str, &str) / bool", "(\"Source\", \"Target\") / false"),
            ApiRow::new("TransferState", "管理 target_keys / left_checked / right_checked", "TransferState", "-"),
        ],
        vec![
            TokenRow::new("header_height / item_height", "面板头部与列表行高度", "f32", "40.0 / 32.0"),
            TokenRow::new("list_width / list_height", "穿梭框单栏宽高与 8px 圆角", "f32", "212.0 / 240.0"),
        ],
    )
}

fn doc_tree_select(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let demo = el_w(
        280.0,
        TreeSelect::new(
            "ts-doc-main",
            vec![TreeNode::new("root", "parent 1").children(vec![
                TreeNode::new("parent-1-0", "parent 1-0").children(vec![
                    TreeNode::new("leaf-tokens", "leaf1 · Token Engine"),
                    TreeNode::new("leaf-grid", "leaf2 · 24-Col Grid"),
                ]),
                TreeNode::new("leaf-overlay", "parent 1-1 · OverlayLayer"),
            ])],
        )
        .value(s.tree_sel_val.as_deref())
        .expanded(s.tree_sel_expanded.clone())
        .open(s.tree_sel_open)
        .on_toggle(|st: &mut GalleryState| st.tree_sel_open = !st.tree_sel_open)
        .on_close(|st: &mut GalleryState, _| st.tree_sel_open = false)
        .on_select(|st: &mut GalleryState, k, _| st.tree_sel_val = Some(k.to_owned()))
        .on_expand(|st: &mut GalleryState, k, _| {
            if let Some(p) = st.tree_sel_expanded.iter().position(|x| x == k) {
                st.tree_sel_expanded.remove(p);
            } else {
                st.tree_sel_expanded.push(k.to_owned());
            }
        })
        .build(theme, layer),
    );

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("ts-basic", "树型层级下拉选择", "在下拉浮层中内嵌可展开/折叠的树结构，点击任意节点完成选值。", "TreeSelect::new(\"ts\", tree).value(s.val.as_deref()).expanded(s.exp.clone()).open(s.open).build(&theme, &mut layer)", demo)],
        vec![
            ApiRow::new("expanded", "当前展开的树节点 key 列表", "Vec<String>", "[]"),
            ApiRow::new("on_select / on_expand", "节点选中与折叠箭头点击回调", "Fn(&mut S, &str, &mut Tx)", "-"),
        ],
        vec![TokenRow::new("node_selected_bg", "树节点选中背景色", "Color", "#E6F4FF")],
    )
}

fn doc_upload(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let mut demo_files = s.upload_files.clone();
    if !demo_files.iter().any(|f| f.status == UploadStatus::Error) {
        demo_files.push(UploadFile {
            uid: "err-sample".into(),
            name: "corrupted-archive.bin".into(),
            status: UploadStatus::Error,
        });
    }

    let d1 = Upload::new("up-doc-btn", demo_files)
        .on_trigger(|st: &mut GalleryState, _| {
            let n = st.upload_files.len() + 1;
            st.upload_files.push(UploadFile {
                uid: format!("f{n}"),
                name: format!("release-asset-{n}.tar.gz"),
                status: UploadStatus::Done,
            });
        })
        .on_remove(|st: &mut GalleryState, uid, _| st.upload_files.retain(|f| f.uid != uid))
        .build(theme);

    let d2 = Upload::new("up-doc-drag", s.upload_files.clone())
        .dragger(true)
        .on_trigger(|st: &mut GalleryState, _| {
            let n = st.upload_files.len() + 1;
            st.upload_files.push(UploadFile {
                uid: format!("f{n}"),
                name: format!("dragger-bundle-{n}.wasm"),
                status: UploadStatus::Done,
            });
        })
        .on_remove(|st: &mut GalleryState, uid, _| st.upload_files.retain(|f| f.uid != uid))
        .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("up-click", "点击上传与多态文件列表", "支持 Done 附件图标、Uploading 旋转加载图标 + 2px 进度条、Error 红色错误态及悬停显现删除图标。", "Upload::new(\"up\", s.files.clone()).on_trigger(...).on_remove(...).build(&theme)", d1),
            CodeBoxSpec::new("up-dragger", "拖拽上传区域 (Upload.Dragger)", "开启 .dragger(true) 渲染虚线边框与 48px 主色 INBOX 图标区域，悬停边框高亮为主色。", "Upload::new(\"up-drag\", s.files.clone()).dragger(true).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("dragger / disabled", "拖拽大面板形态与禁用态", "bool", "false"),
            ApiRow::new("title / hint", "拖拽区主提示与副说明文案", "Option<String>", "官方默认文案"),
            ApiRow::new("UploadStatus", "Done | Uploading(u8) | Error", "UploadStatus", "Done"),
        ],
        vec![
            TokenRow::new("color_fill_alter", "拖拽区默认背景色", "Color", "#FAFAFA / #1D1D1D"),
            TokenRow::new("upload_thumbnail_size", "拖拽区 INBOX 主图标尺寸", "f32", "48.0"),
        ],
    )
}
