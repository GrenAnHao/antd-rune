//! Schematic `140px` miniatures (Part B: Data Display, Feedback, Other)
//! split into small `#[inline(never)]` frames so unoptimized `dev` builds use minimal stack.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Color, El, TextStyle, col, el, row, text};

use crate::miniatures::bar;

#[inline(never)]
pub fn render_more(slug: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    match slug {
        "avatar" | "badge" | "card" | "carousel" | "collapse" | "descriptions" | "empty"
        | "image" | "list" | "listy" => mini_display_a(slug, cx, theme),
        "popover" | "qrcode" | "segmented" | "statistic" | "table" | "tag" | "timeline"
        | "tooltip" | "tour" | "tree" => mini_display_b(slug, cx, theme),
        "alert" | "drawer" | "message" | "modal" | "notification" | "popconfirm" | "progress" => {
            mini_feedback_a(slug, cx, theme)
        }
        _ => mini_feedback_b(slug, cx, theme),
    }
}

#[inline(never)]
fn mini_display_a(slug: &str, cx: &UiCtx, theme: &AntTheme) -> El {
    let (pri, pri_bg, pri_bdr, fill2, fill3, bdr2) = (
        theme.primary.base,
        theme.primary.bg,
        theme.primary.border,
        theme.color_fill_secondary,
        theme.color_fill_tertiary,
        theme.color_border_secondary,
    );
    match slug {
        "avatar" => row()
            .gap(8.0)
            .center()
            .child(Avatar::icon(&icons::USER).bg(pri).build(cx))
            .child(Avatar::text("U").bg(PresetColor::Orange.seed()).build(cx))
            .child(Avatar::text("AD").shape(AvatarShape::Square).bg(PresetColor::Cyan.seed()).build(cx)),
        "badge" => row()
            .gap(18.0)
            .center()
            .child(Badge::count(5, el().w(30.0).h(30.0).radius(6.0).fill(fill2)).build(cx))
            .child(Badge::dot(el().w(30.0).h(30.0).radius(6.0).fill(fill2)).build(cx)),
        "card" => col()
            .w(112.0)
            .radius(5.0)
            .border(1.0, bdr2)
            .child(row().w_full().h(20.0).px(8.0).border_sides([0.0, 0.0, 1.0, 0.0], bdr2).justify_between().center_y().child(bar(36.0, 4.5, theme.color_text_secondary)).child(bar(14.0, 4.0, pri)))
            .child(col().padding(8.0).gap(5.0).child(bar(84.0, 4.0, fill2)).child(bar(62.0, 4.0, fill2))),
        "carousel" => col()
            .w(112.0)
            .h(62.0)
            .radius(5.0)
            .fill(pri)
            .center()
            .gap(10.0)
            .child(bar(44.0, 5.0, Color::WHITE.alpha(0.9)))
            .child(row().gap(4.0).child(bar(14.0, 3.0, Color::WHITE)).child(bar(6.0, 3.0, Color::WHITE.alpha(0.45))).child(bar(6.0, 3.0, Color::WHITE.alpha(0.45)))),
        "collapse" => col()
            .w(112.0)
            .radius(4.0)
            .border(1.0, bdr2)
            .child(row().w_full().h(20.0).px(8.0).gap(6.0).fill(fill3).center_y().child(AntIcon::new(&icons::DOWN).size(9.0).color(theme.color_text_tertiary).build(cx)).child(bar(48.0, 4.0, theme.color_text_secondary)))
            .child(el().w_full().padding(8.0).border_sides([1.0, 0.0, 1.0, 0.0], bdr2).child(bar(78.0, 4.0, fill2)))
            .child(row().w_full().h(18.0).px(8.0).gap(6.0).fill(fill3).center_y().child(AntIcon::new(&icons::RIGHT).size(9.0).color(theme.color_text_tertiary).build(cx)).child(bar(40.0, 4.0, fill2))),
        "descriptions" => col()
            .w(114.0)
            .radius(4.0)
            .border(1.0, bdr2)
            .children((0..2).map(|i| {
                row()
                    .w_full()
                    .h(24.0)
                    .border_sides([0.0, 0.0, if i == 0 { 1.0 } else { 0.0 }, 0.0], bdr2)
                    .child(el().w(38.0).h_full().fill(fill3).center().child(bar(20.0, 3.5, fill2)))
                    .child(el().grow(1.0).h_full().px(8.0).center_y().child(bar(44.0, 4.0, pri_bdr)))
            })),
        "empty" => col()
            .center()
            .gap(6.0)
            .child(el().w(56.0).h(38.0).radius(6.0).fill(fill3).border(1.0, bdr2).center().child(AntIcon::new(&icons::INBOX).size(20.0).color(theme.color_text_quaternary).build(cx)))
            .child(bar(36.0, 3.5, fill2)),
        "image" => el()
            .w(96.0)
            .h(64.0)
            .radius(5.0)
            .fill(pri_bg)
            .border(1.0, pri_bdr)
            .center()
            .child(AntIcon::new(&icons::PICTURE).size(26.0).color(pri).build(cx)),
        _ => col()
            .w(112.0)
            .padding(6.0)
            .gap(6.0)
            .radius(4.0)
            .border(1.0, bdr2)
            .children((0..3).map(|i| {
                row()
                    .w_full()
                    .gap(6.0)
                    .center_y()
                    .child(el().w(12.0).h(12.0).radius(6.0).fill(if i == 0 { pri } else { pri_bdr }))
                    .child(bar(if slug == "listy" { 56.0 } else { 66.0 }, 4.0, fill2))
            })),
    }
}

