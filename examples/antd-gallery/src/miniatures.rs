//! Schematic `140px` visual miniature previews (Part A: General, Layout, Navigation, Data Entry)
//! split into small `#[inline(never)]` frames so unoptimized `dev` builds stay well under 64 KB stack.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Color, El, TextStyle, col, el, row, text};

#[inline(never)]
pub(crate) fn bar(w: f32, h: f32, c: Color) -> El {
    el().w(w).h(h).radius(h * 0.5).fill(c)
}

#[inline(never)]
fn ticks(n: usize, c: Color) -> El {
    row().gap(2.5).center().children((0..n).map(|_| el().w(1.5).h(8.0).radius(0.75).fill(c)))
}

#[inline(never)]
pub fn render_miniature(slug: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    match slug {
        "button" | "float-button" | "icon" | "typography" => mini_general(slug, cx, theme),
        "divider" | "flex" | "grid" | "layout" | "masonry" | "space" | "splitter" => {
            mini_layout(slug, theme)
        }
        "anchor" | "breadcrumb" | "dropdown" | "menu" | "pagination" | "steps" | "tabs" => {
            mini_navigation(slug, cx, theme)
        }
        "auto-complete" | "select" | "tree-select" | "cascader" | "checkbox" | "color-picker"
        | "date-picker" | "calendar" | "form" => mini_entry_a(slug, cx, theme),
        "input" | "input-number" | "mentions" | "radio" | "rate" | "slider" | "switch"
        | "time-picker" | "transfer" | "upload" => mini_entry_b(slug, cx, theme),
        _ => crate::miniatures_display::render_more(slug, cx),
    }
}

#[inline(never)]
fn mini_general(slug: &str, cx: &UiCtx, theme: &AntTheme) -> El {
    let (pri, fill2, fill3) = (theme.primary.base, theme.color_fill_secondary, theme.color_fill_tertiary);
    let (bdr, bdr2, surf) = (theme.color_border, theme.color_border_secondary, theme.color_bg_container);
    match slug {
        "button" => col()
            .gap(7.0)
            .center()
            .child(el().w(74.0).h(22.0).radius(5.0).fill(pri).center().child(ticks(9, Color::WHITE)))
            .child(el().w(74.0).h(22.0).radius(5.0).fill(surf).border(1.0, bdr).center().child(ticks(9, theme.color_text_secondary)))
            .child(el().w(74.0).h(22.0).radius(5.0).fill(surf).border(1.0, theme.error.border_hover).center().child(ticks(9, theme.error.base))),
        "float-button" => row()
            .gap(14.0)
            .center()
            .child(el().w(28.0).h(28.0).radius(14.0).fill(surf).border(1.0, bdr2).center().child(AntIcon::new(&icons::VERTICAL_ALIGN_TOP).size(13.0).color(theme.color_text_secondary).build(cx)))
            .child(el().w(32.0).h(32.0).radius(16.0).fill(pri).center().child(AntIcon::new(&icons::FILE_TEXT).size(14.0).color(Color::WHITE).build(cx)))
            .child(col().w(28.0).h(34.0).radius(6.0).fill(surf).border(1.0, bdr2).center().gap(3.0).child(AntIcon::new(&icons::CLOUD_UPLOAD).size(12.0).color(theme.color_text_secondary).build(cx)).child(bar(14.0, 2.5, fill2))),
        "icon" => row()
            .gap(12.0)
            .center()
            .child(el().w(22.0).h(22.0).radius(11.0).fill(pri).center().child(AntIcon::new(&icons::SMILE).size(14.0).color(Color::WHITE).build(cx)))
            .child(AntIcon::new(&icons::HEART).size(20.0).color(theme.primary.border_hover).build(cx))
            .child(AntIcon::new(&icons::STAR_FILLED).size(20.0).color(fill2).build(cx)),
        _ => row()
            .w(112.0)
            .h(68.0)
            .px(14.0)
            .radius(4.0)
            .fill(fill3)
            .border(1.0, bdr2)
            .center_y()
            .gap(10.0)
            .child(text("Aa").font(TextStyle::new(26.0, 500.0)).color(pri))
            .child(col().gap(6.0).child(bar(40.0, 4.0, fill2)).child(bar(40.0, 4.0, fill2)).child(bar(28.0, 4.0, fill2))),
    }
}

