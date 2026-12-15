//! Official Ant Design v6 `CodeBox` demo card, API & Design Token tables, and right-rail `Anchor`.

use std::cell::RefCell;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cursor, El, TextStyle, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::state::{GalleryShellLocale, GalleryState};

thread_local! {
    static DEMO_LIST_CAPTURE: RefCell<Option<Vec<(String, String, String)>>> = const { RefCell::new(None) };
}

/// Starts capturing `(slug, id, title)` from `render_doc_page` calls for `--list-demos`.
pub fn begin_demo_capture() {
    DEMO_LIST_CAPTURE.with(|cell| {
        *cell.borrow_mut() = Some(Vec::new());
    });
}

/// Finishes demo capture and returns the collected `(slug, id, title)` entries.
pub fn take_demo_capture() -> Vec<(String, String, String)> {
    DEMO_LIST_CAPTURE.with(|cell| cell.borrow_mut().take().unwrap_or_default())
}

/// Specification for one interactive `CodeBox` demonstration card on a component doc page.
pub struct CodeBoxSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub ribbon: Option<&'static str>,
    pub code: &'static str,
    pub demo: El,
}

impl CodeBoxSpec {
    pub fn new(
        id: &'static str,
        title: &'static str,
        description: &'static str,
        code: &'static str,
        demo: El,
    ) -> Self {
        Self {
            id,
            title,
            description,
            ribbon: None,
            code,
            demo,
        }
    }

    pub fn ribbon(mut self, version: &'static str) -> Self {
        self.ribbon = Some(version);
        self
    }
}

/// Renders one official Ant Design `CodeBox` (live demo + split title/desc + copy/`<>` toolbar + expandable Rust snippet).
#[inline(never)]
pub fn render_code_box(spec: CodeBoxSpec, s: &GalleryState, cx: &UiCtx) -> El {
    render_code_box_bound(spec, s, cx, None)
}

#[inline(never)]
fn render_code_box_bound(
    spec: CodeBoxSpec,
    s: &GalleryState,
    cx: &UiCtx,
    anchor_id: Option<&str>,
) -> El {
    let theme = cx.theme();
    let expanded = s.expanded_code.iter().any(|x| x == spec.id);
    let id_for_code = spec.id;
    let code_for_copy = spec.code;
    let sel_tint = theme.primary.base.alpha(0.22);
    let narrow = theme.screens().is_mobile();
    let pad_x = if narrow { 14.0 } else { 24.0 };

    // 1. Live Interactive Component Demo Stage (matching Ant Design `.code-box-demo` responsive padding)
    let stage = col()
        .w_full()
        .min_w(0.0)
        .px(pad_x)
        .pt(if narrow { 20.0 } else { 42.0 })
        .pb(if narrow { 24.0 } else { 50.0 })
        .gap(12.0)
        .clip_x()
        .child(spec.demo);

    // 2. Horizontal Split Line + Bold Title + Chinese Paradigm Description (selectable)
    let meta_block = col()
        .w_full()
        .min_w(0.0)
        .selection_group(true)
        .px(pad_x)
        .pt(16.0)
        .pb(14.0)
        .gap(8.0)
        .border_sides([1.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(
                    text(spec.title)
                        .font(theme.font_strong())
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(AntIcon::new(&icons::EDIT).size(12.0).color(theme.color_text_tertiary).build(cx)),
        )
        .child(
            text(spec.description)
                .font(theme.font_base())
                .color(theme.color_text_secondary)
                .selectable(true)
                .selection_color(sel_tint)
                .wrap(),
        );

    // 3. Bottom Action Toolbar (Copy snippet to OS clipboard + `<>` Toggle Rust source)
    let copy_btn = el()
        .key(format!("cb-copy-{}", spec.id))
        .role("button")
        .label(format!("复制 {} 代码", spec.title))
        .help("复制代码")
        .w(26.0)
        .h(26.0)
        .radius(4.0)
        .center()
        .hover_fill(theme.color_fill_tertiary)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .on_press(move |st: &mut GalleryState, tx: &mut rune::Tx| {
            tx.copy(code_for_copy.to_owned());
            st.copied_count += 1;
            st.feedback.message.success("代码已复制到剪贴板");
        })
        .child(AntIcon::new(&icons::COPY).size(14.0).color(theme.color_text_tertiary).build(cx));

    let code_fg = if expanded {
        theme.primary.base
    } else {
        theme.color_text_tertiary
    };
    let toggle_btn = el()
        .key(format!("cb-code-{}", spec.id))
        .role("button")
        .label(format!("展开或收起 {} 代码", spec.title))
        .help(if expanded { "收起代码" } else { "显示代码" })
        .w(26.0)
        .h(26.0)
        .radius(4.0)
        .center()
        .fill(if expanded { theme.primary.bg } else { rune::Color::TRANSPARENT })
        .hover_fill(theme.color_fill_tertiary)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .on_press(move |st: &mut GalleryState| st.toggle_code(id_for_code))
        .child(AntIcon::new(&icons::CODE).size(14.0).color(code_fg).build(cx));

    let toolbar = row()
        .w_full()
        .h(40.0)
        .center()
        .gap(16.0)
        .child(copy_btn)
        .child(toggle_btn);

    let mut card = col()
        .key(format!("cb-{}", spec.id))
        .w_full()
        .min_w(0.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_container)
        .border(1.0, theme.color_border_secondary)
        .child(stage)
        .child(meta_block)
        .child(toolbar);

    if expanded {
        let mono_font = TextStyle::new(12.5, 400.0).lh(20.0).mono();
        card = card.child(
            col()
                .key(format!("cb-src-{}", spec.id))
                .w_full()
                .selection_group(true)
                .trailing_space_on_double_click(false)
                .px(24.0)
                .py(16.0)
                .gap(8.0)
                .fill(theme.color_fill_quaternary)
                .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary)
                .corners([0.0, 0.0, theme.border_radius_lg, theme.border_radius_lg])
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .child(text("Rust (antd-rune)").font(theme.font_sm()).color(theme.color_text_tertiary))
                        .child(Tag::new("SAFE RUST").preset(PresetColor::Blue).bordered(false).build(cx)),
                )
                .child(
                    text(spec.code)
                        .font(mono_font)
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint)
                        .wrap(),
                ),
        );
    }

    if let Some(aid) = anchor_id {
        card = Anchor::bind_target_tx(
            cx,
            aid,
            format!("cb-{}", spec.id),
            card,
            |st: &mut GalleryState, k, _| st.active_anchor = k.to_owned(),
        );
    }

    if let Some(ver) = spec.ribbon {
        BadgeRibbon::new(ver, card).build(cx).key(format!("cb-rib-{}", spec.id))
    } else {
        card
    }
}

