//! Dedicated doc pages for Feedback (11: `alert`, `drawer`, `message`, `modal`, `notification`,
//! `popconfirm`, `progress`, `result`, `skeleton`, `spin`, `watermark`) & Other (3: `affix`,
//! `app`, `config-provider`).

#[path = "feedback_other_part2.rs"]
mod part2;
#[path = "feedback_other_part3.rs"]
mod part3;
#[path = "feedback_other_part4.rs"]
mod part4;
#[path = "feedback_other_part5.rs"]
mod part5;
#[path = "feedback_other_part6.rs"]
mod part6;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
pub(super) struct FeedbackDemoState {
    pub alert_custom_closed: bool,
    pub alert_banner_closed: bool,
    pub drw_size_open: bool,
    pub drw_size_key: String,
    pub drw_load_open: bool,
    pub drw_load_busy: bool,
    pub drw_mask_mode: Option<&'static str>,
    pub drw_end_close_open: bool,
    pub msg_update_step: usize,
    pub mod_async_open: bool,
    pub mod_async_loading: bool,
    pub mod_load_open: bool,
    pub mod_load_busy: bool,
    pub mod_top20_open: bool,
    pub mod_centered_open: bool,
    pub mod_footer_open: bool,
    pub mod_width_open: bool,
    pub mod_method_kind: Option<ModalConfirmKind>,
    pub ntf_update_step: usize,
    pub popc_place: Option<Placement>,
    pub popc_icon_open: bool,
    pub popc_disabled: bool,
    pub popc_cond_open: bool,
    pub popc_cond_direct: bool,
    pub popc_async_open: bool,
    pub popc_async_loading: bool,
    pub prog_dash_gap: f32,
    pub prog_dash_place: ProgressGapPlacement,
    pub skel_round: bool,
    pub skel_active: bool,
    pub skel_el_active: bool,
    pub skel_el_block: bool,
    pub skel_el_size: ComponentSize,
    pub skel_el_btn_shape: SkeletonShape,
    pub skel_el_av_shape: SkeletonShape,
    pub spin_fullscreen: bool,
    pub spin_percent: f32,
    pub wm_rotate: f32,
    pub wm_opacity: f32,
    pub wm_font_size: f32,
    pub wm_gap: f32,
    pub affix_top: f32,
    pub affix_bottom: f32,
    pub affix_target_pinned: bool,
    pub app_modal_open: bool,
    pub cfg_preset: PresetColor,
    pub cfg_dark: bool,
    pub cfg_compact: bool,
    pub cfg_radius: f32,
    pub cfg_size: ComponentSize,
    pub cfg_motion: bool,
    pub cfg_density: DensityProfile,
    pub cfg_zh: bool,
}

impl Default for FeedbackDemoState {
    fn default() -> Self {
        Self {
            alert_custom_closed: false,
            alert_banner_closed: false,
            drw_size_open: false,
            drw_size_key: "default".into(),
            drw_load_open: false,
            drw_load_busy: true,
            drw_mask_mode: None,
            drw_end_close_open: false,
            msg_update_step: 0,
            mod_async_open: false,
            mod_async_loading: false,
            mod_load_open: false,
            mod_load_busy: true,
            mod_top20_open: false,
            mod_centered_open: false,
            mod_footer_open: false,
            mod_width_open: false,
            mod_method_kind: None,
            ntf_update_step: 0,
            popc_place: None,
            popc_icon_open: false,
            popc_disabled: false,
            popc_cond_open: false,
            popc_cond_direct: false,
            popc_async_open: false,
            popc_async_loading: false,
            prog_dash_gap: 75.0,
            prog_dash_place: ProgressGapPlacement::Bottom,
            skel_round: false,
            skel_active: true,
            skel_el_active: true,
            skel_el_block: false,
            skel_el_size: ComponentSize::Middle,
            skel_el_btn_shape: SkeletonShape::Default,
            skel_el_av_shape: SkeletonShape::Circle,
            spin_fullscreen: false,
            spin_percent: 65.0,
            wm_rotate: -22.0,
            wm_opacity: 0.15,
            wm_font_size: 15.0,
            wm_gap: 96.0,
            affix_top: 100.0,
            affix_bottom: 100.0,
            affix_target_pinned: true,
            app_modal_open: false,
            cfg_preset: PresetColor::Purple,
            cfg_dark: false,
            cfg_compact: false,
            cfg_radius: 8.0,
            cfg_size: ComponentSize::Middle,
            cfg_motion: true,
            cfg_density: DensityProfile::Standard,
            cfg_zh: true,
        }
    }
}

