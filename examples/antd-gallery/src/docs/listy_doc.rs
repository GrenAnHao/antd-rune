//! Standalone Ant Design v6.7.3 documentation page for `Listy`
//! (existing demos + all 6 official mapped demos: basic, virtual, horizontal, rich, drag-sorting, infinite).

use antd_rune::data_display::list_listy::{Listy, array_move};
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct ListyDocLocal {
    row_hoverable: bool,
    drag_items: Vec<(usize, String)>,
    infinite_count: usize,
}

impl Default for ListyDocLocal {
    fn default() -> Self {
        Self {
            row_hoverable: true,
            drag_items: (0..12).map(|i| (i, format!("Draggable Row #{i}"))).collect(),
            infinite_count: 30,
        }
    }
}

pub fn doc_listy(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let loc = read_doc::<ListyDocLocal>(cx, "listy");

    let avatar_palette = [
        hex(0xF56A00),
        hex(0x7265E6),
        hex(0xFFBF00),
        hex(0x00A2AE),
    ];

    // 1. Existing 10k virtual + rowHoverable demo
    let d_virtual_10k = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Switch::new("listy-hover-sw", loc.row_hoverable)
                        .on_change(|st: &mut GalleryState| {
                            mutate_doc::<ListyDocLocal>(st, "listy", "listy", |l| {
                                l.row_hoverable = !l.row_hoverable;
                            });
                        })
                        .build(cx),
                )
                .child(
                    text("rowHoverable")
                        .font(theme.font_sm())
                        .color(theme.color_text_secondary),
                ),
        )
        .child(
            Listy::<GalleryState>::new(
                "listy-doc-10k",
                10_000,
                36.0,
                216.0,
                |_, i| format!("vr-{i}").into(),
                |_, i| {
                    let t = AntTheme::light();
                    row()
                        .w_full()
                        .h(36.0)
                        .px(16.0)
                        .center_y()
                        .justify_between()
                        .child(text(format!("Event #{i:05} — GPU pipeline tick")).font(t.font_base()).color(t.color_text))
                        .child(
                            text(format!("{} ms", (i % 14) + 1))
                                .font(t.font_tabular(t.font_size_sm))
                                .color(t.color_text_tertiary),
                        )
                },
            )
            .bordered(true)
            .row_hoverable(loc.row_hoverable)
            .header(text("10,000 Virtual Rows").font(theme.font_strong()).color(theme.color_text))
            .build(cx),
        );

    // 2. listy-basic
    let d_basic = Listy::<GalleryState>::new(
        "listy-doc-basic",
        20,
        46.0,
        360.0,
        |_, i| format!("lb-{i}").into(),
        |_, i| {
            row()
                .w_full()
                .h(46.0)
                .px(16.0)
                .center_y()
                .child(text(format!("Item {i}")))
        },
    )
    .build(cx);

    // 3. listy-virtual (10k clean)
    let d_virtual = Listy::<GalleryState>::new(
        "listy-doc-virt",
        10_000,
        46.0,
        360.0,
        |_, i| format!("lv-{i}").into(),
        |_, i| {
            row()
                .w_full()
                .h(46.0)
                .px(16.0)
                .center_y()
                .child(text(format!("Item {i}")))
        },
    )
    .build(cx);

    // 4. listy-horizontal + sticky groups (`listy/demo/horizontal.tsx`)
    let d_horizontal = Listy::<GalleryState>::new(
        "listy-doc-horiz",
        200,
        46.0,
        360.0,
        |_, i| format!("lh-{i}").into(),
        |_, i| {
            let status_txt = if i % 2 == 1 { "Active" } else { "Inactive" };
            let status_bg = if i % 2 == 1 {
                rgba(82, 196, 26, 0.14)
            } else {
                rgba(0, 0, 0, 0.05)
            };
            let status_fg = if i % 2 == 1 {
                hex(0x389E0D)
            } else {
                hex(0x595959)
            };
            row()
                .h(46.0)
                .px(16.0)
                .gap(16.0)
                .center_y()
                .child(el().w(96.0).child(text(format!("User {i}"))))
                .child(el().w(200.0).child(text(format!("user.{i}@ant.design"))))
                .child(
                    el().w(440.0).child(text(format!(
                        "No. {i} Zhongshan Road, Xihu District, Hangzhou, Zhejiang"
                    ))),
                )
                .child(
                    el().px(8.0)
                        .py(2.0)
                        .radius(4.0)
                        .fill(status_bg)
                        .child(text(status_txt).color(status_fg)),
                )
        },
    )
    .scroll_width(920.0)
    .sticky(true)
    .group(
        |_, i| format!("{}", i / 50),
        |gk| {
            let g: usize = gk.parse().unwrap_or(0);
            format!("User {} - {}", g * 50, g * 50 + 49)
        },
    )
    .build(cx);

    // 5. listy-rich (`listy/demo/rich.tsx`)
    let users = ["Olivia", "Liam", "Emma", "Noah", "Ava", "Ethan"];
    let msgs = [
        "commented on your merge request",
        "invited you to the quarterly planning review",
        "mentioned you in the design review thread",
        "assigned you a task due next Monday",
        "starred the report you shared yesterday",
        "requested changes on the cache layer",
    ];
    let rich_strong = theme.font_strong();
    let rich_base = theme.font_base();
    let rich_text = theme.color_text;
    let rich_muted = theme.color_text_tertiary;
    let d_rich = Listy::<GalleryState>::new(
        "listy-doc-rich",
        12,
        72.0,
        360.0,
        |_, i| format!("lrich-{i}").into(),
        move |_, i| {
            let u = users[i % users.len()];
            let m = msgs[i % msgs.len()];
            let c = avatar_palette[i % avatar_palette.len()];
            row()
                .w_full()
                .h(72.0)
                .px(16.0)
                .gap(12.0)
                .center_y()
                .child(
                    el().w(32.0)
                        .h(32.0)
                        .radius(16.0)
                        .fill(c)
                        .center()
                        .child(text(&u[..1]).font(rich_base).color(rune::Color::WHITE)),
                )
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(4.0)
                        .child(
                            row()
                                .w_full()
                                .justify_between()
                                .child(text(u).font(rich_strong).color(rich_text))
                                .child(
                                    text(format!("{:02}:{:02}", (8 + i) % 24, (i * 17) % 60))
                                        .font(rich_base)
                                        .color(rich_muted),
                                ),
                        )
                        .child(text(m).font(rich_base).color(rich_muted).truncate()),
                )
        },
    )
    .build(cx);

    // 6. listy-group (existing + sticky upgrade)
    let names = [
        "Aaron Baker",
        "Alice Adams",
        "Bella Carter",
        "Brian Diaz",
        "Chloe Evans",
        "Colin Foster",
        "Daisy Garcia",
        "David Hayes",
    ];
    let d_group = Listy::<GalleryState>::new(
        "listy-doc-grp",
        names.len(),
        46.0,
        360.0,
        |_, i| format!("lg-{i}").into(),
        move |_, i| {
            let nm = names[i];
            let grp_idx = (nm.as_bytes()[0].saturating_sub(b'A')) as usize;
            row()
                .w_full()
                .h(46.0)
                .px(16.0)
                .gap(12.0)
                .center_y()
                .child(
                    el().w(24.0)
                        .h(24.0)
                        .radius(12.0)
                        .fill(avatar_palette[grp_idx % avatar_palette.len()])
                        .center()
                        .child(text(&nm[..1]).color(rune::Color::WHITE)),
                )
                .child(text(nm))
        },
    )
    .sticky(true)
    .group(
        move |_, i| names[i][..1].to_owned(),
        |letter| letter.to_owned(),
    )
    .build(cx);

    // 7. listy-drag-sorting (`listy/demo/drag-sorting.tsx`)
    let drag_items = loc.drag_items.clone();
    let d_drag = Listy::<GalleryState>::new(
        "listy-doc-drag",
        drag_items.len(),
        36.0,
        220.0,
        |st, i| {
            let loc_s = st
                .store
                .get::<ListyDocLocal>("doc/listy", "listy")
                .unwrap_or_default();
            format!("ldr-{}", loc_s.drag_items[i].0).into()
        },
        |st, i| {
            let loc_s = st
                .store
                .get::<ListyDocLocal>("doc/listy", "listy")
                .unwrap_or_default();
            row()
                .w_full()
                .h(36.0)
                .px(10.0)
                .center_y()
                .child(text(loc_s.drag_items[i].1.clone()))
        },
    )
    .drag_handle(true)
    .on_reorder(|st: &mut GalleryState, from, to, _| {
        mutate_doc::<ListyDocLocal>(st, "listy", "listy", |l| {
            array_move(&mut l.drag_items, from, to);
        });
    })
    .build(cx);

    // 8. listy-infinite (`listy/demo/infinite.tsx`)
    let inf_n = loc.infinite_count;
    let d_infinite = col()
        .w_full()
        .gap(8.0)
        .child(
            Listy::<GalleryState>::new(
                "listy-doc-inf",
                inf_n,
                34.0,
                210.0,
                |_, i| format!("linf-{i}").into(),
                |_, i| {
                    row()
                        .w_full()
                        .h(34.0)
                        .px(16.0)
                        .center_y()
                        .child(text(format!("Streamed Item {i}")))
                },
            )
            .on_scroll_end(|st: &mut GalleryState| {
                mutate_doc::<ListyDocLocal>(st, "listy", "listy", |l| {
                    if l.infinite_count < 120 {
                        l.infinite_count += 20;
                    }
                });
            })
            .build(cx),
        )
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    text(format!("{inf_n} items loaded"))
                        .font(theme.font_sm())
                        .color(theme.color_text_tertiary),
                )
                .child(
                    Button::new("Load +20")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| {
                            mutate_doc::<ListyDocLocal>(st, "listy", "listy", |l| {
                                l.infinite_count = (l.infinite_count + 20).min(120);
                            });
                        })
                        .build(cx),
                ),
        );

    render_doc_page(
        meta,
        s,
        cx,
        false,
        vec![
            CodeBoxSpec::new("listy-10k", "10,000 行 GPU 虚拟滚动与行悬浮开关", "支持 rowHoverable 动态开关与海量列表 O(1) 可视区挂载。", "Listy::<S>::new(\"listy\", 10_000, 36.0, 216.0, rk, rr).row_hoverable(true).build(cx)", d_virtual_10k).ribbon("6.7.0"),
            CodeBoxSpec::new("listy-basic", "基本用法", "基础虚拟列表容器与边框展示。", "Listy::<S>::new(\"listy-basic\", 24, 36.0, 200.0, rk, rr).build(cx)", d_basic),
            CodeBoxSpec::new("listy-virtual", "大数据虚拟滚动 (Virtual)", "仅渲染可视视口及其 overscan 缓冲行。", "Listy::<S>::new(\"listy-virt\", 10_000, 34.0, 220.0, rk, rr).build(cx)", d_virtual),
            CodeBoxSpec::new("listy-horizontal", "横向滚动与粘性分组 (Horizontal + Sticky)", "配置 scroll_width(920.0) 开启双向滚动并配合 group + sticky 吸顶分组头。", "Listy::<S>::new(...).scroll_width(920.0).sticky(true).group(...).build(cx)", d_horizontal),
            CodeBoxSpec::new("listy-rich", "富内容列表项 (Rich)", "支持头像、多行文本与时间戳排版。", "Listy::<S>::new(\"listy-rich\", 12, 64.0, 240.0, rk, rr).build(cx)", d_rich),
            CodeBoxSpec::new("listy-group", "分组吸顶列表 (Group + Sticky)", "按首字母自动分组，滚动跨组时吸顶标题实时切换。", "Listy::<S>::new(...).sticky(true).group(key_fn, title_fn).build(cx)", d_group),
            CodeBoxSpec::new("listy-drag-sorting", "虚拟列表拖拽排序", "集成 HolderOutlined 拖拽手柄与 Escape 回滚重排。", "Listy::<S>::new(...).drag_handle(true).on_reorder(...).build(cx)", d_drag),
            CodeBoxSpec::new("listy-infinite", "无限滚动追加 (Infinite)", "滚动到底部触发 on_scroll_end 增量加载。", "Listy::<S>::new(...).on_scroll_end(...).build(cx)", d_infinite),
        ],
        vec![
            ApiRow::new("scroll_width", "开启双向滚动的内部最小宽度", "Option<f32>", "None"),
            ApiRow::new("group / sticky", "分组键与标题渲染以及吸顶头部开关", "ListyGroupSpec / bool", "None / false"),
            ApiRow::new("drag_handle / on_reorder", "手柄拖拽排序与重排回调", "bool / Fn", "false"),
            ApiRow::new("on_scroll_end", "滚动触底追加加载触发器", "Fn(&mut S)", "None"),
            ApiRow::new("parts", "子部件扩展插槽 (ListyPart)", "PartModifiers<ListyPart>", "默认空"),
        ],
        vec![
            TokenRow::new("colorFillTertiary", "rowHoverable 悬停背景色", "Color", "rgba(0,0,0,0.04)"),
            TokenRow::new("colorFillAlter", "头尾与分组标题背景色", "Color", "rgba(0,0,0,0.02)"),
        ],
    )
}
