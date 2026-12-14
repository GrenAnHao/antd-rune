//! Dedicated doc pages for Data Display Part A (`avatar`, `badge`, `calendar`, `card`, `carousel`,
//! `collapse`, `descriptions`, `empty`, `image`, `list`, `listy`).

#[path = "display_a_cards.rs"]
mod display_a_cards;
#[path = "display_a_media.rs"]
mod display_a_media;

use std::cell::RefCell;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Color, El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

#[derive(Clone, Debug)]
struct DisplayADemoState {
    avatar_user_idx: usize,
    avatar_gap: f32,
    avatar_group_extra: usize,
    badge_standalone_show: bool,
    cal_mode: CalendarMode,
}

impl Default for DisplayADemoState {
    fn default() -> Self {
        Self {
            avatar_user_idx: 0,
            avatar_gap: 4.0,
            avatar_group_extra: 0,
            badge_standalone_show: true,
            cal_mode: CalendarMode::Month,
        }
    }
}

thread_local! {
    static DISPLAY_A_STATE: RefCell<DisplayADemoState> = RefCell::new(DisplayADemoState::default());
}

fn read_a() -> DisplayADemoState {
    DISPLAY_A_STATE.with(|s| s.borrow().clone())
}

fn mutate_a(f: impl FnOnce(&mut DisplayADemoState)) {
    DISPLAY_A_STATE.with(|s| f(&mut s.borrow_mut()));
}

pub fn render(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    match meta.slug {
        "avatar" => doc_avatar(meta, s, theme),
        "badge" => doc_badge(meta, s, theme),
        "calendar" => doc_calendar(meta, s, theme),
        "card" => display_a_cards::doc_card(meta, s, theme),
        "carousel" => display_a_cards::doc_carousel(meta, s, theme),
        "collapse" => display_a_cards::doc_collapse(meta, s, theme),
        "descriptions" => display_a_cards::doc_descriptions(meta, s, theme),
        "empty" => display_a_media::doc_empty(meta, s, theme),
        "image" => display_a_media::doc_image(meta, s, theme, layer),
        "list" => display_a_media::doc_list(meta, s, theme),
        _ => display_a_media::doc_listy(meta, s, theme),
    }
}

