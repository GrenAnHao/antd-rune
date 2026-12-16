//! Dedicated 1:1 Official Ant Design v6.7.3 `FloatButton 悬浮按钮` documentation page.

use antd_rune::general::{
    FloatButton, FloatButtonGroup, FloatButtonPart, FloatButtonPlacement, FloatButtonShape,
    FloatButtonType, FloatGroupTrigger,
};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct FloatDocState {
    controlled_open: bool,
    backtop_scroll: f32,
    progress_ratio: f32,
}

impl Default for FloatDocState {
    fn default() -> Self {
        Self {
            controlled_open: true,
            backtop_scroll: 480.0,
            progress_ratio: 0.62,
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_float_button(meta, s, cx)
}

pub fn doc_float_button(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: FloatDocState = read_doc(cx, "state");

    // 1. Basic, Type, Shape, Content, Tooltip, Badge (`demo/{basic,type,shape,content,tooltip,badge}.tsx`)
    let d_variants = row()
        .gap(20.0)
        .flex_wrap()
        .center_y()
        .child(FloatButton::new().key("fb-doc-basic").build(cx))
        .child(
            FloatButton::new()
                .key("fb-doc-pri")
                .primary()
                .icon(&icons::QUESTION_CIRCLE)
                .build(cx),
        )
        .child(
            FloatButton::new()
                .key("fb-doc-sq")
                .shape(FloatButtonShape::Square)
                .icon(&icons::COMMENT)
                .build(cx),
        )
        .child(
            FloatButton::new()
                .key("fb-doc-content")
                .shape(FloatButtonShape::Square)
                .content("HELP")
                .icon(&icons::FILE_TEXT)
                .build(cx),
        )
        .child(
            FloatButton::new()
                .key("fb-doc-tip")
                .tooltip("Documents")
                .icon(&icons::FILE_TEXT)
                .build(cx),
        )
        .child(
            FloatButton::new()
                .key("fb-doc-bdot")
                .badge_dot(true)
                .build(cx),
        )
        .child(
            FloatButton::new()
                .key("fb-doc-bcnt")
                .badge(123)
                .badge_overflow(999)
                .badge_color(theme.primary.base)
                .build(cx),
        );

    // 2. Group Menu & Controlled & Placement (`demo/{group,group-menu,controlled,placement}.tsx`)
    let d_groups = col()
        .gap(16.0)
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(
                    Switch::new("fb-doc-ctrl-sw", st.controlled_open)
                        .on_change(|gs: &mut GalleryState| {
                            mutate_doc::<FloatDocState>(gs, "float-button", "state", |d| {
                                d.controlled_open = !d.controlled_open;
                            });
                        })
                        .build(cx),
                )
                .child(text("Controlled open").font(theme.font_base()).color(theme.color_text)),
        )
        .child(
            row()
                .gap(32.0)
                .flex_wrap()
                .items_end()
                .child(
                    FloatButtonGroup::new("fb-doc-grp-ctrl")
                        .open(st.controlled_open)
                        .button_type(FloatButtonType::Default)
                        .trigger_icon(&icons::CUSTOMER_SERVICE)
                        .item(FloatButton::new().key("fbc-1").build(cx))
                        .item(FloatButton::new().key("fbc-2").icon(&icons::COMMENT).build(cx))
                        .build(cx),
                )
                .child(
                    FloatButtonGroup::new("fb-doc-grp-hover")
                        .trigger(FloatGroupTrigger::Hover)
                        .button_type(FloatButtonType::Primary)
                        .placement(FloatButtonPlacement::Right)
                        .trigger_icon(&icons::CUSTOMER_SERVICE)
                        .item(FloatButton::new().key("fbh-1").build(cx))
                        .item(FloatButton::new().key("fbh-2").icon(&icons::COMMENT).build(cx))
                        .build(cx),
                )
                .child(
                    FloatButtonGroup::new("fb-doc-grp-static")
                        .static_group(true)
                        .shape(FloatButtonShape::Square)
                        .item(FloatButton::new().key("fbs-1").flat(true).build(cx))
                        .item(FloatButton::new().key("fbs-2").flat(true).icon(&icons::SYNC).build(cx))
                        .build(cx),
                ),
        );

    // 3. Draggable (`demo/draggable.tsx`)
    let d_drag = row()
        .w_full()
        .h(120.0)
        .px(24.0)
        .center_y()
        .gap(16.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_fill_quaternary)
        .child(
            FloatButton::new()
                .key("fb-doc-drag")
                .primary()
                .draggable(true)
                .icon(&icons::CUSTOMER_SERVICE)
                .parts(PartModifiers::<FloatButtonPart>::default())
                .build(cx),
        )
        .child(
            text("Drag button freely inside canvas (press Escape mid-drag to roll back 1:1)")
                .grow(1.0)
                .min_w(0.0)
                .font(theme.font_base())
                .color(theme.color_text_secondary)
                .wrap(),
        );

    // 4. Progress Ring & BackTop visibilityHeight (`demo/progress-ring.tsx`, `demo/back-top.tsx`)
    let d_progress = col()
        .gap(12.0)
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(text("Scroll ratio:").font(theme.font_base()).color(theme.color_text))
                .child(
                    Slider::new("fb-doc-prog-sl", st.progress_ratio)
                        .min(0.0)
                        .max(1.0)
                        .width(220.0)
                        .on_change(|gs: &mut GalleryState, val, _| {
                            mutate_doc::<FloatDocState>(gs, "float-button", "state", |d| {
                                d.progress_ratio = val;
                                d.backtop_scroll = val * 1000.0;
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            row()
                .gap(24.0)
                .center_y()
                .child(
                    FloatButton::back_top()
                        .key("fb-doc-bt-circle")
                        .shape(FloatButtonShape::Circle)
                        .progress(st.progress_ratio)
                        .build(cx),
                )
                .child(
                    FloatButton::back_top()
                        .key("fb-doc-bt-sq")
                        .shape(FloatButtonShape::Square)
                        .progress(st.progress_ratio)
                        .build(cx),
                )
                .child(
                    FloatButton::back_top()
                        .key("fb-doc-bt-thresh")
                        .visibility_height(400.0)
                        .scroll_offset(st.backtop_scroll)
                        .build(cx),
                ),
        );

    let d_basic = FloatButton::new().key("fb-doc-basic-solo").build(cx);

    let d_badge_solo = row()
        .gap(24.0)
        .items_end()
        .child(FloatButton::new().key("fb-doc-bs1").badge_dot(true).build(cx))
        .child(
            FloatButtonGroup::new("fb-doc-bs-g1")
                .static_group(true)
                .shape(FloatButtonShape::Circle)
                .item(
                    FloatButton::new()
                        .key("fb-doc-bs2-blue")
                        .tooltip("custom badge color")
                        .badge(5)
                        .badge_color(theme.primary.base)
                        .build(cx),
                )
                .item(FloatButton::new().key("fb-doc-bs2").badge(5).build(cx))
                .build(cx),
        )
        .child(
            FloatButtonGroup::new("fb-doc-bs-g2")
                .static_group(true)
                .shape(FloatButtonShape::Circle)
                .item(
                    FloatButton::new()
                        .key("fb-doc-bs3-q")
                        .badge(12)
                        .icon(&icons::QUESTION_CIRCLE)
                        .build(cx),
                )
                .item(
                    FloatButton::new()
                        .key("fb-doc-bs3")
                        .badge(123)
                        .badge_overflow(999)
                        .build(cx),
                )
                .item(FloatButton::back_top().key("fb-doc-bs-bt").build(cx))
                .build(cx),
        );

    let d_placement = row()
        .gap(28.0)
        .flex_wrap()
        .center_y()
        .child(
            FloatButtonGroup::new("fb-doc-plc-top")
                .placement(FloatButtonPlacement::Top)
                .button_type(FloatButtonType::Default)
                .trigger_icon(&icons::UP)
                .item(FloatButton::new().key("fbp-t1").build(cx))
                .item(FloatButton::new().key("fbp-t2").icon(&icons::COMMENT).build(cx))
                .build(cx),
        )
        .child(
            FloatButtonGroup::new("fb-doc-plc-right")
                .placement(FloatButtonPlacement::Right)
                .button_type(FloatButtonType::Default)
                .trigger_icon(&icons::RIGHT)
                .item(FloatButton::new().key("fbp-r1").build(cx))
                .item(FloatButton::new().key("fbp-r2").icon(&icons::COMMENT).build(cx))
                .build(cx),
        )
        .child(
            FloatButtonGroup::new("fb-doc-plc-bottom")
                .placement(FloatButtonPlacement::Bottom)
                .button_type(FloatButtonType::Default)
                .trigger_icon(&icons::DOWN)
                .item(FloatButton::new().key("fbp-b1").build(cx))
                .item(FloatButton::new().key("fbp-b2").icon(&icons::COMMENT).build(cx))
                .build(cx),
        )
        .child(
            FloatButtonGroup::new("fb-doc-plc-left")
                .placement(FloatButtonPlacement::Left)
                .button_type(FloatButtonType::Default)
                .trigger_icon(&icons::LEFT)
                .item(FloatButton::new().key("fbp-l1").build(cx))
                .item(FloatButton::new().key("fbp-l2").icon(&icons::COMMENT).build(cx))
                .build(cx),
        );

    let d_backtop_solo = row()
        .gap(16.0)
        .center_y()
        .child(FloatButton::back_top().key("fb-doc-bt-solo").visibility_height(400.0).scroll_offset(500.0).build(cx))
        .child(text("scroll >= 400px displays BackTop").font(theme.font_sm()).color(theme.color_text_secondary));

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("fb-basic", "基本 (basic)", "最简单的悬浮按钮。", "FloatButton::new().build(cx)", d_basic),
            CodeBoxSpec::new("fb-variants", "类型、形状、描述与气泡提示 (type / shape / content / tooltip)", "覆盖 Default/Primary、Circle/Square、图文描述与 Tooltip。", "FloatButton::new().primary().shape(FloatButtonShape::Square).build(cx)", d_variants),
            CodeBoxSpec::new("fb-badge", "徽标数 (badge)", "右上角附带红点或数字计数徽标的悬浮按钮。", "FloatButton::new().badge(999).badge_overflow(99).build(cx)", d_badge_solo),
            CodeBoxSpec::new("fb-group", "菜单组合与受控展开 (group & controlled)", "支持 Click/Hover 激活与受控展开按钮组。", "FloatButtonGroup::new(\"g\").open(open).build(cx)", d_groups),
            CodeBoxSpec::new("fb-placement", "弹出方向 (placement)", "支持 Top / Right / Bottom / Left 四向菜单展开。", "FloatButtonGroup::new(\"g\").placement(FloatButtonPlacement::Right).build(cx)", d_placement),
            CodeBoxSpec::new("fb-draggable", "可拖拽定位与 Escape 取消回滚 (draggable)", "通过 1:1 Drag 追踪偏移，拖拽途中按 Escape 无漂移恢复原始坐标。", "FloatButton::new().draggable(true).build(cx)", d_drag),
            CodeBoxSpec::new("fb-backtop", "回到顶部 (back-top)", "当页面滚动超出 visibility_height 阈值后显示回到顶部悬浮按钮。", "FloatButton::back_top().visibility_height(400.0).scroll_offset(y).build(cx)", d_backtop_solo),
            CodeBoxSpec::new("fb-progress", "回到顶部进度环 (progress-ring)", "Circle 采用 WGSL 抗锯齿圆环进度条，随滚动比例平滑更新。", "FloatButton::back_top().progress(ratio).build(cx)", d_progress),
        ],
        vec![
            ApiRow::new("button_type / shape / content", "按钮主次色调、圆形/方形与文字描述", "FloatButtonType / FloatButtonShape / String", "Default / Circle / None"),
            ApiRow::new("draggable", "1:1 拖拽自由移动并支持 Escape 回滚", "bool", "false"),
            ApiRow::new("progress / visibility_height", "进度环比例（0..1）与 BackTop 滚动显示阈值", "f32 / f32", "None / None"),
            ApiRow::new("FloatButtonGroup::trigger / placement", "菜单组合触发方式与四方向平滑展开", "FloatGroupTrigger / FloatButtonPlacement", "Click / Top"),
            ApiRow::new("parts", "语义化结构样式覆盖", "PartModifiers<FloatButtonPart>", "Default"),
        ],
        vec![
            TokenRow::new("floatButtonSize", "悬浮按钮标准宽高", "f32", "40.0"),
        ],
    )
}