#[inline(never)]
fn mini_layout(slug: &str, theme: &AntTheme) -> El {
    let (pri, pri_bg, pri_bdr, pri_hov) = (theme.primary.base, theme.primary.bg, theme.primary.border, theme.primary.border_hover);
    let (fill2, fill3, bdr, bdr2, surf) = (theme.color_fill_secondary, theme.color_fill_tertiary, theme.color_border, theme.color_border_secondary, theme.color_bg_container);
    match slug {
        "divider" => col()
            .w(118.0)
            .gap(8.0)
            .center()
            .child(bar(96.0, 5.0, fill3))
            .child(bar(96.0, 5.0, fill3))
            .child(el().w(114.0).h(1.0).fill(bdr))
            .child(bar(96.0, 5.0, fill3))
            .child(bar(72.0, 5.0, fill3)),
        "flex" => row()
            .w(112.0)
            .h(68.0)
            .padding(10.0)
            .gap(8.0)
            .radius(6.0)
            .fill(fill3)
            .center_y()
            .child(el().w(28.0).h(48.0).radius(4.0).fill(pri_bdr))
            .child(el().grow(1.0).h(48.0).radius(4.0).fill(pri_bdr)),
        "grid" => row()
            .w(116.0)
            .h(68.0)
            .padding(6.0)
            .gap(5.0)
            .radius(4.0)
            .border(1.0, bdr2)
            .children((0..4).map(|i| el().grow(1.0).h_full().radius(2.0).fill(if i % 2 == 0 { pri_bdr } else { pri_bg }))),
        "layout" => col()
            .w(116.0)
            .h(68.0)
            .radius(4.0)
            .border(1.0, pri_bdr)
            .clip_soft(0.0)
            .child(el().w_full().h(14.0).fill(pri_bg))
            .child(row().w_full().grow(1.0).child(el().w(24.0).h_full().fill(pri_hov)).child(el().grow(1.0).h_full().padding(5.0).child(el().w_full().h_full().radius(2.0).fill(fill3)))),
        "masonry" => row()
            .w(112.0)
            .gap(6.0)
            .items_start()
            .child(col().grow(1.0).gap(6.0).child(el().w_full().h(26.0).radius(4.0).fill(pri_bdr)).child(el().w_full().h(38.0).radius(4.0).fill(pri_bg)))
            .child(col().grow(1.0).gap(6.0).child(el().w_full().h(40.0).radius(4.0).fill(pri_hov)).child(el().w_full().h(24.0).radius(4.0).fill(pri_bdr)))
            .child(col().grow(1.0).gap(6.0).child(el().w_full().h(22.0).radius(4.0).fill(pri_bg)).child(el().w_full().h(42.0).radius(4.0).fill(pri_bdr))),
        "space" => row()
            .gap(10.0)
            .center()
            .children((0..3).map(|i| el().w(28.0).h(26.0).radius(4.0).fill(if i == 1 { pri } else { pri_bdr }))),
        _ => row()
            .w(116.0)
            .h(66.0)
            .radius(5.0)
            .border(1.0, bdr2)
            .center_y()
            .child(el().grow(1.0).h_full().fill(fill3).center().child(bar(24.0, 4.0, fill2)))
            .child(el().w(3.0).h(28.0).radius(1.5).fill(pri))
            .child(el().grow(1.0).h_full().fill(surf).center().child(bar(24.0, 4.0, pri_bdr))),
    }
}