fn doc_avatar(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let st = read_a();
    const USERS: [(&str, u32); 4] = [
        ("U", 0xF56A00),
        ("Lucy", 0x7265E6),
        ("Tom", 0xFFBF00),
        ("Edward", 0x00A2AE),
    ];
    let (u_name, u_hex) = USERS[st.avatar_user_idx % USERS.len()];

    let d_basic = col()
        .gap(14.0)
        .child(
            row()
                .flex_wrap()
                .gap(14.0)
                .center_y()
                .child(Avatar::icon(&icons::USER).size(AvatarSize::Custom(64.0)).build(theme))
                .child(Avatar::icon(&icons::USER).size(AvatarSize::Large).build(theme))
                .child(Avatar::icon(&icons::USER).size(AvatarSize::Default).build(theme))
                .child(Avatar::icon(&icons::USER).size(AvatarSize::Small).build(theme)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(14.0)
                .center_y()
                .child(Avatar::icon(&icons::USER).shape(AvatarShape::Square).size(AvatarSize::Custom(64.0)).build(theme))
                .child(Avatar::icon(&icons::USER).shape(AvatarShape::Square).size(AvatarSize::Large).build(theme))
                .child(Avatar::icon(&icons::USER).shape(AvatarShape::Square).size(AvatarSize::Default).build(theme))
                .child(Avatar::icon(&icons::USER).shape(AvatarShape::Square).size(AvatarSize::Small).build(theme)),
        );

    let d_type = col()
        .gap(14.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(Avatar::icon(&icons::USER).build(theme))
                .child(Avatar::text("U").build(theme))
                .child(Avatar::text("USER").build(theme))
                .child(Avatar::text("U").bg(hex(0xFDE3CF)).fg(hex(0xF56A00)).build(theme))
                .child(Avatar::icon(&icons::USER).bg(hex(0x87D068)).build(theme)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    Avatar::text(u_name)
                        .size(AvatarSize::Large)
                        .gap(st.avatar_gap)
                        .bg(hex(u_hex))
                        .build(theme),
                )
                .child(
                    Button::new("ChangeUser")
                        .key("av-chg-user")
                        .size(ComponentSize::Small)
                        .on_press(|_: &mut GalleryState| mutate_a(|d| d.avatar_user_idx = (d.avatar_user_idx + 1) % 4))
                        .build(theme),
                )
                .child(
                    Button::new(format!("ChangeGap ({}px)", st.avatar_gap as i32))
                        .key("av-chg-gap")
                        .size(ComponentSize::Small)
                        .on_press(|_: &mut GalleryState| {
                            mutate_a(|d| d.avatar_gap = if d.avatar_gap <= 1.0 { 4.0 } else { d.avatar_gap - 1.0 });
                        })
                        .build(theme),
                ),
        );

    let d_badge = row()
        .flex_wrap()
        .gap(24.0)
        .center_y()
        .child(Badge::count(1, Avatar::icon(&icons::USER).shape(AvatarShape::Square).build(theme)).build(theme))
        .child(Badge::dot(Avatar::icon(&icons::USER).shape(AvatarShape::Square).build(theme)).build(theme))
        .child(
            Badge::count(s.badge_count, Avatar::text("AD").bg(theme.primary.base).build(theme))
                .show_zero(true)
                .build(theme),
        );

    let mut members = vec![
        Avatar::text("A").bg(PresetColor::Blue.seed()),
        Avatar::text("K").bg(PresetColor::Purple.seed()),
        Avatar::text("C").bg(PresetColor::Green.seed()),
        Avatar::text("Z").bg(PresetColor::Orange.seed()),
        Avatar::text("R").bg(PresetColor::Pink.seed()),
    ];
    for extra_i in 0..st.avatar_group_extra {
        members.push(Avatar::text(format!("M{}", extra_i + 1)).bg(PresetColor::Cyan.seed()));
    }
    let d_group = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(AvatarGroup::new(members).max_count(3).build(theme))
                .child(
                    Button::new("+ 成员")
                        .key("av-grp-add")
                        .size(ComponentSize::Small)
                        .on_press(|_: &mut GalleryState| mutate_a(|d| d.avatar_group_extra = (d.avatar_group_extra + 1) % 5))
                        .build(theme),
                ),
        )
        .child(
            AvatarGroup::new(vec![
                Avatar::icon(&icons::USER).bg(theme.primary.base),
                Avatar::text("U").bg(PresetColor::Volcano.seed()),
                Avatar::icon(&icons::TEAM).bg(theme.success.base),
                Avatar::text("D").bg(PresetColor::Geekblue.seed()),
            ])
            .size(AvatarSize::Large)
            .shape(AvatarShape::Square)
            .max_count(3)
            .max_colors(hex(0xFDE3CF), hex(0xF56A00))
            .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("av-basic", "基本尺寸与形状 (Circle / Square)", "头像有大、中、小三种尺寸与自定义像素，支持圆形和方形两种形状。", "Avatar::icon(&icons::USER).size(AvatarSize::Custom(64.0)).shape(AvatarShape::Square).build(&theme)", d_basic),
            CodeBoxSpec::new("av-type", "类型与自动调整字符大小", "支持图标与字符，可自定义配色并通过 .gap(px) 控制字符距边界间距，点击按钮实时切换。", "Avatar::text(\"Lucy\").gap(4.0).bg(hex(0x7265E6)).build(&theme)", d_type),
            CodeBoxSpec::new("av-badge", "带徽标的头像", "通常用于消息提示，将 Avatar 作为 Badge::count 或 Badge::dot 的子节点即可。", "Badge::count(1, Avatar::icon(&icons::USER).shape(AvatarShape::Square).build(&theme)).build(&theme)", d_badge),
            CodeBoxSpec::new("av-group", "Avatar.Group 叠放头像组", "头像间采用 -8px 负边距叠放与 1.5px 描边环，设置 max_count 自动收敛为 +N，支持统一 shape 与尺寸。", "AvatarGroup::new(avatars).size(AvatarSize::Large).shape(AvatarShape::Square).max_count(3).build(&theme)", d_group),
        ],
        vec![
            ApiRow::new("shape", "指定头像形状", "AvatarShape (Circle | Square)", "Circle"),
            ApiRow::new("size", "设置头像大小（24 / 32 / 40 / Custom）", "AvatarSize", "Default (32px)"),
            ApiRow::new("gap", "字符类型距离左右两侧边界单位像素", "f32", "4.0"),
            ApiRow::new("bg / fg", "自定义头像背景色与前景文字/图标色", "Color", "colorTextQuaternary / #FFF"),
            ApiRow::new("AvatarGroup::max_count / shape", "头像组最多显示个数与统一形状", "Option<usize> / AvatarShape", "None / Circle"),
        ],
        vec![
            TokenRow::new("containerSize / LG / SM", "标准 / 大号 / 小号头像尺寸", "f32", "32.0 / 40.0 / 24.0"),
            TokenRow::new("iconFontSize / LG / SM", "图标默认 / 大号 / 小号字号", "f32", "18.0 / 24.0 / 14.0"),
            TokenRow::new("groupOverlapping", "AvatarGroup 负边距重叠像素", "f32", "-8.0"),
            TokenRow::new("groupBorderColor", "头像组描边环颜色", "Color", "colorBgContainer"),
        ],
    )
}