#[inline(never)]
fn mini_display_b(slug: &str, cx: &UiCtx, theme: &AntTheme) -> El {
    let (pri, pri_bdr, fill2, fill3, bdr, bdr2, surf) = (
        theme.primary.base,
        theme.primary.border,
        theme.color_fill_secondary,
        theme.color_fill_tertiary,
        theme.color_border,
        theme.color_border_secondary,
        theme.color_bg_container,
    );
    match slug {
        "popover" => col()
            .center()
            .gap(5.0)
            .child(col().w(92.0).padding(7.0).gap(4.0).radius(5.0).fill(surf).border(1.0, bdr2).child(bar(36.0, 4.5, pri)).child(bar(68.0, 3.5, fill2)))
            .child(el().w(44.0).h(18.0).radius(4.0).fill(pri)),
        "qrcode" => el()
            .w(68.0)
            .h(68.0)
            .radius(6.0)
            .fill(surf)
            .border(1.0, bdr2)
            .center()
            .child(AntIcon::new(&icons::QRCODE_ICON).size(38.0).color(theme.color_text).build(cx)),
        "segmented" => row()
            .padding(3.0)
            .gap(3.0)
            .radius(5.0)
            .fill(fill3)
            .child(el().w(30.0).h(22.0).radius(4.0).fill(surf).center().child(bar(16.0, 4.0, pri)))
            .child(el().w(30.0).h(22.0).center().child(bar(16.0, 4.0, fill2)))
            .child(el().w(30.0).h(22.0).center().child(bar(16.0, 4.0, fill2))),
        "statistic" => col()
            .gap(4.0)
            .items_start()
            .child(bar(42.0, 4.0, fill2))
            .child(row().gap(4.0).center_y().child(AntIcon::new(&icons::ARROW_UP).size(14.0).color(theme.success.base).build(cx)).child(text("99.8%").font(TextStyle::new(19.0, 600.0)).color(theme.color_text))),
        "table" => col()
            .w(116.0)
            .radius(4.0)
            .border(1.0, bdr2)
            .clip_x()
            .child(row().w_full().h(18.0).px(8.0).gap(10.0).fill(fill3).border_sides([0.0, 0.0, 1.0, 0.0], bdr2).center_y().child(bar(24.0, 4.0, theme.color_text_tertiary)).child(bar(28.0, 4.0, theme.color_text_tertiary)).child(bar(20.0, 4.0, theme.color_text_tertiary)))
            .child(row().w_full().h(18.0).px(8.0).gap(10.0).border_sides([0.0, 0.0, 1.0, 0.0], bdr2).center_y().child(bar(24.0, 3.5, pri)).child(bar(28.0, 3.5, fill2)).child(bar(18.0, 6.0, theme.success.bg_hover)))
            .child(row().w_full().h(18.0).px(8.0).gap(10.0).center_y().child(bar(24.0, 3.5, fill2)).child(bar(28.0, 3.5, fill2)).child(bar(18.0, 6.0, pri_bdr))),
        "tag" => row()
            .gap(6.0)
            .center()
            .child(Tag::new("Blue").preset(PresetColor::Blue).build(cx))
            .child(Tag::new("Green").color(TagColor::Success).build(cx))
            .child(Tag::new("Pink").preset(PresetColor::Pink).build(cx)),
        "timeline" => col()
            .gap(4.0)
            .children([pri, theme.success.base, fill2].into_iter().enumerate().map(|(i, c)| {
                row()
                    .gap(8.0)
                    .items_start()
                    .child(col().items_center().child(el().w(8.0).h(8.0).radius(4.0).border(2.0, c)).children((i < 2).then(|| el().w(1.5).h(10.0).fill(bdr2))))
                    .child(bar(58.0, 4.5, fill2))
            })),
        "tooltip" => col()
            .center()
            .gap(5.0)
            .child(el().px(12.0).h(24.0).radius(4.0).fill(theme.color_bg_spotlight).center().child(bar(44.0, 4.0, Color::WHITE)))
            .child(el().w(44.0).h(18.0).radius(4.0).border(1.0, bdr)),
        "tour" => col()
            .w(104.0)
            .padding(8.0)
            .gap(6.0)
            .radius(6.0)
            .fill(surf)
            .border(1.0, pri_bdr)
            .child(bar(48.0, 4.5, theme.color_text))
            .child(bar(78.0, 3.5, fill2))
            .child(row().w_full().justify_between().center_y().child(text("1 / 3").font(TextStyle::new(10.0, 400.0)).color(theme.color_text_tertiary)).child(el().w(30.0).h(14.0).radius(3.0).fill(pri))),
        _ => col()
            .gap(5.0)
            .items_start()
            .child(row().gap(5.0).center_y().child(AntIcon::new(&icons::CARET_DOWN).size(10.0).color(theme.color_text_tertiary).build(cx)).child(bar(48.0, 4.5, pri)))
            .child(row().pl(14.0).gap(5.0).center_y().child(AntIcon::new(&icons::CARET_DOWN).size(10.0).color(theme.color_text_tertiary).build(cx)).child(bar(44.0, 4.5, fill2)))
            .child(row().pl(28.0).gap(5.0).center_y().child(el().w(8.0).h(8.0).radius(2.0).fill(pri)).child(bar(38.0, 4.5, pri))),
    }
}