/// One row in a component's `"API"` reference `Table`.
#[derive(Clone)]
pub struct ApiRow {
    pub prop: &'static str,
    pub desc: &'static str,
    pub ty: &'static str,
    pub default: &'static str,
}

impl ApiRow {
    pub const fn new(prop: &'static str, desc: &'static str, ty: &'static str, default: &'static str) -> Self {
        Self { prop, desc, ty, default }
    }
}

/// One row in a component's `"主题变量 (Design Token)"` `Table`.
#[derive(Clone)]
pub struct TokenRow {
    pub name: &'static str,
    pub desc: &'static str,
    pub ty: &'static str,
    pub default: &'static str,
}

impl TokenRow {
    pub const fn new(name: &'static str, desc: &'static str, ty: &'static str, default: &'static str) -> Self {
        Self { name, desc, ty, default }
    }
}

/// Renders the complete official Ant Design v6 per-component documentation page with right-side `Anchor`.
pub fn render_doc_page(
    meta: &ComponentMeta,
    s: &GalleryState,
    cx: &UiCtx,
    two_col: bool,
    demos: Vec<CodeBoxSpec>,
    api_rows: Vec<ApiRow>,
    token_rows: Vec<TokenRow>,
) -> El {
    let theme = cx.theme();
    let shell_loc = cx.locale_ext::<GalleryShellLocale>();
    let captured = DEMO_LIST_CAPTURE.with(|cell| {
        if let Some(buf) = cell.borrow_mut().as_mut() {
            for d in &demos {
                buf.push((meta.slug.to_owned(), d.id.to_owned(), d.title.to_owned()));
            }
            true
        } else {
            false
        }
    });
    if captured {
        return el();
    }

    if let Some(iso_id) = &s.isolate_demo {
        let matched = demos.into_iter().find(|d| d.id == iso_id.as_str());
        let inner = match matched {
            Some(spec) => spec.demo,
            None => text(format!("Demo `{}` / `{}` not found", meta.slug, iso_id))
                .font(theme.font_base())
                .color(theme.error.base),
        };
        return col()
            .key("parity-root")
            .w_full()
            .h_full()
            .min_w(0.0)
            .min_h(0.0)
            .px(24.0)
            .py(24.0)
            .fill(theme.color_bg_container)
            .scroll(rune::ScrollSpec { stick_bottom: false })
            .child(inner);
    }

    let demo_links: Vec<AnchorLink> = demos
        .iter()
        .map(|d| AnchorLink::new(format!("anc-{}", d.id), short_toc_label(d.title), format!("cb-{}", d.id)))
        .collect();
    let demo_ids: Vec<&'static str> = demos.iter().map(|d| d.id).collect();
    let all_expanded = !demo_ids.is_empty()
        && demo_ids
            .iter()
            .all(|id| s.expanded_code.iter().any(|x| x == id));

    let anchor_id = format!("doc-anchor-{}", meta.slug);
    let toc_links = vec![
        AnchorLink::new("when-to-use", shell_loc.when_to_use, "sec-when-to-use"),
        AnchorLink::new("demos", shell_loc.code_demos, "sec-demos").children(demo_links),
        AnchorLink::new("api", "API", "sec-api"),
        AnchorLink::new("tokens", shell_loc.theme_tokens, "sec-tokens"),
    ];
    let sel_tint = theme.primary.base.alpha(0.22);
    let scr = theme.screens();
    let show_toc = scr.xl;
    let use_two_col = two_col && demos.len() > 1 && scr.width >= 1120.0;
    let compact_tbl = scr.width < 900.0;

    // Title Header + Concise Summary (selectable)
    let mut title_row = row()
        .key("gal-doc-top")
        .w_full()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            text(format!("{} {}", meta.en, meta.zh))
                .font(TextStyle::new(if scr.is_mobile() { 24.0 } else { 30.0 }, 600.0).lh(if scr.is_mobile() { 32.0 } else { 38.0 }))
                .color(theme.color_text)
                .selectable(true)
                .selection_color(sel_tint),
        );
    if let Some(ver) = meta.version_tag {
        let ver_lbl = if ver.bytes().next().is_some_and(|b| b.is_ascii_digit()) {
            format!("v{ver}")
        } else {
            ver.to_owned()
        };
        title_row = title_row.child(Tag::new(ver_lbl).color(TagColor::Success).build(cx));
    }

    let header_sec = col()
        .w_full()
        .gap(14.0)
        .child(title_row)
        .child(
            text(meta.summary)
                .font(theme.font_base())
                .color(theme.color_text)
                .selectable(true)
                .selection_color(sel_tint)
                .wrap(),
        );

    // "何时使用" Section
    let bullets = col().w_full().gap(10.0).children(meta.when_to_use.iter().map(|line| {
        row()
            .w_full()
            .gap(10.0)
            .items_start()
            .child(
                el().pt(8.0).child(
                    el().w(5.0)
                        .h(5.0)
                        .radius(2.5)
                        .border(1.0, theme.color_text_tertiary),
                ),
            )
            .child(
                text(*line)
                    .grow(1.0)
                    .min_w(0.0)
                    .font(theme.font_base())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            )
    }));

    let when_sec = Anchor::bind_target_tx(
        cx,
        &anchor_id,
        "sec-when-to-use",
        col()
            .key("sec-when-to-use")
            .w_full()
            .pt(8.0)
            .gap(14.0)
            .child(
                text(shell_loc.when_to_use)
                    .font(TextStyle::new(24.0, 500.0).lh(32.0))
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint),
            )
            .child(bullets),
        |st: &mut GalleryState, k, _| st.active_anchor = k.to_owned(),
    );

    // "代码演示" Header + Expand-All Button + 2-Col / 1-Col CodeBox Grid
    let expand_all_btn = el()
        .key(format!("doc-expand-all-{}", meta.slug))
        .role("button")
        .label("展开或收起全部代码")
        .w(28.0)
        .h(28.0)
        .radius(4.0)
        .center()
        .fill(if all_expanded { theme.primary.bg } else { rune::Color::TRANSPARENT })
        .hover_fill(theme.color_fill_tertiary)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .on_press(move |st: &mut GalleryState| {
            let currently_all = demo_ids.iter().all(|id| st.expanded_code.iter().any(|x| x == id));
            if currently_all {
                st.expanded_code.retain(|x| !demo_ids.contains(&x.as_str()));
            } else {
                for id in &demo_ids {
                    if !st.expanded_code.iter().any(|x| x == id) {
                        st.expanded_code.push((*id).to_owned());
                    }
                }
            }
        })
        .child(
            AntIcon::new(&icons::CODE)
                .size(15.0)
                .color(if all_expanded { theme.primary.base } else { theme.color_text_secondary })
                .build(cx),
        );

    let demos_grid = if use_two_col {
        let mut left_col = col().key(format!("demos-left-{}", meta.slug)).w_full().min_w(0.0).gap(16.0);
        let mut right_col = col().key(format!("demos-right-{}", meta.slug)).w_full().min_w(0.0).gap(16.0);
        for (idx, spec) in demos.into_iter().enumerate() {
            let box_el = render_code_box_bound(spec, s, cx, Some(&anchor_id));
            if idx % 2 == 0 {
                left_col = left_col.child(box_el);
            } else {
                right_col = right_col.child(box_el);
            }
        }
        Row::new()
            .key(format!("demos-grid-2c-{}", meta.slug))
            .gutter(12.0, 16.0)
            .col(Col::new(12, left_col))
            .col(Col::new(12, right_col))
            .build(cx)
    } else {
        col()
            .key(format!("demos-grid-1c-{}", meta.slug))
            .w_full()
            .gap(16.0)
            .children(demos.into_iter().map(|spec| render_code_box_bound(spec, s, cx, Some(&anchor_id))))
    };

    let demos_sec = Anchor::bind_target_tx(
        cx,
        &anchor_id,
        "sec-demos",
        col()
            .key("sec-demos")
            .w_full()
            .pt(8.0)
            .gap(16.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .child(
                        text(shell_loc.code_demos)
                            .font(TextStyle::new(24.0, 500.0).lh(32.0))
                            .color(theme.color_text)
                            .selectable(true)
                            .selection_color(sel_tint),
                    )
                    .child(expand_all_btn),
            )
            .child(demos_grid),
        |st: &mut GalleryState, k, _| st.active_anchor = k.to_owned(),
    );

    // "API" Table (fully selectable & copyable across cells/rows per `.component-api-table`)
    let type_fg = if theme.dark { hex(0xF759AB) } else { hex(0xC41D7F) };
    let (api_w_prop, api_w_desc, api_w_ty, api_w_def) = if compact_tbl {
        (ColumnWidth::Flex(1.2), ColumnWidth::Flex(2.0), ColumnWidth::Flex(1.3), ColumnWidth::Flex(0.9))
    } else {
        (ColumnWidth::Fixed(196.0), ColumnWidth::Flex(2.0), ColumnWidth::Flex(1.3), ColumnWidth::Fixed(128.0))
    };
    let api_table = Table::new(
        format!("api-tbl-{}", meta.slug),
        vec![
            TableColumn::custom("prop", "属性", api_w_prop, move |r: &ApiRow, _, cell_cx| {
                text(r.prop)
                    .font(TextStyle::new(13.0, 600.0).mono())
                    .color(cell_cx.theme().color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .trailing_space_on_double_click(false)
                    .wrap()
            }),
            TableColumn::custom("desc", "说明", api_w_desc, move |r: &ApiRow, _, cell_cx| {
                let th = cell_cx.theme();
                text(r.desc)
                    .font(th.font_base())
                    .color(th.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap()
            }),
            TableColumn::custom("ty", "类型", api_w_ty, move |r: &ApiRow, _, _| {
                text(r.ty)
                    .font(TextStyle::new(12.5, 500.0).mono())
                    .color(type_fg)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .trailing_space_on_double_click(false)
                    .wrap()
            }),
            TableColumn::custom("def", "默认值", api_w_def, move |r: &ApiRow, _, cell_cx| {
                let th = cell_cx.theme();
                if compact_tbl {
                    text(r.default)
                        .font(TextStyle::new(12.0, 400.0).mono())
                        .color(th.color_text_secondary)
                        .selectable(true)
                        .selection_color(sel_tint)
                        .wrap()
                } else {
                    Text::new(r.default).code(true).build(cell_cx)
                }
            }),
        ],
        &api_rows,
        |r| r.prop.into(),
    )
    .size(if compact_tbl { ComponentSize::Small } else { ComponentSize::Middle })
    .build(cx);

    let api_sec = Anchor::bind_target_tx(
        cx,
        &anchor_id,
        "sec-api",
        col()
            .key("sec-api")
            .w_full()
            .pt(16.0)
            .gap(12.0)
            .child(
                text("API")
                    .font(TextStyle::new(24.0, 500.0).lh(32.0))
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint),
            )
            .child(
                text("通用构建器属性参考 Ant Design v6 规范，通过链式方法配置并调用 .build(&cx) 生成 GPU 节点（支持鼠标拖选与 Ctrl+C 复制）。")
                    .font(theme.font_base())
                    .color(theme.color_text_secondary)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            )
            .child(api_table),
        |st: &mut GalleryState, k, _| st.active_anchor = k.to_owned(),
    );

    // "主题变量 (Design Token)" Table (fully selectable & copyable)
    let (tok_w_name, tok_w_desc, tok_w_ty, tok_w_def) = if compact_tbl {
        (ColumnWidth::Flex(1.3), ColumnWidth::Flex(1.8), ColumnWidth::Flex(0.9), ColumnWidth::Flex(1.0))
    } else {
        (ColumnWidth::Fixed(204.0), ColumnWidth::Flex(1.8), ColumnWidth::Fixed(136.0), ColumnWidth::Fixed(164.0))
    };
    let token_table = Table::new(
        format!("tok-tbl-{}", meta.slug),
        vec![
            TableColumn::custom("name", "Token 名称", tok_w_name, move |r: &TokenRow, _, cell_cx| {
                let th = cell_cx.theme();
                if compact_tbl {
                    text(r.name)
                        .font(TextStyle::new(12.0, 500.0).mono())
                        .color(th.color_text)
                        .selectable(true)
                        .selection_color(sel_tint)
                        .wrap()
                } else {
                    Text::new(r.name).code(true).build(cell_cx)
                }
            }),
            TableColumn::custom("desc", "描述", tok_w_desc, move |r: &TokenRow, _, cell_cx| {
                let th = cell_cx.theme();
                text(r.desc)
                    .font(th.font_base())
                    .color(th.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap()
            }),
            TableColumn::custom("ty", "类型", tok_w_ty, move |r: &TokenRow, _, _| {
                text(r.ty)
                    .font(TextStyle::new(12.5, 500.0).mono())
                    .color(type_fg)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .trailing_space_on_double_click(false)
                    .wrap()
            }),
            TableColumn::custom("def", "默认值", tok_w_def, move |r: &TokenRow, _, cell_cx| {
                let th = cell_cx.theme();
                text(r.default)
                    .font(TextStyle::new(12.5, 400.0).mono())
                    .color(th.color_text_secondary)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .trailing_space_on_double_click(false)
                    .wrap()
            }),
        ],
        &token_rows,
        |r| r.name.into(),
    )
    .size(if compact_tbl { ComponentSize::Small } else { ComponentSize::Middle })
    .build(cx);

    let token_sec = Anchor::bind_target_tx(
        cx,
        &anchor_id,
        "sec-tokens",
        col()
            .key("sec-tokens")
            .w_full()
            .pt(16.0)
            .pb(36.0)
            .gap(12.0)
            .child(
                text(shell_loc.theme_tokens)
                    .font(TextStyle::new(24.0, 500.0).lh(32.0))
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint),
            )
            .child(token_table),
        |st: &mut GalleryState, k, _| st.active_anchor = k.to_owned(),
    );

    let main_col = col()
        .grow(1.0)
        .min_w(0.0)
        .selection_group(true)
        .gap(24.0)
        .child(header_sec)
        .child(when_sec)
        .child(demos_sec)
        .child(api_sec)
        .child(token_sec);

    if show_toc {
        // Right-side Sticky Vertical Anchor TOC matching `.dumi/theme/slots/Content/DocAnchor.tsx` (`>= 1200px`)
        let toc = col()
            .key(format!("doc-toc-{}", meta.slug))
            .w(152.0)
            .pl(4.0)
            .pr(12.0)
            .pt(4.0)
            .sticky_top(20.0)
            .child(
                Anchor::new(anchor_id, s.active_anchor.clone(), toc_links)
                    .affix(false)
                    .show_ink_in_fixed(true)
                    .target_offset(16.0)
                    .on_click(|st: &mut GalleryState, k, _| st.active_anchor = k.to_owned())
                    .build(cx),
            );
        row()
            .key(format!("doc-page-{}", meta.slug))
            .w_full()
            .min_w(0.0)
            .items_start()
            .gap(32.0)
            .child(main_col)
            .child(toc)
    } else {
        Anchor::sync_links(cx, anchor_id, &s.active_anchor, &toc_links, 16.0, 5.0);
        main_col.key(format!("doc-page-{}", meta.slug)).w_full()
    }
}

fn short_toc_label(title: &str) -> String {
    let count = title.chars().count();
    if count <= 8 {
        title.to_owned()
    } else {
        let prefix: String = title.chars().take(7).collect();
        format!("{prefix}...")
    }
}