#[inline(never)]
fn mini_navigation(slug: &str, cx: &UiCtx, theme: &AntTheme) -> El {
    let (pri, pri_bg, fill2, fill3, bdr, bdr2, surf) = (
        theme.primary.base,
        theme.primary.bg,
        theme.color_fill_secondary,
        theme.color_fill_tertiary,
        theme.color_border,
        theme.color_border_secondary,
        theme.color_bg_container,
    );
    match slug {
        "anchor" => row()
            .gap(8.0)
            .items_start()
            .child(col().child(el().w(2.0).h(16.0).fill(pri)).child(el().w(2.0).h(32.0).fill(bdr2)))
            .child(col().gap(8.0).child(bar(56.0, 6.0, pri)).child(bar(48.0, 5.0, fill2)).child(bar(52.0, 5.0, fill2))),
        "breadcrumb" => row()
            .gap(6.0)
            .center_y()
            .child(bar(24.0, 6.0, fill2))
            .child(text("/").font(theme.font_sm()).color(theme.color_text_quaternary))
            .child(bar(24.0, 6.0, fill2))
            .child(text("/").font(theme.font_sm()).color(theme.color_text_quaternary))
            .child(bar(28.0, 6.0, pri)),
        "dropdown" => col()
            .w(96.0)
            .gap(4.0)
            .child(row().w_full().h(22.0).px(8.0).radius(4.0).border(1.0, pri).justify_between().center_y().child(bar(36.0, 4.0, pri)).child(AntIcon::new(&icons::DOWN).size(10.0).color(pri).build(cx)))
            .child(col().w_full().padding(5.0).gap(4.0).radius(4.0).fill(surf).border(1.0, bdr2).child(el().w_full().h(12.0).radius(2.0).fill(pri_bg).px(4.0).center_y().child(bar(42.0, 3.5, pri))).child(el().w_full().h(12.0).px(4.0).center_y().child(bar(36.0, 3.5, fill2)))),
        "menu" => col()
            .w(108.0)
            .padding(6.0)
            .gap(5.0)
            .radius(5.0)
            .border(1.0, bdr2)
            .child(el().w_full().h(18.0).px(8.0).radius(4.0).fill(pri_bg).center_y().child(bar(48.0, 4.5, pri)))
            .child(el().w_full().h(16.0).px(8.0).center_y().child(bar(42.0, 4.0, fill2)))
            .child(el().w_full().h(16.0).px(8.0).center_y().child(bar(52.0, 4.0, fill2))),
        "pagination" => row()
            .gap(5.0)
            .center()
            .child(el().w(22.0).h(22.0).radius(4.0).border(1.0, bdr2).center().child(AntIcon::new(&icons::LEFT).size(10.0).color(theme.color_text_tertiary).build(cx)))
            .child(el().w(22.0).h(22.0).radius(4.0).border(1.0, pri).center().child(text("1").font(theme.font_sm()).color(pri)))
            .child(el().w(22.0).h(22.0).radius(4.0).border(1.0, bdr2).center().child(text("2").font(theme.font_sm()).color(theme.color_text_secondary)))
            .child(el().w(22.0).h(22.0).radius(4.0).border(1.0, bdr2).center().child(AntIcon::new(&icons::RIGHT).size(10.0).color(theme.color_text_tertiary).build(cx))),
        "steps" => row()
            .w(118.0)
            .center_y()
            .gap(4.0)
            .child(el().w(20.0).h(20.0).radius(10.0).fill(pri_bg).border(1.0, pri).center().child(AntIcon::new(&icons::CHECK).size(10.0).color(pri).build(cx)))
            .child(el().grow(1.0).h(1.5).fill(pri))
            .child(el().w(20.0).h(20.0).radius(10.0).fill(pri).center().child(text("2").font(TextStyle::new(11.0, 600.0)).color(Color::WHITE)))
            .child(el().grow(1.0).h(1.5).fill(bdr2))
            .child(el().w(20.0).h(20.0).radius(10.0).border(1.0, bdr).center().child(text("3").font(TextStyle::new(11.0, 400.0)).color(theme.color_text_tertiary))),
        _ => col()
            .w(114.0)
            .gap(8.0)
            .child(row().w_full().gap(12.0).border_sides([0.0, 0.0, 1.0, 0.0], bdr2).child(el().pb(5.0).border_sides([0.0, 0.0, 2.0, 0.0], pri).child(bar(24.0, 5.0, pri))).child(el().pb(5.0).child(bar(24.0, 5.0, fill2))).child(el().pb(5.0).child(bar(20.0, 5.0, fill2))))
            .child(el().w_full().h(34.0).radius(4.0).fill(fill3)),
    }
}

