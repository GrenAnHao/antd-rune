//! Standalone Ant Design v6.7.3 documentation page for `List`
//! (existing demos + all 10 official mapped demos: basic, pagination, grid, responsive,
//! infinite-load, drag-sorting, drag-sorting-handler, grid-drag-sorting,
//! grid-drag-sorting-handler, virtual-list).

use antd_rune::data_display::list_listy::{
    List, ListGrid, ListItem, ListLayout, ListPaginationAlign, ListPaginationPosition, array_move,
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
    pg_position: ListPaginationPosition,
    pg_align: ListPaginationAlign,
    infinite_count: usize,
    drag_items: Vec<String>,
    drag_h_items: Vec<String>,
    grid_drag_items: Vec<String>,
    grid_drag_h_items: Vec<String>,
}

impl Default for ListDocLocal {
    fn default() -> Self {
        Self {
            simple_size: ComponentSize::Middle,
            simple_loading: false,
            likes: [156, 89, 214],
            page_pos: 1,
            pg_position: ListPaginationPosition::Bottom,
            pg_align: ListPaginationAlign::Center,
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
        ListItem::new("Man charged over missing wedding girl."),
        ListItem::new("Los Angeles battles huge wildfires."),
    ];
    let size_btn = |key: &str, lbl: &str, sz: ComponentSize| {
        let mut b = Button::new(lbl).key(key).size(ComponentSize::Small);
        if loc.simple_size == sz {
            b = b.primary();
        }
        b.on_press(move |st: &mut GalleryState| {
            mutate_doc::<ListDocLocal>(st, "list", "list", |l| {
                l.simple_size = sz;
            });
        })
        .build(cx)
    };
    let d_simple = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(size_btn("list-sz-sm", "Small", ComponentSize::Small))
                .child(size_btn("list-sz-md", "Middle", ComponentSize::Middle))
                .child(size_btn("list-sz-lg", "Large", ComponentSize::Large))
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
    let d_basic = List::new(
        [
            ("Ant Design Title 1", "A", hex(0xF56A00)),
            ("Ant Design Title 2", "B", hex(0x7265E6)),
            ("Ant Design Title 3", "C", hex(0x00A2AE)),
            ("Ant Design Title 4", "D", hex(0x1677FF)),
        ]
        .into_iter()
        .map(|(title, ch, bg)| {
            ListItem::new(title)
                .avatar(Avatar::text(ch).bg(bg).build(cx))
                .description("Ant Design, a design language for background applications, is refined by Ant UED Team")
        })
        .collect(),
    )
    .key("list-doc-basic")
    .build(cx);

    // 5. list-pagination (`demo/pagination.tsx`)
    let pg_items: Vec<ListItem> = (1..=4)
        .map(|i| {
            ListItem::new(format!("Ant Design Title {i}"))
                .avatar(Avatar::text(format!("{i}")).bg(theme.primary.base).build(cx))
                .description("Ant Design, a design language for background applications, is refined by Ant UED Team")
        })
        .collect();
    let pos_val = match loc.pg_position {
        ListPaginationPosition::Top => "top",
        ListPaginationPosition::Bottom => "bottom",
        ListPaginationPosition::Both => "both",
    };
    let align_val = match loc.pg_align {
        ListPaginationAlign::Start => "start",
        ListPaginationAlign::Center => "center",
        ListPaginationAlign::End => "end",
    };
    let d_pagination = col()
        .w_full()
        .gap(16.0)
        .child(
            col()
                .gap(12.0)
                .child(
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(text("Pagination Position:").font(theme.font_base()).color(theme.color_text))
                        .child(
                            RadioGroup::new(
                                "list-doc-pg-pos",
                                vec![
                                    ChoiceOption::new("top", "top"),
                                    ChoiceOption::new("bottom", "bottom"),
                                    ChoiceOption::new("both", "both"),
                                ],
                                pos_val,
                            )
                            .option_type(RadioOptionType::Button)
                            .on_change(|st: &mut GalleryState, v, _| {
                                mutate_doc::<ListDocLocal>(st, "list", "list", |l| {
                                    l.pg_position = match v {
                                        "top" => ListPaginationPosition::Top,
                                        "both" => ListPaginationPosition::Both,
                                        _ => ListPaginationPosition::Bottom,
                                    };
                                });
                            })
                            .build(cx),
                        ),
                )
                .child(
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(text("Pagination Align:").font(theme.font_base()).color(theme.color_text))
                        .child(
                            RadioGroup::new(
                                "list-doc-pg-align",
                                vec![
                                    ChoiceOption::new("start", "start"),
                                    ChoiceOption::new("center", "center"),
                                    ChoiceOption::new("end", "end"),
                                ],
                                align_val,
                            )
                            .option_type(RadioOptionType::Button)
                            .on_change(|st: &mut GalleryState, v, _| {
                                mutate_doc::<ListDocLocal>(st, "list", "list", |l| {
                                    l.pg_align = match v {
                                        "start" => ListPaginationAlign::Start,
                                        "end" => ListPaginationAlign::End,
                                        _ => ListPaginationAlign::Center,
                                    };
                                });
                            })
                            .build(cx),
                        ),
                ),
        )
        .child(
            List::new(pg_items)
                .key("list-doc-pagination")
                .pagination(loc.page_pos, 10, 4)
                .pagination_position(loc.pg_position)
                .pagination_align(loc.pg_align)
                .on_page_change(|st: &mut GalleryState, p, _| {
                    mutate_doc::<ListDocLocal>(st, "list", "list", |l| l.page_pos = p);
                })
                .build(cx),
        );

    // 6. list-grid
    let grid_items: Vec<ListItem> = (1..=4)
        .map(|i| {
            ListItem::new(format!("Title {i}"))
                .content(text("Card content").font(theme.font_base()).color(theme.color_text))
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