#[inline(never)]
fn mini_feedback_a(slug: &str, cx: &UiCtx, theme: &AntTheme) -> El {
    let (pri, pri_bg, pri_bdr, fill2, fill3, bdr, bdr2, surf) = (
        theme.primary.base,
        theme.primary.bg,
        theme.primary.border,
        theme.color_fill_secondary,
        theme.color_fill_tertiary,
        theme.color_border,
        theme.color_border_secondary,
        theme.color_bg_container,
    );
    match slug {
        "alert" => row()
            .w(114.0)
            .px(10.0)
            .py(8.0)
            .gap(8.0)
            .radius(5.0)
            .fill(pri_bg)
            .border(1.0, pri_bdr)
            .center_y()
            .child(AntIcon::new(&icons::INFO_CIRCLE_FILLED).size(14.0).color(pri).build(cx))
            .child(bar(64.0, 4.5, pri)),
        "drawer" => row()
            .w(112.0)
            .h(66.0)
            .radius(4.0)
            .fill(fill3)
            .border(1.0, bdr2)
            .justify_end()
            .child(col().w(52.0).h_full().padding(6.0).gap(5.0).fill(surf).border_sides([0.0, 0.0, 0.0, 1.0], bdr2).child(bar(28.0, 4.5, pri)).child(bar(36.0, 3.5, fill2)).child(bar(30.0, 3.5, fill2))),
        "message" => row()
            .px(12.0)
            .py(7.0)
            .gap(7.0)
            .radius(6.0)
            .fill(surf)
            .border(1.0, bdr2)
            .center_y()
            .child(AntIcon::new(&icons::CHECK_CIRCLE_FILLED).size(14.0).color(theme.success.base).build(cx))
            .child(bar(52.0, 4.5, theme.color_text_secondary)),
        "modal" => col()
            .w(106.0)
            .padding(8.0)
            .gap(6.0)
            .radius(6.0)
            .fill(surf)
            .border(1.0, bdr2)
            .child(row().w_full().justify_between().center_y().child(bar(40.0, 4.5, theme.color_text)).child(AntIcon::new(&icons::CLOSE).size(10.0).color(theme.color_text_tertiary).build(cx)))
            .child(bar(78.0, 3.5, fill2))
            .child(row().w_full().justify_end().gap(4.0).child(el().w(22.0).h(13.0).radius(3.0).border(1.0, bdr)).child(el().w(22.0).h(13.0).radius(3.0).fill(pri))),
        "notification" => row()
            .w(108.0)
            .padding(8.0)
            .gap(8.0)
            .radius(6.0)
            .fill(surf)
            .border(1.0, bdr2)
            .items_start()
            .child(AntIcon::new(&icons::INFO_CIRCLE_FILLED).size(15.0).color(pri).build(cx))
            .child(col().gap(4.0).child(bar(48.0, 4.5, theme.color_text)).child(bar(62.0, 3.5, fill2))),
        "popconfirm" => col()
            .w(98.0)
            .padding(7.0)
            .gap(6.0)
            .radius(5.0)
            .fill(surf)
            .border(1.0, bdr2)
            .child(row().gap(5.0).center_y().child(AntIcon::new(&icons::EXCLAMATION_CIRCLE_FILLED).size(12.0).color(theme.warning.base).build(cx)).child(bar(52.0, 4.0, theme.color_text_secondary)))
            .child(row().w_full().justify_end().gap(4.0).child(el().w(20.0).h(12.0).radius(2.5).border(1.0, bdr)).child(el().w(20.0).h(12.0).radius(2.5).fill(pri))),
        _ => col()
            .w(108.0)
            .gap(8.0)
            .child(row().w_full().center_y().gap(6.0).child(el().w(72.0).h(6.0).radius(3.0).fill(pri)).child(text("70%").font(TextStyle::new(11.0, 500.0)).color(theme.color_text_secondary)))
            .child(row().w_full().center_y().gap(6.0).child(el().w(84.0).h(6.0).radius(3.0).fill(theme.success.base)).child(AntIcon::new(&icons::CHECK_CIRCLE_FILLED).size(12.0).color(theme.success.base).build(cx))),
    }
}