#[inline(never)]
fn mini_entry_a(slug: &str, cx: &UiCtx, theme: &AntTheme) -> El {
    let (pri, pri_bg, fill2, fill3, bdr, bdr2) = (
        theme.primary.base,
        theme.primary.bg,
        theme.color_fill_secondary,
        theme.color_fill_tertiary,
        theme.color_border,
        theme.color_border_secondary,
    );
    match slug {
        "auto-complete" | "select" | "tree-select" => col()
            .w(106.0)
            .gap(4.0)
            .child(row().w_full().h(24.0).px(8.0).radius(4.0).border(1.0, pri).justify_between().center_y().child(bar(44.0, 4.5, theme.color_text_secondary)).child(AntIcon::new(if slug == "auto-complete" { &icons::SEARCH } else { &icons::DOWN }).size(10.0).color(theme.color_text_tertiary).build(cx)))
            .child(col().w_full().padding(4.0).gap(3.0).radius(4.0).border(1.0, bdr2).child(el().w_full().h(13.0).px(6.0).radius(2.0).fill(pri_bg).center_y().child(bar(48.0, 3.5, pri))).child(el().w_full().h(13.0).px(6.0).center_y().child(bar(36.0, 3.5, fill2)))),
        "cascader" => row()
            .w(112.0)
            .h(62.0)
            .radius(4.0)
            .border(1.0, bdr2)
            .child(col().grow(1.0).padding(4.0).gap(4.0).border_sides([0.0, 1.0, 0.0, 0.0], bdr2).child(el().w_full().h(14.0).px(4.0).radius(2.0).fill(pri_bg).center_y().child(bar(28.0, 3.5, pri))).child(el().w_full().h(14.0).px(4.0).center_y().child(bar(24.0, 3.5, fill2))))
            .child(col().grow(1.0).padding(4.0).gap(4.0).child(el().w_full().h(14.0).px(4.0).radius(2.0).fill(pri_bg).center_y().child(bar(30.0, 3.5, pri))).child(el().w_full().h(14.0).px(4.0).center_y().child(bar(22.0, 3.5, fill2)))),
        "checkbox" => row()
            .gap(14.0)
            .center()
            .child(el().w(20.0).h(20.0).radius(4.0).fill(pri).center().child(AntIcon::new(&icons::CHECK).size(12.0).color(Color::WHITE).build(cx)))
            .child(el().w(20.0).h(20.0).radius(4.0).border(1.0, pri).center().child(el().w(10.0).h(10.0).radius(2.0).fill(pri)))
            .child(el().w(20.0).h(20.0).radius(4.0).border(1.0, bdr)),
        "color-picker" => row()
            .px(10.0)
            .h(34.0)
            .gap(8.0)
            .radius(6.0)
            .border(1.0, bdr)
            .center_y()
            .child(el().w(20.0).h(20.0).radius(4.0).fill(pri))
            .child(text("#1677FF").font(TextStyle::new(11.5, 500.0).mono()).color(theme.color_text_secondary)),
        "date-picker" | "calendar" => col()
            .w(106.0)
            .padding(6.0)
            .gap(5.0)
            .radius(5.0)
            .border(1.0, bdr2)
            .child(row().w_full().justify_between().center_y().child(bar(32.0, 4.0, pri)).child(AntIcon::new(&icons::CALENDAR).size(12.0).color(pri).build(cx)))
            .child(row().w_full().gap(4.0).children((0..4).map(|i| el().grow(1.0).h(14.0).radius(2.0).fill(if i == 1 { pri } else { fill3 }))))
            .child(row().w_full().gap(4.0).children((0..4).map(|i| el().grow(1.0).h(14.0).radius(2.0).fill(if i == 2 { pri_bg } else { fill3 })))),
        _ => col()
            .w(112.0)
            .gap(7.0)
            .child(row().gap(6.0).center_y().child(bar(22.0, 4.0, fill2)).child(el().grow(1.0).h(16.0).radius(3.0).border(1.0, bdr)))
            .child(row().gap(6.0).center_y().child(bar(22.0, 4.0, fill2)).child(el().grow(1.0).h(16.0).radius(3.0).border(1.0, pri)))
            .child(row().pl(28.0).child(el().w(44.0).h(16.0).radius(3.0).fill(pri))),
    }
}

