//! Standalone Ant Design v6.7.3 documentation page for `List`
//! (existing demos + all 10 official mapped demos: basic, pagination, grid, responsive,
//! infinite-load, drag-sorting, drag-sorting-handler, grid-drag-sorting,
//! grid-drag-sorting-handler, virtual-list).

use antd_rune::data_display::list_listy::{
    List, ListGrid, ListItem, ListLayout, array_move,
};
use antd_rune::prelude::*;
use rune::{Cursor, El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct ListDocLocal {
    simple_size: ComponentSize,
    simple_loading: bool,
    likes: [u32; 3],
    page_pos: usize,
    infinite_count: usize,
    drag_items: Vec<String>,
    drag_h_items: Vec<String>,
    grid_drag_items: Vec<String>,
    grid_drag_h_items: Vec<String>,
}

impl Default for ListDocLocal {
    fn default() -> Self {
        Self {
            simple_size: ComponentSize::Small,
            simple_loading: false,
            likes: [156, 89, 214],
            page_pos: 1,
            infinite_count: 10,
            drag_items: (1..=5).map(|i| format!("Racing news item #{i}")).collect(),
            drag_h_items: (1..=5).map(|i| format!("Handle item #{i}")).collect(),
            grid_drag_items: (1..=6).map(|i| format!("Grid Card {i}")).collect(),
            grid_drag_h_items: (1..=6).map(|i| format!("Card Handle {i}")).collect(),
        }
    }
}

pub fn doc_list(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let loc = read_doc::<ListDocLocal>(cx, "list");
    let primary_text_col = theme.primary.base;

    // 1. Existing simple/size/loading demo
    let simple_items = vec![
        ListItem::new("Racing car sprays burning fuel into crowd."),
        ListItem::new("Japanese princess to wed commoner."),
        ListItem::new("Australian walks 100km after outback crash."),
    ];
    let d_simple = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("Small")
                        .key("list-sz-sm")
                        .size(ComponentSize::Small)
                        .primary()
                        .on_press(|st: &mut GalleryState| {
                            mutate_doc::<ListDocLocal>(st, "list", "list", |l| {
                                l.simple_size = ComponentSize::Small;
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Middle")
                        .key("list-sz-md")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| {
                            mutate_doc::<ListDocLocal>(st, "list", "list", |l| {
                                l.simple_size = ComponentSize::Middle;
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Large")
                        .key("list-sz-lg")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| {
                            mutate_doc::<ListDocLocal>(st, "list", "list", |l| {
                                l.simple_size = ComponentSize::Large;
                            });
                        })
                        .build(cx),
                )
                .child(
                    Switch::new("list-load-sw", loc.simple_loading)
                        .on_change(|st: &mut GalleryState| {
                            mutate_doc::<ListDocLocal>(st, "list", "list", |l| {
                                l.simple_loading = !l.simple_loading;
                            });
                        })
                        .build(cx),
                )
                .child(
                    text("Loading 遮罩")
                        .font(theme.font_sm())
                        .color(theme.color_text_secondary),
                ),
        )
        .child(
            List::new(simple_items)
                .key("list-doc-simple")
                .bordered(true)
                .size(loc.simple_size)
                .loading(loc.simple_loading)
                .header(text("Header").font(theme.font_strong()).color(theme.color_text))
                .footer(
                    text("Footer")
                        .font(theme.font_sm())
                        .color(theme.color_text_tertiary),
                )
                .build(cx),
        );

    // 2. Existing meta/actions demo
    let d_meta = List::new(vec![
        ListItem::new("Ant Design Title 1")
            .avatar(Avatar::text("A").bg(hex(0x1677FF)).size(AvatarSize::Default).build(cx))
            .description("Ant Design, a design language for background applications, is refined by Ant UED Team.")
            .action(text("Edit").font(theme.font_sm()).color(primary_text_col).cursor(Cursor::Pointer))
            .action(text("More").font(theme.font_sm()).color(primary_text_col).cursor(Cursor::Pointer)),
        ListItem::new("Ant Design Title 2")
            .avatar(Avatar::text("B").bg(hex(0x52C41A)).size(AvatarSize::Default).build(cx))
            .description("GPU-accelerated native component primitives with zero-layout-shift motion.")
            .action(text("Edit").font(theme.font_sm()).color(primary_text_col).cursor(Cursor::Pointer)),
    ])
    .key("list-doc-meta")
    .bordered(true)
    .build(cx);

    // 3. Existing vertical layout demo
    let v_items: Vec<ListItem> = [
        ("ant design part 0", "Ant Design, a design language for background applications."),
        ("ant design part 1", "High-performance GPU pipeline with crisp pixel parity."),
        ("ant design part 2", "Clean composition for complex desktop tables & feeds."),
    ]
    .iter()
    .enumerate()
    .map(|(idx, (title, body_txt))| {
        let count = loc.likes[idx];
        let like_btn = row()
            .gap(4.0)
            .center_y()
            .cursor(Cursor::Pointer)
            .on_press(move |st: &mut GalleryState| {
                mutate_doc::<ListDocLocal>(st, "list", "list", |l| {
                    l.likes[idx] += 1;
                });
            })
            .child(AntIcon::new(&icons::STAR).size(13.0).color(theme.color_text_tertiary).build(cx))
            .child(
                text(format!("{count}"))
                    .font(theme.font_tabular(theme.font_size_sm))
                    .color(theme.color_text_secondary),
            );
        ListItem::new(*title)
            .avatar(Avatar::text(format!("{}", idx + 1)).bg(hex(0x722ED1)).build(cx))
            .description("antd-rune v6 layout & interactive actions")
            .content(text(*body_txt).font(theme.font_base()).color(theme.color_text).wrap())
            .action(like_btn)
            .extra(el().w(96.0).h(64.0).radius(theme.border_radius).fill(theme.color_fill_secondary))
    })
    .collect();
    let d_vertical = List::new(v_items)
        .key("list-doc-vert")
        .item_layout(ListLayout::Vertical)
        .bordered(true)
        .pagination(1, 2, 3)
        .build(cx);

    // 4. list-basic
    let d_basic = List::new(vec![
        ListItem::new("Ant Design Title 1")
            .avatar(Avatar::text("A").bg(hex(0xF56A00)).build(cx))
            .description("Ant Design, a design language for background applications."),
        ListItem::new("Ant Design Title 2")
            .avatar(Avatar::text("B").bg(hex(0x7265E6)).build(cx))
            .description("Refined desktop UX with token parity."),
        ListItem::new("Ant Design Title 3")
            .avatar(Avatar::text("C").bg(hex(0x00A2AE)).build(cx))
            .description("Zero frame jitter on scroll and focus transitions."),
    ])
    .key("list-doc-basic")
    .build(cx);

    // 5. list-pagination
    let pg_items: Vec<ListItem> = (1..=12)
        .map(|i| {
            ListItem::new(format!("Release Artifact v6.{i}.0"))
                .avatar(Avatar::text("R").bg(theme.primary.base).build(cx))
                .description(format!("Build #{i} verified across Light/Dark & Compact matrices"))
        })
        .collect();
    let d_pagination = col()
        .w_full()
        .gap(8.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("Page 1")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| {
                            mutate_doc::<ListDocLocal>(st, "list", "list", |l| l.page_pos = 1);
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Page 2")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| {
                            mutate_doc::<ListDocLocal>(st, "list", "list", |l| l.page_pos = 2);
                        })
                        .build(cx),
                ),
        )
        .child(
            List::new(pg_items)
                .key("list-doc-pagination")
                .bordered(true)
                .pagination(loc.page_pos, 4, 12)
                .on_page_change(|st: &mut GalleryState, p, _| {
                    mutate_doc::<ListDocLocal>(st, "list", "list", |l| l.page_pos = p);
                })
                .build(cx),
        );

    // 6. list-grid
    let grid_items: Vec<ListItem> = (1..=4)
        .map(|i| {
            ListItem::new(format!("Title {i}"))
                .content(text("Card content").font(theme.font_base()).color(theme.color_text_secondary))
        })
        .collect();
    let d_grid = List::new(grid_items)
        .key("list-doc-grid")
        .grid(ListGrid::new().gutter(16.0).column(4))
        .build(cx);

    // 7. list-responsive
    let resp_items: Vec<ListItem> = (1..=6)
        .map(|i| {
            ListItem::new(format!("Title {i}"))
                .content(text("Responsive card").font(theme.font_base()).color(theme.color_text_secondary))
        })
        .collect();
    let d_responsive = List::new(resp_items)
        .key("list-doc-responsive")
        .grid(ListGrid::new().gutter(16.0).xs(1).sm(2).md(4).lg(4).xl(6).xxl(3))
        .build(cx);

    // 8. list-infinite-load
    let inf_items: Vec<ListItem> = (1..=loc.infinite_count)
        .map(|i| {
            ListItem::new(format!("User #{i}"))
                .avatar(Avatar::text(format!("U{i}")).bg(hex(0x1677FF)).build(cx))
                .description(format!("user.{i}@ant.design"))
        })
        .collect();
    let has_more = loc.infinite_count < 30;
    let d_infinite = col()
        .w_full()
        .gap(8.0)
        .child(
            List::new(inf_items)
                .key("list-doc-infinite")
                .bordered(true)
                .scroll_height(240.0)
                .has_more(has_more)
                .end_message("It is all, nothing more")
                .on_load_more(|st: &mut GalleryState| {
                    mutate_doc::<ListDocLocal>(st, "list", "list", |l| {
                        l.infinite_count = (l.infinite_count + 5).min(30);
                    });
                })
                .build(cx),
        )
        .child(
            row()
                .justify_between()
                .center_y()
                .child(
                    text(format!("{} / 30 items loaded", loc.infinite_count))
                        .font(theme.font_sm())
                        .color(theme.color_text_tertiary),
                )
                .child(
                    Button::new(if has_more { "Load More" } else { "Reset" })
                        .size(ComponentSize::Small)
                        .on_press(move |st: &mut GalleryState| {
                            mutate_doc::<ListDocLocal>(st, "list", "list", |l| {
                                if l.infinite_count < 30 {
                                    l.infinite_count = (l.infinite_count + 10).min(30);
                                } else {
                                    l.infinite_count = 10;
                                }
                            });
                        })
                        .build(cx),
                ),
        );

    // 9. list-drag-sorting
    let d_drag = List::new(
        loc.drag_items
            .iter()
            .enumerate()
            .map(|(i, t)| ListItem::new(t.clone()).item_key(format!("ds-{i}")))
            .collect(),
    )
    .key("list-doc-drag")
    .bordered(true)
    .sortable(true)
    .on_reorder(|st: &mut GalleryState, from, to, _| {
        mutate_doc::<ListDocLocal>(st, "list", "list", |l| array_move(&mut l.drag_items, from, to));
    })
    .build(cx);

    // 10. list-drag-sorting-handler
    let d_drag_h = List::new(
        loc.drag_h_items
            .iter()
            .enumerate()
            .map(|(i, t)| ListItem::new(t.clone()).item_key(format!("dsh-{i}")))
            .collect(),
    )
    .key("list-doc-drag-handler")
    .bordered(true)
    .drag_handle(true)
    .on_reorder(|st: &mut GalleryState, from, to, _| {
        mutate_doc::<ListDocLocal>(st, "list", "list", |l| {
            array_move(&mut l.drag_h_items, from, to);
        });
    })
    .build(cx);

    // 11. list-grid-drag-sorting
    let d_grid_drag = List::new(
        loc.grid_drag_items
            .iter()
            .enumerate()
            .map(|(i, t)| {
                ListItem::new(t.clone())
                    .item_key(format!("gds-{i}"))
                    .content(text("Drag card anywhere").font(theme.font_sm()).color(theme.color_text_secondary))
            })
            .collect(),
    )
    .key("list-doc-grid-drag")
    .grid(ListGrid::new().gutter(12.0).column(3))
    .sortable(true)
    .on_reorder(|st: &mut GalleryState, from, to, _| {
        mutate_doc::<ListDocLocal>(st, "list", "list", |l| {
            array_move(&mut l.grid_drag_items, from, to);
        });
    })
    .build(cx);

    // 12. list-grid-drag-sorting-handler
    let d_grid_drag_h = List::new(
        loc.grid_drag_h_items
            .iter()
            .enumerate()
            .map(|(i, t)| {
                ListItem::new(t.clone())
                    .item_key(format!("gdsh-{i}"))
                    .content(text("Drag via handle").font(theme.font_sm()).color(theme.color_text_secondary))
            })
            .collect(),
    )
    .key("list-doc-grid-drag-h")
    .grid(ListGrid::new().gutter(12.0).column(3))
    .drag_handle(true)
    .on_reorder(|st: &mut GalleryState, from, to, _| {
        mutate_doc::<ListDocLocal>(st, "list", "list", |l| {
            array_move(&mut l.grid_drag_h_items, from, to);
        });
    })
    .build(cx);

    // 13. list-virtual-list
    let virt_items: Vec<ListItem> = (0..120)
        .map(|i| {
            ListItem::new(format!("Virtual User #{i}"))
                .avatar(Avatar::text("V").bg(hex(0x00A2AE)).build(cx))
                .description(format!("virtual.user.{i}@ant.design"))
        })
        .collect();
    let d_virtual = List::new(virt_items)
        .key("list-doc-virtual")
        .bordered(true)
        .virtual_height(240.0, 56.0)
        .build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        false,
        vec![
            CodeBoxSpec::new("list-simple", "简单列表、尺寸与加载态", "切换 Small / Middle / Large 三档密度以及 Spin 加载遮罩。", "List::new(items).bordered(true).size(size).loading(loading).build(cx)", d_simple),
            CodeBoxSpec::new("list-basic", "基础列表", "基础列表，包含头像、标题与描述信息。", "List::new(items).build(cx)", d_basic),
            CodeBoxSpec::new("list-meta", "列表操作 (Meta + Actions)", "展示头像、标题、描述及可交互操作按钮。", "List::new(items).bordered(true).build(cx)", d_meta),
            CodeBoxSpec::new("list-vertical", "竖排列表样式 (ListLayout::Vertical)", "竖排展示内容主体、互动计数与右侧 extra 预览图。", "List::new(items).item_layout(ListLayout::Vertical).build(cx)", d_vertical),
            CodeBoxSpec::new("list-pagination", "分页列表 (Pagination)", "集成内联分页器与页码切换控制。", "List::new(items).pagination(cur, 4, total).build(cx)", d_pagination),
            CodeBoxSpec::new("list-grid", "栅格列表 (ListGrid)", "多列等宽卡片网格布局。", "List::new(items).grid(ListGrid::new().gutter(16.0).column(4)).build(cx)", d_grid),
            CodeBoxSpec::new("list-responsive", "响应式栅格列表 (Responsive)", "随 xs/sm/md/lg/xl/xxl 断点自动重排每行列数。", "List::new(items).grid(ListGrid::new().xs(1).sm(2).md(4).xl(6)).build(cx)", d_responsive),
            CodeBoxSpec::new("list-infinite-load", "滚动加载更多 (Infinite Load)", "触底自动触发 on_load_more 并显示底部加载结束提示。", "List::new(items).scroll_height(240.0).on_load_more(...).build(cx)", d_infinite),
            CodeBoxSpec::new("list-drag-sorting", "拖拽排序 (Drag Sorting)", "整行拖拽排序，支持 Escape 取消回滚。", "List::new(items).sortable(true).on_reorder(...).build(cx)", d_drag),
            CodeBoxSpec::new("list-drag-sorting-handler", "拖拽手柄排序 (Handler)", "使用官方 HolderOutlined 手柄触发拖拽重排。", "List::new(items).drag_handle(true).on_reorder(...).build(cx)", d_drag_h),
            CodeBoxSpec::new("list-grid-drag-sorting", "栅格卡片拖拽排序", "2D 等宽卡片网格支持行列二维拖拽排序与 Escape 回滚。", "List::new(items).grid(grid).sortable(true).on_reorder(...).build(cx)", d_grid_drag),
            CodeBoxSpec::new("list-grid-drag-sorting-handler", "栅格手柄拖拽排序", "网格卡片标题左侧绑定手柄触发重排。", "List::new(items).grid(grid).drag_handle(true).on_reorder(...).build(cx)", d_grid_drag_h),
            CodeBoxSpec::new("list-virtual-list", "虚拟滚动列表 (Virtual List)", "使用 virtual_height 将渲染节点限制在可视窗口范围内。", "List::new(items).virtual_height(240.0, 56.0).build(cx)", d_virtual),
        ],
        vec![
            ApiRow::new("grid", "多列响应式卡片栅格配置", "ListGrid", "None"),
            ApiRow::new("sortable / drag_handle", "启用整行拖拽或仅手柄拖拽排序", "bool", "false"),
            ApiRow::new("scroll_height / on_load_more", "滚动高度与触底增量加载回调", "f32 / Fn(&mut S)", "None"),
            ApiRow::new("virtual_height", "视口高度与行高估算用于虚拟化裁剪", "(f32, f32)", "None"),
            ApiRow::new("parts", "子部件扩展插槽 (ListPart)", "PartModifiers<ListPart>", "默认空"),
        ],
        vec![
            TokenRow::new("colorBgContainer", "列表容器背景色", "Color", "#ffffff"),
            TokenRow::new("colorSplit", "条目分割线颜色", "Color", "rgba(5,5,5,0.06)"),
        ],
    )
}