fn labeled_switch(sw: El, label: &str, theme: &AntTheme) -> El {
    row()
        .gap(6.0)
        .center_y()
        .child(sw)
        .child(text(label).font(theme.font_sm()).color(theme.color_text_secondary))
}

fn doc_badge(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let st = read_a();

    let d_basic = col()
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(24.0)
                .center_y()
                .child(Badge::count(5, Avatar::icon(&icons::BELL).shape(AvatarShape::Square).size(AvatarSize::Large).build(theme)).build(theme))
                .child(Badge::count(0, Avatar::icon(&icons::MAIL).shape(AvatarShape::Square).size(AvatarSize::Large).build(theme)).show_zero(true).build(theme))
                .child(Badge::count(10, Avatar::text("OFF").shape(AvatarShape::Square).size(AvatarSize::Large).build(theme)).offset(6.0, 6.0).build(theme)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(labeled_switch(
                    Switch::new("bdg-standalone-sw", st.badge_standalone_show)
                        .label("独立使用")
                        .on_change(|_: &mut GalleryState| mutate_a(|d| d.badge_standalone_show = !d.badge_standalone_show))
                        .build(theme),
                    "独立显示",
                    theme,
                ))
                .child(Badge::standalone(if st.badge_standalone_show { 11 } else { 0 }).show_zero(true).color(hex(0xFAAD14)).build(theme))
                .child(Badge::standalone(if st.badge_standalone_show { 25 } else { 0 }).build(theme))
                .child(Badge::standalone(if st.badge_standalone_show { 109 } else { 0 }).overflow_count(999).color(hex(0x52C41A)).build(theme)),
        );

    let d_overflow = col()
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(24.0)
                .center_y()
                .child(Badge::count(99, Avatar::text("99").shape(AvatarShape::Square).size(AvatarSize::Large).build(theme)).build(theme))
                .child(Badge::count(100, Avatar::text("99+").shape(AvatarShape::Square).size(AvatarSize::Large).build(theme)).build(theme))
                .child(Badge::count(99, Avatar::text("10+").shape(AvatarShape::Square).size(AvatarSize::Large).build(theme)).overflow_count(10).build(theme))
                .child(Badge::count(1000, Avatar::text("999+").shape(AvatarShape::Square).size(AvatarSize::Large).build(theme)).overflow_count(999).build(theme)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(24.0)
                .center_y()
                .child(Badge::count(5, Avatar::text("MD").shape(AvatarShape::Square).size(AvatarSize::Large).build(theme)).size(BadgeSize::Default).build(theme))
                .child(Badge::count(5, Avatar::text("SM").shape(AvatarShape::Square).size(AvatarSize::Large).build(theme)).size(BadgeSize::Small).build(theme)),
        );

    let d_dynamic = col()
        .gap(16.0)
        .child(
            row()
                .gap(24.0)
                .center_y()
                .child(Badge::count(s.badge_count, Avatar::icon(&icons::BELL).shape(AvatarShape::Square).size(AvatarSize::Large).build(theme)).show_zero(true).build(theme))
                .child(if s.badge_dot_on {
                    Badge::dot(Avatar::icon(&icons::MAIL).shape(AvatarShape::Square).size(AvatarSize::Large).build(theme)).build(theme)
                } else {
                    Avatar::icon(&icons::MAIL).shape(AvatarShape::Square).size(AvatarSize::Large).build(theme)
                }),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    ButtonGroup::new()
                        .child(Button::icon_only(&icons::MINUS).key("bdg-dec").on_press(|st: &mut GalleryState| st.badge_count = st.badge_count.saturating_sub(1)).build(theme))
                        .child(Button::icon_only(&icons::PLUS).key("bdg-inc").on_press(|st: &mut GalleryState| st.badge_count += 1).build(theme))
                        .child(Button::new("Reset").key("bdg-rst").on_press(|st: &mut GalleryState| st.badge_count = 5).build(theme))
                        .build(theme),
                )
                .child(labeled_switch(
                    Switch::new("bdg-dot-sw", s.badge_dot_on).label("切换红点").on_change(|st: &mut GalleryState| st.badge_dot_on = !st.badge_dot_on).build(theme),
                    "小红点",
                    theme,
                )),
        );

    let d_status = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(14.0)
                .child(Badge::status(BadgeStatus::Success, "Success").build(theme))
                .child(Badge::status(BadgeStatus::Processing, "Processing").build(theme))
                .child(Badge::status(BadgeStatus::Default, "Default").build(theme))
                .child(Badge::status(BadgeStatus::Warning, "Warning").build(theme))
                .child(Badge::status(BadgeStatus::Error, "Error").build(theme)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .child(Badge::preset_status(PresetColor::Pink, "pink").build(theme))
                .child(Badge::preset_status(PresetColor::Red, "red").build(theme))
                .child(Badge::preset_status(PresetColor::Orange, "orange").build(theme))
                .child(Badge::preset_status(PresetColor::Cyan, "cyan").build(theme))
                .child(Badge::preset_status(PresetColor::Green, "green").build(theme))
                .child(Badge::preset_status(PresetColor::Purple, "purple").build(theme))
                .child(Badge::preset_status(PresetColor::Geekblue, "geekblue").build(theme)),
        );

    let ribbon_card = |k: &str, txt: &str, preset: Option<PresetColor>, place: RibbonPlacement| {
        let mut r = BadgeRibbon::new(
            txt,
            Card::new()
                .key(k)
                .size(ComponentSize::Small)
                .title("Pushes open the window")
                .child(text("and raises the spyglass.").font(theme.font_base()).color(theme.color_text_secondary))
                .build(theme),
        )
        .placement(place);
        if let Some(p) = preset {
            r = r.preset(p);
        }
        r.build(theme)
    };
    let d_ribbon = col()
        .gap(12.0)
        .child(ribbon_card("bdg-rib-1", "Hippies", None, RibbonPlacement::End))
        .child(ribbon_card("bdg-rib-2", "Pink · Start", Some(PresetColor::Pink), RibbonPlacement::Start))
        .child(ribbon_card("bdg-rib-3", "Cyan", Some(PresetColor::Cyan), RibbonPlacement::End))
        .child(ribbon_card("bdg-rib-4", "Purple", Some(PresetColor::Purple), RibbonPlacement::End));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("bdg-basic", "基本、偏移与独立使用", "包裹子元素时紧贴 w_fit 零漂移，支持 offset 自定义偏移与 Badge::standalone 无包裹独立徽标。", "Badge::standalone(25).build(&theme)\nBadge::count(10, avatar).offset(6.0, 6.0).build(&theme)", d_basic),
            CodeBoxSpec::new("bdg-overflow", "封顶数字与大小 (Default / Small)", "超过 overflow_count 显示 N+，提供 Default (20px) 与 Small (14px) 两档数字徽标高度。", "Badge::count(1000, avatar).overflow_count(999).size(BadgeSize::Small).build(&theme)", d_overflow),
            CodeBoxSpec::new("bdg-dynamic", "动态计数与小红点", "点击 +/-/Reset 实时更新数字徽标，切换 Switch 动态显隐右上角红点。", "Badge::count(s.badge_count, avatar).show_zero(true).build(&theme)", d_dynamic),
            CodeBoxSpec::new("bdg-status", "状态点与多彩预设徽标", "5 种语义状态点（Processing 带 GPU 脉动光环）以及多色 PresetColor 状态圆点。", "Badge::status(BadgeStatus::Processing, \"Processing\").build(&theme)", d_status),
            CodeBoxSpec::new("bdg-ribbon", "缎带 (Badge.Ribbon)", "使用预设或自定义色彩缎带装饰卡片，支持 End（右上）与 Start（左上）两种停靠方向。", "BadgeRibbon::new(\"Hippies\", card).preset(PresetColor::Cyan).placement(RibbonPlacement::End).build(&theme)", d_ribbon),
        ],
        vec![
            ApiRow::new("count / standalone", "包裹节点计数或无包裹独立计数徽标", "u32", "-"),
            ApiRow::new("overflow_count", "展示封顶的数字值（超出显示 N+）", "u32", "99"),
            ApiRow::new("show_zero / dot", "数值为 0 时是否显示 / 仅显示小红点", "bool", "false"),
            ApiRow::new("size / offset", "徽标尺寸 (Default 20px | Small 14px) 与坐标偏移", "BadgeSize / (f32, f32)", "Default / (0, 0)"),
            ApiRow::new("status / preset_status", "独立状态点语义类型或预设色", "BadgeStatus / PresetColor", "-"),
            ApiRow::new("BadgeRibbon::placement", "缎带停靠位置（Start | End）", "RibbonPlacement", "End"),
        ],
        vec![
            TokenRow::new("indicatorHeight / SM", "默认 / 小号圆形数字徽标高度", "f32", "20.0 / 14.0"),
            TokenRow::new("dotSize / statusSize", "红点与状态点核心直径", "f32", "6.0"),
            TokenRow::new("paddingInline", "徽标水平内边距", "f32", "8.0"),
        ],
    )
}