#[inline(never)]
fn mini_entry_b(slug: &str, cx: &UiCtx, theme: &AntTheme) -> El {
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
        "input" => row()
            .w(114.0)
            .h(30.0)
            .px(10.0)
            .gap(6.0)
            .radius(5.0)
            .border(1.0, pri)
            .center_y()
            .child(bar(46.0, 4.5, theme.color_text_secondary))
            .child(el().w(1.5).h(14.0).fill(pri)),
        "input-number" => row()
            .w(98.0)
            .h(30.0)
            .pl(10.0)
            .radius(5.0)
            .border(1.0, bdr)
            .justify_between()
            .center_y()
            .child(text("42").font(theme.font_strong()).color(theme.color_text))
            .child(col().w(22.0).h_full().border_sides([0.0, 0.0, 0.0, 1.0], bdr2).center().gap(2.0).child(AntIcon::new(&icons::UP).size(8.0).color(theme.color_text_tertiary).build(cx)).child(AntIcon::new(&icons::DOWN).size(8.0).color(theme.color_text_tertiary).build(cx))),
        "mentions" => row()
            .w(110.0)
            .h(30.0)
            .px(8.0)
            .gap(4.0)
            .radius(5.0)
            .border(1.0, bdr)
            .center_y()
            .child(el().px(5.0).h(18.0).radius(3.0).fill(pri_bg).center().child(text("@ant").font(TextStyle::new(11.0, 500.0)).color(pri)))
            .child(bar(36.0, 4.0, fill2)),
        "radio" => row()
            .gap(16.0)
            .center()
            .child(el().w(20.0).h(20.0).radius(10.0).fill(pri).center().child(el().w(8.0).h(8.0).radius(4.0).fill(Color::WHITE)))
            .child(el().w(20.0).h(20.0).radius(10.0).border(1.5, bdr)),
        "rate" => row()
            .gap(4.0)
            .center()
            .children((0..5).map(|i| AntIcon::new(&icons::STAR_FILLED).size(17.0).color(if i < 4 { theme.warning.base } else { fill2 }).build(cx))),
        "slider" => row()
            .w(114.0)
            .center_y()
            .child(el().w(68.0).h(5.0).radius(2.5).fill(pri))
            .child(el().w(14.0).h(14.0).radius(7.0).fill(surf).border(2.5, pri))
            .child(el().grow(1.0).h(5.0).radius(2.5).fill(fill2)),
        "switch" => col()
            .gap(8.0)
            .center()
            .child(row().w(44.0).h(22.0).px(2.0).radius(11.0).fill(pri).justify_end().center_y().child(el().w(18.0).h(18.0).radius(9.0).fill(Color::WHITE)))
            .child(row().w(44.0).h(22.0).px(2.0).radius(11.0).fill(theme.color_text_quaternary).center_y().child(el().w(18.0).h(18.0).radius(9.0).fill(Color::WHITE))),
        "time-picker" => row()
            .w(104.0)
            .h(30.0)
            .px(10.0)
            .radius(5.0)
            .border(1.0, bdr)
            .justify_between()
            .center_y()
            .child(text("14:30:00").font(TextStyle::new(12.0, 500.0).mono()).color(theme.color_text))
            .child(AntIcon::new(&icons::CLOCK_CIRCLE).size(13.0).color(pri).build(cx)),
        "transfer" => row()
            .gap(6.0)
            .center()
            .child(col().w(40.0).h(56.0).padding(5.0).gap(4.0).radius(4.0).border(1.0, bdr2).child(bar(26.0, 4.0, pri)).child(bar(22.0, 4.0, fill2)))
            .child(col().gap(4.0).child(el().w(16.0).h(14.0).radius(3.0).fill(pri).center().child(AntIcon::new(&icons::RIGHT).size(9.0).color(Color::WHITE).build(cx))).child(el().w(16.0).h(14.0).radius(3.0).fill(fill3).center().child(AntIcon::new(&icons::LEFT).size(9.0).color(theme.color_text_tertiary).build(cx))))
            .child(col().w(40.0).h(56.0).padding(5.0).gap(4.0).radius(4.0).border(1.0, bdr2).child(bar(24.0, 4.0, pri))),
        _ => col()
            .w(108.0)
            .h(64.0)
            .radius(6.0)
            .fill(fill3)
            .border(1.0, pri_bdr)
            .border_dash(4.0, 3.0)
            .center()
            .gap(5.0)
            .child(AntIcon::new(&icons::INBOX).size(22.0).color(pri).build(cx))
            .child(bar(48.0, 4.0, fill2)),
    }
}
