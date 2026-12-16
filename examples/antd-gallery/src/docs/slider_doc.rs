//! Dedicated Ant Design v6 documentation page for `Slider` (covering all 12 official
//! non-debug demos: basic, input-number, tip-formatter, event, mark, vertical,
//! show-tooltip, reverse, draggableTrack, multiple, editable, disabled-handle).

use antd_rune::data_entry::slider_rate::SliderPart;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct SliderLocal {
    disabled: bool,
    basic_range: (f32, f32),
    int_val: f64,
    dec_val: f64,
    event_live: f32,
    event_done: f32,
    mark_val: f32,
    reverse: bool,
    drag_range: (f32, f32),
    multi: Vec<f32>,
    editable_vals: Vec<f32>,
    dis_handles_vals: Vec<f32>,
    dis_handles: [bool; 3],
}

impl Default for SliderLocal {
    fn default() -> Self {
        Self {
            disabled: false,
            basic_range: (20.0, 50.0),
            int_val: 1.0,
            dec_val: 0.0,
            event_live: 30.0,
            event_done: 30.0,
            mark_val: 37.0,
            reverse: true,
            drag_range: (20.0, 60.0),
            multi: vec![0.0, 10.0, 20.0],
            editable_vals: vec![20.0, 80.0],
            dis_handles_vals: vec![20.0, 50.0, 80.0],
            dis_handles: [false, false, false],
        }
    }
}

fn slider_gradient_stop(pct: f32) -> rune::Color {
    let p = pct.clamp(0.0, 1.0);
    let r = (135.0 + (255.0 - 135.0) * p).round() as u32;
    let g = (208.0 + (204.0 - 208.0) * p).round() as u32;
    let b = (104.0 + (199.0 - 104.0) * p).round() as u32;
    hex((r << 16) | (g << 8) | b)
}