fn doc_calendar(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let st = read_a();
    let mode_txt = if st.cal_mode == CalendarMode::Year { "年视图 (Year)" } else { "月视图 (Month)" };

    let d_card = col()
        .gap(12.0)
        .child(
            Alert::new(format!(
                "当前选中日期: {:04}-{:02}-{:02} · 当前面板: {mode_txt}",
                s.calendar_date.year, s.calendar_date.month, s.calendar_date.day
            ))
            .alert_type(AlertType::Info)
            .show_icon(true)
            .build(theme),
        )
        .child(
            el().w(340.0).max_w(340.0).child(
                Calendar::new("cal-doc-main", s.calendar_date)
                    .fullscreen(false)
                    .mode(st.cal_mode)
                    .on_select(|st: &mut GalleryState, d, _| st.calendar_date = d)
                    .on_month_step(|st: &mut GalleryState, d, _| st.calendar_date = d)
                    .on_mode_change(|_: &mut GalleryState, m, _| mutate_a(|d| d.cal_mode = m))
                    .build(theme),
            ),
        );

    let d_full = Calendar::new("cal-doc-full", CalendarDate::new(2026, 12, 12))
        .fullscreen(true)
        .cell_render(|d, th| {
            let items: &[(&str, Color)] = match d.day {
                8 => &[("Warning event", th.warning.base), ("Usual event", th.success.base)],
                10 => &[("Release cut", th.primary.base), ("Error audit", th.error.base)],
                15 => &[("Design review", th.success.base)],
                _ => &[],
            };
            if items.is_empty() {
                return None;
            }
            let mut list = col().w_full().gap(2.0);
            for &(lbl, c) in items {
                list = list.child(
                    row()
                        .w_full()
                        .gap(4.0)
                        .center_y()
                        .child(el().w(5.0).h(5.0).radius(2.5).fill(c))
                        .child(text(lbl).font(rune::TextStyle::new(11.0, 400.0)).color(th.color_text_secondary).truncate()),
                );
            }
            Some(list)
        })
        .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new("cal-card", "卡片模式与月/年视图切换", "嵌套于 340px 卡片容器内，顶部支持 Month / Year 模式切换与上/下翻页，点击日期实时同步顶部 Alert。", "Calendar::new(\"cal\", s.date).fullscreen(false).mode(mode).on_select(...).on_mode_change(...).build(&theme)", d_card),
            CodeBoxSpec::new("cal-full", "全屏通知事项日历 (cell_render)", "全屏 7 列等宽网格（支持非受控模式点击日期与切换年/月），通过 .cell_render(...) 在单元格内渲染日程事件点。", "Calendar::new(\"cal-full\", date).fullscreen(true).cell_render(|d, th| ...).build(&theme)", d_full),
        ],
        vec![
            ApiRow::new("fullscreen", "是否全屏大格子模式（false 为卡片模式）", "bool", "true"),
            ApiRow::new("mode / on_mode_change", "初始视图模式与 Month / Year 切换回调", "CalendarMode (Month | Year)", "Month"),
            ApiRow::new("today", "自定义今日标记日期", "CalendarDate", "2026-12-12"),
            ApiRow::new("cell_render", "全屏模式自定义单元格渲染函数（通知事项等）", "Fn(CalendarDate, &AntTheme) -> Option<El>", "None"),
            ApiRow::new("on_select / on_month_step", "点选日期与翻月/翻年回调（省略时启用非受控回退）", "Fn(&mut S, CalendarDate, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("fullBg / fullPanelBg", "日历主体与面板背景色", "Color", "colorBgContainer"),
            TokenRow::new("itemActiveBg", "选中日期高亮背景色", "Color", "#E6F4FF / #1677FF"),
            TokenRow::new("miniContentHeight", "卡片模式主体高度基准", "f32", "256.0"),
        ],
    )
}