pub(super) fn read_demo(cx: &UiCtx) -> FeedbackDemoState {
    read_doc(cx, "state")
}

pub(super) fn mutate_demo(
    st: &mut GalleryState,
    slug: &str,
    f: impl FnOnce(&mut FeedbackDemoState),
) {
    mutate_doc::<FeedbackDemoState>(st, slug, "state", f);
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    match meta.slug {
        "alert" => doc_alert(meta, s, cx),
        "drawer" => doc_drawer(meta, s, cx),
        "message" => doc_message(meta, s, cx),
        "modal" => part2::doc_modal(meta, s, cx),
        "notification" => part2::doc_notification(meta, s, cx),
        "popconfirm" => part2::doc_popconfirm(meta, s, cx),
        "progress" => part3::doc_progress(meta, s, cx),
        "result" => part3::doc_result(meta, s, cx),
        "skeleton" => part3::doc_skeleton(meta, s, cx),
        "spin" => part4::doc_spin(meta, s, cx),
        "watermark" => part4::doc_watermark(meta, s, cx),
        "affix" => part4::doc_affix(meta, s, cx),
        "app" => part4::doc_app(meta, s, cx),
        _ => part4::doc_config_provider(meta, s, cx),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 1. Alert
// ─────────────────────────────────────────────────────────────────────────────

fn doc_alert(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let d = read_demo(cx);
    let (custom_closed, banner_closed) = (d.alert_custom_closed, d.alert_banner_closed);

    let d1 = col()
        .gap(12.0)
        .child(Alert::new("Success Tips").success().show_icon(true).build(cx))
        .child(Alert::new("Informational Notes").info().show_icon(true).build(cx))
        .child(Alert::new("Warning").warning().show_icon(true).build(cx))
        .child(Alert::new("Error").error().show_icon(true).build(cx));

    let d2 = col()
        .gap(12.0)
        .child(Alert::new("Success Text · 无边框 Filled 变体").success().filled().show_icon(true).build(cx))
        .child(Alert::new("Info Text · 无边框 Filled 变体").info().filled().show_icon(true).build(cx))
        .child(Alert::new("Warning Text · 无边框 Filled 变体").warning().filled().show_icon(true).build(cx))
        .child(Alert::new("Error Text · 无边框 Filled 变体").error().filled().show_icon(true).build(cx));

    let d3 = col()
        .gap(12.0)
        .child(Alert::new("Success Tips").success().show_icon(true).description("Detailed description and advice about successful copywriting.").build(cx))
        .child(Alert::new("Informational Notes").info().show_icon(true).description("Additional description and information about copywriting.").build(cx))
        .child(Alert::new("Warning").warning().show_icon(true).description("This is a warning notice about copywriting.").build(cx))
        .child(Alert::new("Error").error().show_icon(true).description("This is an error message about copywriting.").build(cx));

    let d4 = col()
        .gap(12.0)
        .children(s.alert_visible.then(|| {
            Alert::new("Error Description (可关闭警告提示)")
                .key("al-doc-closable")
                .error()
                .show_icon(true)
                .description("带辅助描述时采用 20px 24px 宽内边距与 24px 线性图标，支持文本拖选与右上角关闭。")
                .on_close(|st: &mut GalleryState, _| st.alert_visible = false)
                .build(cx)
        }))
        .children((!s.alert_visible).then(|| {
            Button::new("恢复显示 Alert")
                .key("al-doc-restore")
                .size(ComponentSize::Small)
                .on_press(|st: &mut GalleryState| st.alert_visible = true)
                .build(cx)
        }))
        .children((!custom_closed).then(|| {
            Alert::new("Custom Close Text · 自定义关闭文字")
                .key("al-doc-close-txt")
                .info()
                .show_icon(true)
                .close_text("Close Now")
                .on_close(|st: &mut GalleryState, _| mutate_demo(st, "alert", |d| d.alert_custom_closed = true))
                .build(cx)
        }))
        .children(custom_closed.then(|| {
            Button::new("恢复 Close Now 提示")
                .key("al-doc-restore-txt")
                .size(ComponentSize::Small)
                .on_press(|st: &mut GalleryState| mutate_demo(st, "alert", |d| d.alert_custom_closed = false))
                .build(cx)
        }));

    let d5 = col()
        .gap(12.0)
        .child(Alert::new("Warning text · Banner 默认 Warning 且带图标").banner(true).build(cx))
        .children((!banner_closed).then(|| {
            Alert::new("Closable Warning Banner · 顶部无圆角通栏公告")
                .key("al-doc-banner-cl")
                .banner(true)
                .on_close(|st: &mut GalleryState, _| mutate_demo(st, "alert", |d| d.alert_banner_closed = true))
                .build(cx)
        }))
        .children(banner_closed.then(|| {
            Button::new("恢复 Banner")
                .key("al-doc-banner-restore")
                .size(ComponentSize::Small)
                .on_press(|st: &mut GalleryState| mutate_demo(st, "alert", |d| d.alert_banner_closed = false))
                .build(cx)
        }))
        .child(Alert::new("Warning text without icon").banner(true).show_icon(false).build(cx))
        .child(Alert::new("Error text · 错误通栏公告").error().banner(true).build(cx));

    let d6 = col()
        .gap(12.0)
        .child(
            Alert::new("Success Tips")
                .success()
                .show_icon(true)
                .action(Button::new("UNDO").key("al-doc-undo").text_btn().size(ComponentSize::Small).on_press_tx(|st: &mut GalleryState, tx| st.feedback.message.push_timed(NoticeKind::Info, "已撤销上一步操作", tx)).build(cx))
                .build(cx),
        )
        .child(
            Alert::new("Error Text")
                .error()
                .show_icon(true)
                .description("Error Description Error Description Error Description.")
                .action(Button::new("Detail").key("al-doc-action").danger(true).size(ComponentSize::Small).on_press_tx(|st: &mut GalleryState, tx| st.feedback.message.push_timed(NoticeKind::Error, "已打开错误详情诊断面板", tx)).build(cx))
                .build(cx),
        )
        .child(
            Alert::new("Custom Icon · 自定义前置图标")
                .info()
                .icon(AntIcon::new(&icons::SMILE).size(16.0).color(theme.primary.base).build(cx))
                .action(Button::new("Done").key("al-doc-done").text_btn().size(ComponentSize::Small).on_press_tx(|st: &mut GalleryState, tx| st.feedback.message.push_timed(NoticeKind::Success, "已标记完成", tx)).build(cx))
                .build(cx),
        );

    let mut demos = vec![
        CodeBoxSpec::new("alert-types", "四种样式与图标", "单行模式采用 8px 12px 内边距与 16px 实心图标，严格对应各语义色阶的 step-1 背景与 step-3 描边。", "Alert::new(\"Success Tips\").success().show_icon(true).build(&theme)", d1),
        CodeBoxSpec::new("alert-filled", "无边框 Filled 变体", "Ant Design v6.4 新增 variant=\"filled\"，保留浅色语义背景与圆角但去除外边框。", "Alert::new(\"Info Text\").info().filled().show_icon(true).build(&theme)", d2).ribbon("6.4.0"),
        CodeBoxSpec::new("alert-desc", "含有辅助性文字介绍", "含 description 时切换 20px 24px 宽内边距与 24px 线性轮廓图标，标题升至 16px。", "Alert::new(\"Success Tips\").success().show_icon(true).description(\"Detailed...\").build(&theme)", d3),
        CodeBoxSpec::new("alert-closable", "可关闭的警告提示", "支持默认关闭图标或自定义 close_text，未传 on_close 时自动启用非受控关闭回退。", "Alert::new(\"Error\").error().close_text(\"Close Now\").on_close(...).build(&theme)", d4),
        CodeBoxSpec::new("alert-banner", "顶部公告 Banner", "banner(true) 自动切换无圆角无边框通栏样式，默认 Warning 类型并自动开启图标（可显式 show_icon(false) 关闭）。", "Alert::new(\"Warning text\").banner(true).build(&theme)", d5),
        CodeBoxSpec::new("alert-action", "自定义操作与图标", "通过 action 在右侧放置按钮组，通过 icon 替换默认语义图标。", "Alert::new(\"Error\").error().action(Button::new(\"Detail\").danger(true).build(&theme)).build(&theme)", d6),
    ];
    demos.extend(part5::alert_extra_boxes(cx));

    render_doc_page(
        meta, s, cx, true,
        demos,
        vec![
            ApiRow::new("alert_type / title", "警告语义类型与标题文案", "AlertType (Success | Info | Warning | Error)", "Info (banner: Warning)"),
            ApiRow::new("variant", "样式变体（带边框或无边框填充）", "AlertVariant (Outlined | Filled)", "Outlined"),
            ApiRow::new("description", "警告提示的辅助性文字介绍", "Option<String>", "None"),
            ApiRow::new("show_icon / icon", "是否显示前置图标 / 自定义图标节点", "bool / Option<El>", "false (banner: true)"),
            ApiRow::new("banner", "是否用作顶部无圆角无边框通栏公告", "bool", "false"),
            ApiRow::new("closable / close_text", "是否可关闭（含非受控回退） / 自定义关闭文案", "bool / Option<String>", "false / None"),
            ApiRow::new("action / on_close", "右侧自定义操作区 / 点击关闭回调", "Option<El> / Fn(&mut S, &mut Tx)", "None"),
        ],
        vec![
            TokenRow::new("defaultPadding", "单行警告条内边距", "(f32, f32)", "8px 12px"),
            TokenRow::new("withDescriptionPadding", "含辅助描述时的内边距", "(f32, f32)", "20px 24px"),
            TokenRow::new("withDescriptionIconSize", "含描述时的线性图标尺寸", "f32", "24.0"),
            TokenRow::new("containerBorderRadius", "警告容器圆角", "f32", "borderRadiusLG (8.0)"),
        ],
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// 2. Drawer
// ─────────────────────────────────────────────────────────────────────────────

fn doc_drawer(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let d = read_demo(cx);
    let (size_open, size_key, load_open, load_busy, mask_mode, end_close_open) = (
        d.drw_size_open,
        d.drw_size_key,
        d.drw_load_open,
        d.drw_load_busy,
        d.drw_mask_mode,
        d.drw_end_close_open,
    );
    let sel = theme.primary.base.alpha(0.22);

    let place_key = match s.drawer_placement {
        DrawerPlacement::Right => "Right",
        DrawerPlacement::Left => "Left",
        DrawerPlacement::Top => "Top",
        DrawerPlacement::Bottom => "Bottom",
    };
    let d1 = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            RadioGroup::new(
                "drw-place-rg",
                vec![
                    ChoiceOption::new("Right", "right"),
                    ChoiceOption::new("Left", "left"),
                    ChoiceOption::new("Top", "top"),
                    ChoiceOption::new("Bottom", "bottom"),
                ],
                place_key,
            )
            .option_type(RadioOptionType::Button)
            .on_change(|st: &mut GalleryState, v, _| {
                st.drawer_placement = match v {
                    "Left" => DrawerPlacement::Left,
                    "Top" => DrawerPlacement::Top,
                    "Bottom" => DrawerPlacement::Bottom,
                    _ => DrawerPlacement::Right,
                };
            })
            .build(cx),
        )
        .child(Button::new("Open Drawer 打开抽屉").key("drw-doc-open").primary().on_press(|st: &mut GalleryState| st.drawer_open = true).build(cx));

    let d2 = col()
        .gap(12.0)
        .child(
            RadioGroup::new(
                "drw-size-rg",
                vec![
                    ChoiceOption::new("default", "Default (378px)"),
                    ChoiceOption::new("large", "Large (736px)"),
                    ChoiceOption::new("500", "500px"),
                    ChoiceOption::new("256", "256px"),
                ],
                size_key.clone(),
            )
            .option_type(RadioOptionType::Button)
            .size(ComponentSize::Small)
            .on_change(|st: &mut GalleryState, v, _| mutate_demo(st, "drawer", |d| d.drw_size_key = v.to_owned()))
            .build(cx),
        )
        .child(row().child(Button::new("Open Preset Size Drawer").key("drw-size-open-btn").primary().on_press(|st: &mut GalleryState| mutate_demo(st, "drawer", |d| d.drw_size_open = true)).build(cx)));

    let d3 = row()
        .flex_wrap()
        .gap(10.0)
        .child(Button::new("Dimmed Mask").key("drw-mask-dim").on_press(|st: &mut GalleryState| mutate_demo(st, "drawer", |d| d.drw_mask_mode = Some("dim"))).build(cx))
        .child(Button::new("No Mask 无遮罩").key("drw-mask-none").on_press(|st: &mut GalleryState| mutate_demo(st, "drawer", |d| d.drw_mask_mode = Some("none"))).build(cx))
        .child(Button::new("maskClosable = false").key("drw-mask-locked").on_press(|st: &mut GalleryState| mutate_demo(st, "drawer", |d| d.drw_mask_mode = Some("locked"))).build(cx))
        .child(Button::new("Close Button at End").key("drw-close-end-btn").on_press(|st: &mut GalleryState| mutate_demo(st, "drawer", |d| d.drw_end_close_open = true)).build(cx));

    let d4 = row()
        .gap(10.0)
        .child(
            Button::new("Open Loading Drawer")
                .key("drw-load-open-btn")
                .primary()
                .on_press(|st: &mut GalleryState| mutate_demo(st, "drawer", |d| { d.drw_load_open = true; d.drw_load_busy = true; }))
                .build(cx),
        );

    Drawer::new(
        "drw-doc-panel",
        s.drawer_open,
        "Basic Drawer · 侧滑详情抽屉",
        col()
            .gap(12.0)
            .child(text("Some contents... 支持 Right / Left / Top / Bottom 四方向原生滑入过渡动画。").font(theme.font_base()).color(theme.color_text).selectable(true).selection_color(sel).wrap())
            .child(text("头部为 16px 24px（左侧关闭按钮 + 标题 + 右侧 extra），底部操作栏为 10px 16px，支持 Escape 与遮罩关闭。").font(theme.font_base()).color(theme.color_text_secondary).selectable(true).selection_color(sel).wrap()),
    )
    .placement(s.drawer_placement)
    .focus_return("drw-doc-open")
    .extra(
        row()
            .gap(8.0)
            .child(Button::new("Cancel").key("drw-doc-cancel").size(ComponentSize::Small).on_press(|st: &mut GalleryState| st.drawer_open = false).build(cx))
            .child(Button::new("OK").key("drw-doc-ok").primary().size(ComponentSize::Small).on_press_tx(|st: &mut GalleryState, tx| { st.drawer_open = false; st.feedback.message.push_timed(NoticeKind::Success, "抽屉变更已提交", tx); }).build(cx)),
    )
    .footer(row().w_full().justify_end().gap(8.0).child(text("Footer · 10px 16px").font(theme.font_sm()).color(theme.color_text_tertiary)))
    .on_close(|st: &mut GalleryState, _| st.drawer_open = false)
    .build(cx);

    let preset_px = match size_key.as_str() {
        "large" => DrawerSize::Large.px(),
        "500" => 500.0,
        "256" => 256.0,
        _ => DrawerSize::Default.px(),
    };
    Drawer::new(
        "drw-size-panel",
        size_open,
        format!("Drawer Size ({preset_px:.0}px)"),
        text("预设宽度支持 Default (378px)、Large (736px) 或自定义像素尺寸，窄视口下自动收缩防止溢出。").font(theme.font_base()).color(theme.color_text).wrap(),
    )
    .size(preset_px)
    .focus_return("drw-size-open-btn")
    .extra(Button::new("Close").key("drw-size-close-extra").size(ComponentSize::Small).on_press(|st: &mut GalleryState| mutate_demo(st, "drawer", |d| d.drw_size_open = false)).build(cx))
    .on_close(|st: &mut GalleryState, _| mutate_demo(st, "drawer", |d| d.drw_size_open = false))
    .build(cx);

    if let Some(mode) = mask_mode {
        let (title, show_mask, mask_cl) = match mode {
            "none" => ("No Mask Drawer · 无遮罩模式", false, false),
            "locked" => ("maskClosable = false · 点击遮罩不关闭", true, false),
            _ => ("Dimmed Mask Drawer · 默认遮罩", true, true),
        };
        Drawer::new(
            "drw-mask-panel",
            true,
            title,
            text(if !show_mask {
                "当前未渲染背景遮罩层，按 Escape 或点击关闭按钮退出。"
            } else if !mask_cl {
                "mask_closable(false)：点击遮罩区域不会关闭抽屉，请点击关闭按钮或按 Escape。"
            } else {
                "默认半透明遮罩，支持点击遮罩或按 Escape 关闭。"
            }).font(theme.font_base()).color(theme.color_text).wrap(),
        )
        .mask(show_mask)
        .mask_closable(mask_cl)
        .on_close(|st: &mut GalleryState, _| mutate_demo(st, "drawer", |d| d.drw_mask_mode = None))
        .build(cx);
    }

    Drawer::new(
        "drw-end-close-panel",
        end_close_open,
        "Drawer Closable Placement (End)",
        text("Look at the top-right corner — 关闭按钮位于标题栏最右侧 (DrawerClosePlacement::End)。").font(theme.font_base()).color(theme.color_text).wrap(),
    )
    .close_placement(DrawerClosePlacement::End)
    .focus_return("drw-close-end-btn")
    .on_close(|st: &mut GalleryState, _| mutate_demo(st, "drawer", |d| d.drw_end_close_open = false))
    .build(cx);

    Drawer::new(
        "drw-load-panel",
        load_open,
        "Loading Drawer",
        col()
            .gap(12.0)
            .child(Button::new("Reload Skeleton").key("drw-load-reload").primary().size(ComponentSize::Small).on_press(|st: &mut GalleryState| mutate_demo(st, "drawer", |d| d.drw_load_busy = true)).build(cx))
            .child(text("数据已加载完成：Some contents...").font(theme.font_base()).color(theme.color_text).wrap()),
    )
    .loading(load_busy)
    .extra(Button::new(if load_busy { "Finish Loading" } else { "Show Skeleton" }).key("drw-load-toggle").size(ComponentSize::Small).on_press(|st: &mut GalleryState| mutate_demo(st, "drawer", |d| d.drw_load_busy = !d.drw_load_busy)).build(cx))
    .focus_return("drw-load-open-btn")
    .on_close(|st: &mut GalleryState, _| mutate_demo(st, "drawer", |d| d.drw_load_open = false))
    .build(cx);

    let mut drw_demos = vec![
        CodeBoxSpec::new("drw-placement", "基础抽屉、自定义方位与 Extra/Footer", "选择四方向停靠方位并打开抽屉，支持头部 extra 操作区、底部 footer 分割线、Escape 与焦点归还。", "Drawer::new(\"drw\", s.open, \"Basic Drawer\", body)\n    .placement(DrawerPlacement::Right)\n    .extra(actions).footer(footer)\n    .on_close(|st, _| st.open = false)\n    .build(&theme, &mut layer);", d1),
        CodeBoxSpec::new("drw-size", "预设宽度 (Default / Large)", "提供 DrawerSize::Default (378px)、DrawerSize::Large (736px) 及任意自定义宽度。", "Drawer::new(\"drw\", open, \"Large Drawer\", body)\n    .preset_size(DrawerSize::Large)\n    .build(&theme, &mut layer);", d2),
        CodeBoxSpec::new("drw-mask", "遮罩控制与关闭按钮位置", "支持 mask(false) 无遮罩、mask_closable(false) 禁止点击蒙层关闭，以及 v5.28 关闭按钮置于右侧 End。", "Drawer::new(\"drw\", open, \"Title\", body)\n    .mask(true).mask_closable(false)\n    .close_placement(DrawerClosePlacement::End)\n    .build(&theme, &mut layer);", d3),
        CodeBoxSpec::new("drw-loading", "加载中状态 (Skeleton)", "Ant Design v5.18+ 内置 Skeleton 骨架屏占位，点击右上角按钮可实时切换加载完成内容。", "Drawer::new(\"drw\", open, \"Loading Drawer\", body)\n    .loading(s.loading)\n    .build(&theme, &mut layer);", d4).ribbon("5.18.0"),
    ];
    drw_demos.extend(part5::drawer_extra_boxes(cx));

    render_doc_page(
        meta, s, cx, true,
        drw_demos,
        vec![
            ApiRow::new("placement", "抽屉滑出方向与对应滑动过渡", "DrawerPlacement (Right | Left | Top | Bottom)", "Right"),
            ApiRow::new("size / preset_size", "抽屉像素尺寸或 Default(378) / Large(736)", "f32 / DrawerSize", "378.0"),
            ApiRow::new("extra / footer", "抽屉右上角操作区 / 底部固定区", "Option<El>", "None"),
            ApiRow::new("closable / close_placement", "是否显示关闭按钮 / 左侧 Start 或右侧 End", "bool / DrawerClosePlacement", "true / Start"),
            ApiRow::new("mask / mask_closable", "是否展示半透明遮罩 / 点击遮罩是否关闭", "bool / bool", "true / true"),
            ApiRow::new("loading / keyboard", "显示内置 Skeleton 骨架屏 / 支持 Escape 关闭", "bool / bool", "false / true"),
            ApiRow::new("focus_return", "关闭后归还焦点的触发器 key", "Option<String>", "None"),
        ],
        vec![
            TokenRow::new("footerPaddingBlock", "抽屉底部区垂直内边距", "f32", "10.0"),
            TokenRow::new("footerPaddingInline", "抽屉底部区水平内边距", "f32", "16.0"),
            TokenRow::new("colorSplit", "头尾 1px 分割线颜色", "Color", "colorSplit"),
            TokenRow::new("zIndexPopup", "抽屉浮层层级", "i32", "1000"),
        ],
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// 3. Message
// ─────────────────────────────────────────────────────────────────────────────

fn doc_message(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let d1 = row()
        .flex_wrap()
        .gap(10.0)
        .child(Button::new("Success").key("msg-btn-ok").primary().on_press_tx(|st: &mut GalleryState, tx| st.feedback.message.push_timed(NoticeKind::Success, "This is a success message", tx)).build(cx))
        .child(Button::new("Info").key("msg-btn-info").on_press_tx(|st: &mut GalleryState, tx| st.feedback.message.push_timed(NoticeKind::Info, "This is an info prompt", tx)).build(cx))
        .child(Button::new("Warning").key("msg-btn-warn").on_press_tx(|st: &mut GalleryState, tx| st.feedback.message.push_timed(NoticeKind::Warning, "This is a warning message", tx)).build(cx))
        .child(Button::new("Error").key("msg-btn-err").danger(true).on_press_tx(|st: &mut GalleryState, tx| st.feedback.message.push_timed(NoticeKind::Error, "This is an error message", tx)).build(cx))
        .child(Button::new("Loading 加载中").key("msg-btn-load").on_press_tx(|st: &mut GalleryState, tx| st.feedback.message.push_timed_with_duration(NoticeKind::Loading, "Action in progress..", 2.5, tx)).build(cx));

    let d2 = row()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new("10s Duration")
                .key("msg-btn-10s")
                .on_press_tx(|st: &mut GalleryState, tx| {
                    st.feedback.message.push_timed_with_duration(NoticeKind::Success, "This message will disappear in 10 seconds (点击可立即关闭)", 10.0, tx);
                })
                .build(cx),
        )
        .child(
            Button::new("Persistent (duration = 0)")
                .key("msg-btn-persist")
                .on_press_tx(|st: &mut GalleryState, tx| {
                    st.feedback.message.push_timed_with_duration(NoticeKind::Info, "duration = 0 不自动关闭，点击此胶囊或销毁按钮关闭", 0.0, tx);
                })
                .build(cx),
        )
        .child(
            Button::new("Update Keyed Message")
                .key("msg-btn-update")
                .primary()
                .on_press_tx(|st: &mut GalleryState, tx| {
                    let mut step = 0;
                    mutate_demo(st, "message", |d| { d.msg_update_step = (d.msg_update_step + 1) % 2; step = d.msg_update_step; });
                    if step == 1 {
                        st.feedback.message.push_or_update("updatable", NoticeKind::Loading, "Loading...", 0.0, tx);
                    } else {
                        st.feedback.message.push_or_update("updatable", NoticeKind::Success, "Loaded! 同 key 原地更新成功", 3.0, tx);
                    }
                })
                .build(cx),
        )
        .child(Button::new("Destroy All").key("msg-btn-clear").danger(true).on_press(|st: &mut GalleryState| st.feedback.message.destroy_all()).build(cx));

    let mut msg_demos = vec![
        CodeBoxSpec::new("msg-types", "四种反馈类型与 Loading 加载态", "点击按钮从顶部滑入 9px 12px 悬浮胶囊（16px 实心图标或 GPU 旋转 Loading 图标），3.0s 自动过期或点击立即关闭。", "st.feedback.message.push_timed(NoticeKind::Success, \"This is a success message\", tx);\nst.feedback.message.push_timed_with_duration(NoticeKind::Loading, \"Action in progress..\", 2.5, tx);", d1),
        CodeBoxSpec::new("msg-duration", "自定义延时、原地更新与全部销毁", "支持自定义 duration（0s 永不自动关闭）、push_or_update 按 key 原地更新消息状态与内容，以及 destroy_all 清空队列。", "st.feedback.message.push_or_update(\"updatable\", NoticeKind::Loading, \"Loading...\", 0.0, tx);\nst.feedback.message.push_or_update(\"updatable\", NoticeKind::Success, \"Loaded!\", 3.0, tx);", d2),
    ];
    msg_demos.extend(part5::message_extra_boxes(cx));

    render_doc_page(
        meta, s, cx, true,
        msg_demos,
        vec![
            ApiRow::new("MessageState::push_timed", "压入定时全局提示（默认 3.0s 自动过期）", "(&mut self, NoticeKind, impl Into<String>, &mut Tx)", "3.0s"),
            ApiRow::new("push_timed_with_duration", "自定义自动关闭秒数（0.0 表示不自动关闭）", "(NoticeKind, content, f64, &mut Tx)", "-"),
            ApiRow::new("push_or_update", "按唯一 key 插入或原地更新现有提示", "(key, NoticeKind, content, f64, &mut Tx)", "-"),
            ApiRow::new("NoticeKind", "提示类型（含 GPU 旋转 Loading）", "Success | Info | Warning | Error | Loading", "-"),
            ApiRow::new("set_max_count / destroy_all", "限制最大并发数 / 销毁全部提示", "usize / (&mut self)", "5"),
        ],
        vec![
            TokenRow::new("contentBg", "全局提示胶囊背景色", "Color", "colorBgElevated"),
            TokenRow::new("contentPadding", "提示胶囊内边距", "(f32, f32)", "9px 12px"),
            TokenRow::new("DEFAULT_DURATION_SECS", "默认自动关闭时长", "f64", "3.0"),
            TokenRow::new("zIndexPopup", "全局提示浮层层级", "i32", "1010"),
        ],
    )
}