fn temp_marks(s: Slider) -> Slider {
    s.marks(vec![(0.0, "0°C"), (26.0, "26°C"), (37.0, "37°C")])
        .mark_styled(100.0, "100°C", hex(0xFF5500), true)
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let local: SliderLocal = read_doc(cx, "slider");

    let d_basic = col()
        .w_full().gap(2.0)
        .child(Slider::new("sld-doc-single", 30.0).disabled(local.disabled).build(cx))
        .child(
            Slider::new_range("sld-doc-range", local.basic_range.0, local.basic_range.1)
                .disabled(local.disabled)
                .on_range_change(|st: &mut GalleryState, lo, hi, _| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.basic_range = (lo, hi)))
                .build(cx),
        )
        .child(
            row().gap(6.0).center_y()
                .child(text("Disabled:").font(theme.font_base()).color(theme.color_text))
                .child(Switch::new("sld-doc-dis-sw", local.disabled).small(true).on_change(|st: &mut GalleryState| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.disabled = !l.disabled)).build(cx)),
        );

    let d_sync = col()
        .w_full().gap(10.0)
        .child(
            row().w_full().gap(16.0).center_y()
                .child(el().grow(1.0).min_w(0.0).child(Slider::new("sld-doc-int", local.int_val as f32).range(1.0, 20.0).step(1.0).on_change(|st: &mut GalleryState, v, _| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.int_val = v as f64)).build(cx)))
                .child(el().grow(1.0).min_w(0.0).child(InputNumber::new("sld-doc-int-num", local.int_val).min(1.0).max(20.0).step(1.0).on_change(|st: &mut GalleryState, v, _| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.int_val = v)).build(cx))),
        )
        .child(
            row().w_full().gap(16.0).center_y()
                .child(el().grow(1.0).min_w(0.0).child(Slider::new("sld-doc-dec", local.dec_val as f32).range(0.0, 1.0).step(0.01).on_change(|st: &mut GalleryState, v, _| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.dec_val = v as f64)).build(cx)))
                .child(el().grow(1.0).min_w(0.0).child(InputNumber::new("sld-doc-dec-num", local.dec_val).min(0.0).max(1.0).step(0.01).precision(2).on_change(|st: &mut GalleryState, v, _| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.dec_val = v)).build(cx))),
        );

    let d_tip_formatter = col()
        .w_full().gap(14.0)
        .child(Slider::new("sld-doc-tipfmt-pct", 30.0).tip_formatter(|v| format!("{v:.0}%")).build(cx))
        .child(Slider::new("sld-doc-tipfmt-none", 30.0).tip_formatter_none().build(cx));

    let d_event = col()
        .w_full().gap(12.0)
        .child(
            Slider::new("sld-doc-evt", local.event_live)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.event_live = v))
                .on_change_complete(|st: &mut GalleryState, v, _| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.event_done = v))
                .build(cx),
        )
        .child(text(format!("live: {:.0} · onChangeComplete: {:.0}", local.event_live, local.event_done)).font(theme.font_sm()).color(theme.color_text_secondary));

    let d_marks = col()
        .w_full().gap(10.0)
        .child(text("included=true").font(theme.font_strong()).color(theme.color_text))
        .child(temp_marks(Slider::new("sld-doc-main", local.mark_val)).on_change(|st: &mut GalleryState, v, _| { st.slider_val = v; mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.mark_val = v); }).build(cx))
        .child(temp_marks(Slider::new_range("sld-doc-marks-rng", 26.0, 37.0)).build(cx))
        .child(text("included=false").font(theme.font_strong()).color(theme.color_text))
        .child(temp_marks(Slider::new("sld-doc-excl", 37.0)).included(false).build(cx))
        .child(text("marks & step").font(theme.font_strong()).color(theme.color_text))
        .child(temp_marks(Slider::new("sld-doc-step10", 37.0)).step(10.0).build(cx))
        .child(text("step=null").font(theme.font_strong()).color(theme.color_text))
        .child(temp_marks(Slider::new("sld-doc-marksonly", 37.0)).marks_only(true).build(cx));

    let d_vertical = row()
        .w_full().flex_wrap().gap(70.0).pl(56.0).py(8.0)
        .child(Slider::new("sld-doc-v1", 30.0).vertical(true).height(300.0).build(cx))
        .child(Slider::new_range("sld-doc-v2", 20.0, 50.0).vertical(true).step(10.0).height(300.0).build(cx))
        .child(temp_marks(Slider::new_range("sld-doc-v3", 26.0, 37.0)).vertical(true).height(300.0).build(cx));

    let d_show_tip = col().w_full().pt(20.0).child(
        Slider::new("sld-doc-always-tip", 30.0).tooltip_open(true).build(cx),
    );

    let d_reverse = col()
        .w_full().gap(2.0)
        .child(Slider::new("sld-doc-rev-s", 30.0).reverse(local.reverse).build(cx))
        .child(Slider::new_range("sld-doc-rev-r", 20.0, 50.0).reverse(local.reverse).build(cx))
        .child(
            row().gap(6.0).center_y()
                .child(text("Reversed:").font(theme.font_base()).color(theme.color_text))
                .child(Switch::new("sld-doc-rev-sw", local.reverse).small(true).on_change(|st: &mut GalleryState| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.reverse = !l.reverse)).build(cx)),
        );

    let d_drag_track = Slider::new_range("sld-doc-dragtrack", local.drag_range.0, local.drag_range.1)
        .draggable_track(true)
        .on_range_change(|st: &mut GalleryState, lo, hi, _| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.drag_range = (lo, hi)))
        .build(cx);

    let g_start = slider_gradient_stop(local.multi.first().copied().unwrap_or(0.0) / 100.0);
    let g_end = slider_gradient_stop(local.multi.last().copied().unwrap_or(0.0) / 100.0);
    let d_multiple = Slider::new_multi("sld-doc-multi", local.multi.clone())
        .map_part(SliderPart::Track, |el_n, _| el_n.fill(rune::Color::TRANSPARENT))
        .map_part(SliderPart::Tracks, move |el_n, _| el_n.gradient(g_start, g_end))
        .on_multi_change(|st: &mut GalleryState, vals, _| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.multi = vals))
        .build(cx);

    let d_editable = Slider::new_multi("sld-doc-edit", local.editable_vals.clone())
        .editable(true).min_count(1).max_count(5)
        .on_multi_change(|st: &mut GalleryState, vals, _| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.editable_vals = vals))
        .build(cx);

    let d_dis_handle = col()
        .w_full().gap(12.0)
        .child(
            Slider::new_multi("sld-doc-dis-handles", local.dis_handles_vals.clone())
                .draggable_track(true).min_count(2).max_count(5)
                .disabled_handles(local.dis_handles.to_vec())
                .on_multi_change(|st: &mut GalleryState, vals, _| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.dis_handles_vals = vals))
                .build(cx),
        )
        .child(
            row().flex_wrap().gap(12.0)
                .child(Checkbox::new("sld-dh-0", local.dis_handles[0]).label("Disabled Handle 1").on_change(|st: &mut GalleryState| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.dis_handles[0] = !l.dis_handles[0])).build(cx))
                .child(Checkbox::new("sld-dh-1", local.dis_handles[1]).label("Disabled Handle 2").on_change(|st: &mut GalleryState| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.dis_handles[1] = !l.dis_handles[1])).build(cx))
                .child(Checkbox::new("sld-dh-2", local.dis_handles[2]).label("Disabled Handle 3").on_change(|st: &mut GalleryState| mutate_doc::<SliderLocal>(st, "slider", "slider", |l| l.dis_handles[2] = !l.dis_handles[2])).build(cx)),
        );

    render_doc_page(
        meta, s, cx, true,
        vec![
            CodeBoxSpec::new("sld-basic", "基本与双滑块范围", "单滑块与双滑块范围，均支持 1:1 拖拽与 Escape 撤销。", "Slider::new_range(\"rng\", lo, hi).build(cx)", d_basic),
            CodeBoxSpec::new("sld-input-sync", "带输入框的滑块", "与 InputNumber 双向同步整数与高精度小数。", "Slider::new(\"s\", v).range(0.0, 1.0).step(0.01).build(cx)", d_sync),
            CodeBoxSpec::new("sld-tip-formatter", "自定义提示 (tipFormatter)", "支持格式化百分比字符串或 tip_formatter_none() 完全关闭提示。", "Slider::new(\"s\", 30.0).tip_formatter(|v| format!(\"{v:.0}%\")).build(cx)", d_tip_formatter),
            CodeBoxSpec::new("sld-event", "事件 (onChange / onChangeComplete)", "拖拽时持续触发 on_change，松开鼠标后触发一次 on_change_complete。", "Slider::new(\"s\", v).on_change_complete(...).build(cx)", d_event),
            CodeBoxSpec::new("sld-marks", "带标签的滑块 (marks / included / dots)", "支持彩色加粗刻度、dots 步进点及 marks_only 仅吸附刻度。", "Slider::new(\"s\", v).marks(...).dots(true).build(cx)", d_marks),
            CodeBoxSpec::new("sld-vertical", "垂直方向", "vertical(true) 垂直方向单/双滑动条与温度刻度。", "Slider::new_range(\"vs\", 26.0, 37.0).vertical(true).build(cx)", d_vertical),
            CodeBoxSpec::new("sld-show-tooltip", "控制 Tooltip 显示 (tooltip.open)", "通过 tooltip_open(true) 始终展示滑块气泡。", "Slider::new(\"s\", 30.0).tooltip_open(true).build(cx)", d_show_tip),
            CodeBoxSpec::new("sld-tip-reverse", "反向坐标轴 (reverse)", "支持反向坐标轴切换，拖拽与键盘自动反向映射。", "Slider::new(\"s\", 30.0).reverse(true).build(cx)", d_reverse),
            CodeBoxSpec::new("sld-draggable-track", "范围可拖拽 (draggableTrack)", "拖拽双滑块之间高亮区整体平移区间。", "Slider::new_range(\"dt\", 20.0, 60.0).draggable_track(true).build(cx)", d_drag_track),
            CodeBoxSpec::new("sld-multiple", "多节点范围 (multiple & SliderPart)", "支持 3+ 节点范围并通过 SliderPart::Tracks 定制整段渐变背景。", "Slider::new_multi(\"m\", vec![0.0, 10.0, 20.0]).map_part(SliderPart::Tracks, ...).build(cx)", d_multiple).ribbon("5.13.0"),
            CodeBoxSpec::new("sld-editable", "动态增减节点 (editable)", "支持点击轨道新增手柄、垂直拖出轨道或按 Delete 删除，Esc 恢复全部节点。", "Slider::new_multi(\"e\", vec![20.0, 80.0]).editable(true).min_count(1).max_count(5).build(cx)", d_editable).ribbon("5.20.0"),
            CodeBoxSpec::new("sld-disabled-handle", "单独禁用某个滑块节点", "通过 disabled_handles 精确控制各节点可拖拽状态。", "Slider::new_multi(\"d\", vals).disabled_handles(flags).build(cx)", d_dis_handle),
        ],
        vec![
            ApiRow::new("Slider::new / new_range / new_multi", "单滑块 / 双滑块 / 多滑块构造器", "f32 / (f32, f32) / Vec<f32>", "0.0"),
            ApiRow::new("editable / min_count / max_count", "支持轨道点击新增及拖出/Delete删除多手柄", "bool / usize / Option<usize>", "false / 1 / None"),
            ApiRow::new("disabled / disabled_handles", "整体禁用或按索引禁用单个滑块节点", "bool / Vec<bool>", "false"),
            ApiRow::new("on_change_complete / on_multi_change_complete", "释放鼠标或键盘完成调整时触发", "Fn", "-"),
            ApiRow::new("parts / map_part / map_root", "SliderPart (Root/Rail/Track/Tracks/Handle/Tooltip/Marks) 定制", "PartModifiers<SliderPart>", "-"),
        ],
        vec![
            TokenRow::new("railSize / handleSize", "轨道粗细与圆柄直径", "f32", "4.0 / 14.0"),
            TokenRow::new("handleActiveColor / trackBg", "激活描边色 / 轨道已滑过底色", "Color", "#1677FF / #91CAFF"),
        ],
    )
}
