//! Dedicated 1:1 Official Ant Design v6.7.3 `Avatar 头像` documentation page.

use antd_rune::data_display::avatar_badge::{Avatar, AvatarGroup, AvatarPart, AvatarShape, AvatarSize};
use antd_rune::data_display::popover::PopoverTrigger;
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Color, El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct AvatarDocState {
    user_idx: usize,
    gap: f32,
    max_count_items: f64,
    overflow_in_final: bool,
}

impl Default for AvatarDocState {
    fn default() -> Self {
        Self {
            user_idx: 0,
            gap: 4.0,
            max_count_items: 4.0,
            overflow_in_final: true,
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_avatar(meta, s, cx)
}

pub fn doc_avatar(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: AvatarDocState = read_doc(cx, "state");

    // 1. Basic (`demo/basic.tsx`)
    let d_basic = col()
        .gap(12.0)
        .child(
            row()
                .gap(16.0)
                .center_y()
                .child(Avatar::icon(&icons::USER).size(AvatarSize::Custom(64.0)).build(cx))
                .child(Avatar::icon(&icons::USER).size(AvatarSize::Large).build(cx))
                .child(Avatar::icon(&icons::USER).size(AvatarSize::Default).build(cx))
                .child(Avatar::icon(&icons::USER).size(AvatarSize::Small).build(cx)),
        )
        .child(
            row()
                .gap(16.0)
                .center_y()
                .child(Avatar::icon(&icons::USER).shape(AvatarShape::Square).size(AvatarSize::Custom(64.0)).build(cx))
                .child(Avatar::icon(&icons::USER).shape(AvatarShape::Square).size(AvatarSize::Large).build(cx))
                .child(Avatar::icon(&icons::USER).shape(AvatarShape::Square).size(AvatarSize::Default).build(cx))
                .child(Avatar::icon(&icons::USER).shape(AvatarShape::Square).size(AvatarSize::Small).build(cx)),
        );

    // 2. Type + Fallback (`demo/type.tsx` + `demo/fallback.tsx`)
    let d_type = row()
        .gap(12.0)
        .flex_wrap()
        .center_y()
        .child(Avatar::icon(&icons::USER).build(cx))
        .child(Avatar::text("U").build(cx))
        .child(Avatar::text("USER").size(AvatarSize::Custom(40.0)).build(cx))
        .child(
            Avatar::text("User")
                .bg(hex(0xFCE8E0))
                .fg(hex(0xF56A00))
                .build(cx),
        )
        .child(Avatar::icon(&icons::USER).bg(theme.success.base).build(cx))
        .child(Avatar::text("A").fallback(true).build(cx))
        .child(Avatar::text("ABC").fallback(true).build(cx));

    // 3. Dynamic (`demo/dynamic.tsx`)
    let users = ["U", "Lucy", "Tom", "Edward"];
    let colors = [
        hex(0xF56A00),
        hex(0x7265E6),
        hex(0xFFBF00),
        hex(0x00A2AE),
    ];
    let idx = st.user_idx % users.len();
    let d_dynamic = row()
        .gap(12.0)
        .center_y()
        .child(
            Avatar::text(users[idx])
                .bg(colors[idx])
                .size(AvatarSize::Large)
                .gap(st.gap)
                .build(cx),
        )
        .child(
            Button::new("ChangeUser")
                .key("av-doc-chg-user")
                .size(ComponentSize::Small)
                .on_press(|gs: &mut GalleryState| {
                    mutate_doc::<AvatarDocState>(gs, "avatar", "state", |d| {
                        d.user_idx = (d.user_idx + 1) % 4;
                    });
                })
                .build(cx),
        )
        .child(
            Button::new("ChangeGap")
                .key("av-doc-chg-gap")
                .size(ComponentSize::Small)
                .on_press(|gs: &mut GalleryState| {
                    mutate_doc::<AvatarDocState>(gs, "avatar", "state", |d| {
                        d.gap = if d.gap >= 8.0 { 1.0 } else { d.gap + 2.0 };
                    });
                })
                .build(cx),
        );

    // 4. MaxCount + Group (`demo/group.tsx` + `demo/max-count.tsx`)
    let total_av = (st.max_count_items.round() as usize).clamp(2, 10);
    let max_avatars: Vec<Avatar> = (0..total_av)
        .map(|i| {
            let ch = ((b'A' + (i as u8)) as char).to_string();
            Avatar::text(ch).bg(hex(0xF56A00))
        })
        .collect();
    let d_max_count = col()
        .gap(12.0)
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(text("Avatar count:").font(theme.font_base()).color(theme.color_text))
                .child(
                    InputNumber::new("av-doc-cnt", st.max_count_items)
                        .min(2.0)
                        .max(10.0)
                        .step(1.0)
                        .width(100.0)
                        .on_change(|gs: &mut GalleryState, val, _| {
                            mutate_doc::<AvatarDocState>(gs, "avatar", "state", |d| {
                                d.max_count_items = val;
                            });
                        })
                        .build(cx),
                )
                .child(text("overflowInFinal:").font(theme.font_base()).color(theme.color_text))
                .child(
                    Switch::new("av-doc-oif", st.overflow_in_final)
                        .on_change(|gs: &mut GalleryState| {
                            mutate_doc::<AvatarDocState>(gs, "avatar", "state", |d| {
                                d.overflow_in_final = !d.overflow_in_final;
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            AvatarGroup::new(max_avatars)
                .key("av-doc-grp-max")
                .max_count(3)
                .overflow_in_final(st.overflow_in_final)
                .max_colors(theme.success.base, Color::WHITE)
                .max_popover_trigger(PopoverTrigger::Hover)
                .build(cx),
        )
        .child(
            AvatarGroup::new(vec![
                Avatar::text("K").bg(hex(0xF56A00)),
                Avatar::icon(&icons::USER).bg(theme.success.base),
                Avatar::icon(&icons::ANT_DESIGN).bg(theme.primary.base),
                Avatar::text("B").bg(theme.preset(PresetColor::Purple).base),
            ])
            .key("av-doc-grp-click")
            .max_count(2)
            .size(AvatarSize::Large)
            .max_popover_trigger(PopoverTrigger::Click)
            .parts(PartModifiers::<AvatarPart>::default())
            .build(cx),
        );

    // 5. Responsive (`demo/responsive.tsx`), Badge (`demo/badge.tsx`), Group (`demo/group.tsx`)
    let d_badge_box = row()
        .gap(20.0)
        .center_y()
        .child(
            Badge::count(1, Avatar::icon(&icons::USER).shape(AvatarShape::Square).build(cx))
                .key("av-doc-bdg-cnt")
                .build(cx),
        )
        .child(
            Badge::dot(Avatar::icon(&icons::USER).shape(AvatarShape::Square).build(cx))
                .key("av-doc-bdg-dot")
                .build(cx),
        );

    let d_group_box = AvatarGroup::new(vec![
        Avatar::icon(&icons::USER).bg(theme.primary.base),
        Avatar::text("K").bg(hex(0xF56A00)),
        Avatar::icon(&icons::ANT_DESIGN).bg(theme.success.base),
    ])
    .key("av-doc-grp-simple")
    .build(cx);

    let d_resp = Avatar::icon(&icons::ANT_DESIGN)
        .size(AvatarSize::Responsive {
            xs: 24.0,
            sm: 32.0,
            md: 40.0,
            lg: 64.0,
            xl: 80.0,
            xxl: 100.0,
        })
        .build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("av-basic", "基本与形状 (basic)", "支持 Circle / Square 两种形态与 Small / Default / Large / Custom 四档尺寸。", "Avatar::icon(&icons::USER).shape(AvatarShape::Circle).size(AvatarSize::Large).build(cx)", d_basic),
            CodeBoxSpec::new("av-type", "类型与容错 (type & fallback)", "支持图标、单双字符及自定义色值，加载失败自动展示首字母。", "Avatar::text(\"ABC\").fallback(true).build(cx)", d_type),
            CodeBoxSpec::new("av-dynamic", "自动调整字符大小 (dynamic)", "文字超长时随 gap 自动缩放字号以保持内边距比例。", "Avatar::text(name).gap(gap).build(cx)", d_dynamic),
            CodeBoxSpec::new("av-badge", "带徽标的头像 (badge)", "通常用于消息提示与红点角标提醒。", "Badge::count(1, Avatar::icon(&icons::USER).build(cx)).build(cx)", d_badge_box),
            CodeBoxSpec::new("av-group", "头像组 (group)", "多个头像紧凑叠加组合排列。", "AvatarGroup::new(list).build(cx)", d_group_box),
            CodeBoxSpec::new("av-max-count", "头像组与 +N 溢出气泡 (max-count)", "支持 Hover / Click 弹出溢出的隐藏头像列表以及 overflowInFinal 模式。", "AvatarGroup::new(list).max_count(3).overflow_in_final(true).build(cx)", d_max_count),
            CodeBoxSpec::new("av-responsive", "响应式尺寸 (responsive)", "根据 AntTheme 视口断点自适应头像直径。", "Avatar::icon(&icons::ANT_DESIGN).size(AvatarSize::Responsive { .. }).build(cx)", d_resp),
        ],
        vec![
            ApiRow::new("shape / size", "头像形状与尺寸（含 Responsive 断点枚举）", "AvatarShape / AvatarSize", "Circle / Default"),
            ApiRow::new("gap / fallback", "文本距两侧边距与容错回退模式", "f32 / bool", "4.0 / false"),
            ApiRow::new("AvatarGroup::max_count", "最多展示数量及溢出 +N Popover 触发配置", "usize", "-"),
            ApiRow::new("parts", "语义化结构样式覆盖", "PartModifiers<AvatarPart>", "Default"),
        ],
        vec![
            TokenRow::new("groupBorderColor", "叠放头像描边隔离环底色", "Color", "colorBgContainer"),
            TokenRow::new("groupOverlapping", "叠放负外边距", "f32", "-8.0"),
        ],
    )
}