#[inline(never)]
fn mini_feedback_b(slug: &str, cx: &UiCtx, theme: &AntTheme) -> El {
    let (pri, fill2, fill3, bdr2) = (
        theme.primary.base,
        theme.color_fill_secondary,
        theme.color_fill_tertiary,
        theme.color_border_secondary,
    );
    let static_theme = AntTheme { motion: false, ..theme.clone() };
    let static_cx = cx.with_theme(static_theme);
    match slug {
        "result" => col()
            .center()
            .gap(6.0)
            .child(AntIcon::new(&icons::CHECK_CIRCLE_FILLED).size(26.0).color(theme.success.base).build(cx))
            .child(bar(52.0, 4.5, theme.color_text_secondary))
            .child(el().w(38.0).h(14.0).radius(3.0).fill(pri)),
        "skeleton" => row()
            .w(108.0)
            .gap(8.0)
            .items_start()
            .child(el().w(26.0).h(26.0).radius(13.0).fill(fill2))
            .child(col().grow(1.0).gap(6.0).child(bar(42.0, 5.0, fill2)).child(bar(68.0, 4.0, fill2)).child(bar(54.0, 4.0, fill2))),
        "spin" => Spin::new().size(ComponentSize::Large).build(&static_cx),
        "watermark" => col()
            .w(108.0)
            .h(62.0)
            .padding(8.0)
            .justify_between()
            .radius(5.0)
            .fill(fill3)
            .border(1.0, bdr2)
            .child(text("Ant Design").font(TextStyle::new(11.0, 500.0)).color(theme.color_text.alpha(0.18)))
            .child(row().justify_end().child(text("Ant Design").font(TextStyle::new(11.0, 500.0)).color(theme.color_text.alpha(0.18)))),
        "affix" => col()
            .w(106.0)
            .h(62.0)
            .padding(6.0)
            .gap(6.0)
            .radius(5.0)
            .border(1.0, bdr2)
            .child(el().w(56.0).h(18.0).radius(4.0).fill(pri).center().child(bar(32.0, 3.5, Color::WHITE)))
            .child(bar(84.0, 4.0, fill3))
            .child(bar(72.0, 4.0, fill3)),
        "app" => BorderBeam::new(
            col().w(104.0).padding(10.0).gap(5.0).center().child(text("AntApp").font(theme.font_strong()).color(pri)).child(bar(58.0, 4.0, fill2)),
        )
        .build(&static_cx),
        _ => col()
            .w(108.0)
            .padding(8.0)
            .gap(6.0)
            .radius(6.0)
            .border(1.0, bdr2)
            .child(row().gap(4.0).children([PresetColor::Blue, PresetColor::Purple, PresetColor::Green, PresetColor::Orange].into_iter().map(|p| el().grow(1.0).h(14.0).radius(3.0).fill(p.seed()))))
            .child(row().justify_between().center_y().child(text("Token v6").font(theme.font_sm()).color(pri)).child(bar(32.0, 4.5, fill2))),
    }
}
