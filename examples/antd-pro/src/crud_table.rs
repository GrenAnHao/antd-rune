//! Work Orders CRUD Table powered by `antd-pro-kit` (`CrudToolbar`, `SchemaForm`, `ProLocale`),
//! `ContextMenuArea`, `Popconfirm`, `Modal`, and `Drawer` for `antd-pro`.

use antd_rune::desktop::{ContextMenu, ContextMenuArea, ContextMenuItem, StandardEditAction};
use antd_rune::icons;
use antd_rune::locale::is_zh_cn_tag;
use antd_rune::prelude::*;
use rune::{El, TextEdit, col, row, text};

use crate::locale::ProAppLocale;
use crate::{ProRoute, ProState, WorkOrder, default_create_order_values};

pub fn view(s: &ProState, cx: &UiCtx) -> El {
    let app_loc = cx.locale_ext::<ProAppLocale>();
    let pro_loc = cx.pro_locale();
    let is_zh = is_zh_cn_tag(cx.locale().lang_tag());

    let needle = s.search.text.trim().to_ascii_lowercase();
    let mut visible: Vec<WorkOrder> = s
        .orders
        .iter()
        .filter(|wo| {
            let status_ok = match s.status_filter.as_str() {
                "Running" => wo.status == BadgeStatus::Processing,
                "Pending" => wo.status == BadgeStatus::Warning,
                "Resolved" => wo.status == BadgeStatus::Success,
                _ => true,
            };
            let prio_ok = s
                .priority_filter
                .as_deref()
                .is_none_or(|p| wo.priority.eq_ignore_ascii_case(p));
            let text_ok = needle.is_empty()
                || wo.id.to_ascii_lowercase().contains(&needle)
                || wo.title.to_ascii_lowercase().contains(&needle)
                || wo.service.to_ascii_lowercase().contains(&needle);
            status_ok && prio_ok && text_ok
        })
        .cloned()
        .collect();

    if let Some((col_k, order)) = s.sort {
        visible.sort_by(|a, b| {
            let cmp = match col_k {
                "id" => a.id.cmp(&b.id),
                "title" => a.title.cmp(&b.title),
                "service" => a.service.cmp(&b.service),
                _ => a.priority.cmp(&b.priority),
            };
            match order {
                SortOrder::Ascend => cmp,
                SortOrder::Descend => cmp.reverse(),
            }
        });
    }

    let toolbar = CrudToolbar::new("pro-wo-toolbar")
        .title(app_loc.title_orders)
        .total_count(visible.len())
        .bordered(true)
        .search_value(s.search.text.clone())
        .on_search_change(|st: &mut ProState, q, _| {
            st.search = TextEdit::new(q);
            st.page = 1;
        })
        .on_search(|st: &mut ProState, q, _| {
            st.search = TextEdit::new(q);
            st.page = 1;
        })
        .view_options(vec![
            ProToolbarViewOption::new("All", pro_loc.toolbar.all_filter_label.clone()),
            ProToolbarViewOption::new("Running", "Running"),
            ProToolbarViewOption::new("Pending", "Pending"),
            ProToolbarViewOption::new("Resolved", "Resolved"),
        ])
        .active_view(s.status_filter.clone())
        .on_view_change(|st: &mut ProState, v, _| {
            st.status_filter = v.to_owned();
            st.page = 1;
        })
        .filter_options(vec![
            SelectOption::new("P0", "P0 Critical"),
            SelectOption::new("P1", "P1 High"),
            SelectOption::new("P2", "P2 Normal"),
        ])
        .filter_value(s.priority_filter.as_deref())
        .on_filter_change(|st: &mut ProState, v, _| {
            st.priority_filter = v.map(str::to_owned);
            st.page = 1;
        })
        .show_density(true)
        .density(s.density)
        .on_density_change(|st: &mut ProState, d, _| {
            st.density = d;
            st.compact = d.is_compact();
        })
        .show_reload(true)
        .on_reload(|st: &mut ProState, _| {
            st.messages.info("Work orders refreshed");
        })
        .show_reset(true)
        .on_reset(|st: &mut ProState, _| {
            st.search = TextEdit::default();
            st.status_filter = "All".into();
            st.priority_filter = None;
            st.page = 1;
        })
        .selected_count(s.selected_rows.len())
        .on_clear_selection(|st: &mut ProState, _| st.selected_rows.clear())
        .on_bulk_export(|st: &mut ProState, _| {
            let tsv = st
                .orders
                .iter()
                .filter(|o| st.selected_rows.contains(&o.id))
                .map(|o| format!("{}\t{}\t{}\t{}", o.id, o.title, o.service, o.priority))
                .collect::<Vec<_>>()
                .join("\n");
            let _ = st.host.write_clipboard_text(&tsv);
            st.grid_last_tsv = tsv;
            st.messages.success("Exported selected orders TSV");
        })
        .on_bulk_delete(|st: &mut ProState, _| {
            let ids = std::mem::take(&mut st.selected_rows);
            let cnt = ids.len();
            st.orders.retain(|o| !ids.contains(&o.id));
            st.messages.success(format!("Archived {cnt} orders"));
        })
        .on_create(|st: &mut ProState, _| {
            st.modal_open = true;
        })
        .empty(visible.is_empty())
        .build(cx);

    let confirm_id = s.delete_confirm_id.clone();
    let visible_ids: Vec<String> = visible.iter().map(|w| w.id.clone()).collect();
    let inspect_lbl = pro_loc.crud.inspect_action.clone();
    let delete_lbl = pro_loc.crud.delete_action.clone();
    let del_desc = pro_loc.crud.delete_confirm_desc.clone();

    let table = Table::new(
        "pro-wo-table",
        vec![
            TableColumn::text("id", "Order ID", ColumnWidth::Fixed(96.0), |w: &WorkOrder| {
                w.id.clone()
            })
            .sortable(true),
            TableColumn::text("title", "Title", ColumnWidth::Flex(1.8), |w: &WorkOrder| {
                w.title.clone()
            })
            .sortable(true),
            TableColumn::text("service", "Service", ColumnWidth::Flex(1.0), |w: &WorkOrder| {
                w.service.clone()
            })
            .sortable(true),
            TableColumn::custom(
                "priority",
                "Priority",
                ColumnWidth::Fixed(90.0),
                |w: &WorkOrder, _, cell_cx| {
                    let tc = match w.priority.as_str() {
                        "P0" => TagColor::Error,
                        "P1" => TagColor::Warning,
                        _ => TagColor::Default,
                    };
                    Tag::new(w.priority.clone()).color(tc).build(cell_cx)
                },
            )
            .sortable(true),
            TableColumn::custom(
                "status",
                "Status",
                ColumnWidth::Fixed(116.0),
                |w: &WorkOrder, _, cell_cx| {
                    Badge::status(w.status, w.status_label.clone()).build(cell_cx)
                },
            ),
            TableColumn::custom(
                "owner",
                "Owner",
                ColumnWidth::Fixed(130.0),
                |w: &WorkOrder, _, cell_cx| {
                    let th = cell_cx.theme();
                    let init = w.owner.chars().next().unwrap_or('A').to_string();
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(
                            Avatar::text(init)
                                .size(AvatarSize::Small)
                                .bg(th.primary.base)
                                .build(cell_cx),
                        )
                        .child(text(w.owner.clone()).font(th.font_sm()).color(th.color_text))
                },
            ),
            TableColumn::custom("actions", "Actions", ColumnWidth::Fixed(148.0), {
                let confirm_id = confirm_id.clone();
                let inspect_lbl = inspect_lbl.clone();
                let delete_lbl = delete_lbl.clone();
                let del_desc = del_desc.clone();
                move |w: &WorkOrder, _, cell_cx| {
                    let row_id = w.id.clone();
                    let row_id_inspect = row_id.clone();
                    let row_id_pop = row_id.clone();
                    let row_id_del = row_id.clone();
                    let pop_open = confirm_id.as_deref() == Some(row_id.as_str());

                    let inspect = Button::new(inspect_lbl.clone())
                        .key(format!("pro-inspect-{row_id}"))
                        .size(ComponentSize::Small)
                        .link_btn()
                        .on_press(move |st: &mut ProState| {
                            st.drawer_order_id = Some(row_id_inspect.clone())
                        })
                        .build(cell_cx);

                    let del_trigger = Button::new(delete_lbl.clone())
                        .key(format!("pro-del-btn-{row_id}"))
                        .size(ComponentSize::Small)
                        .text_btn()
                        .danger(true)
                        .on_press(move |st: &mut ProState| {
                            if st.delete_confirm_id.as_deref() == Some(row_id_pop.as_str()) {
                                st.delete_confirm_id = None;
                            } else {
                                st.delete_confirm_id = Some(row_id_pop.clone());
                            }
                        })
                        .build(cell_cx);

                    let del_pop = Popconfirm::new(
                        format!("pro-del-pop-{row_id}"),
                        pop_open,
                        format!("Delete work order {row_id}?"),
                        del_trigger,
                    )
                    .description(del_desc.clone())
                    .on_confirm(move |st: &mut ProState, _| {
                        st.orders.retain(|x| x.id != row_id_del);
                        st.selected_rows.retain(|x| x != &row_id_del);
                        if st.drawer_order_id.as_deref() == Some(row_id_del.as_str()) {
                            st.drawer_order_id = None;
                        }
                        st.delete_confirm_id = None;
                        st.messages.success(format!("Deleted {row_id_del}"));
                    })
                    .on_cancel(|st: &mut ProState, _| st.delete_confirm_id = None)
                    .build(cell_cx);

                    row().gap(4.0).center_y().child(inspect).child(del_pop)
                }
            }),
        ],
        &visible,
        |w| w.id.clone(),
    )
    .bordered(true)
    .sort_opt(s.sort)
    .row_selection(&s.selected_rows)
    .pagination(s.page, 6, visible.len())
    .on_sort(|st: &mut ProState, col_k, _| {
        st.sort = match st.sort {
            Some((k, SortOrder::Ascend)) if k == col_k => Some((k, SortOrder::Descend)),
            Some((k, SortOrder::Descend)) if k == col_k => None,
            _ => {
                let sk = match col_k {
                    "id" => "id",
                    "title" => "title",
                    "service" => "service",
                    _ => "priority",
                };
                Some((sk, SortOrder::Ascend))
            }
        };
    })
    .on_toggle_row(|st: &mut ProState, id, _| {
        if let Some(p) = st.selected_rows.iter().position(|x| x == id) {
            st.selected_rows.remove(p);
        } else {
            st.selected_rows.push(id.to_owned());
        }
    })
    .on_toggle_all(move |st: &mut ProState, _| {
        let all_selected = !visible_ids.is_empty()
            && visible_ids.iter().all(|id| st.selected_rows.contains(id));
        if all_selected {
            st.selected_rows.retain(|id| !visible_ids.contains(id));
        } else {
            for id in &visible_ids {
                if !st.selected_rows.contains(id) {
                    st.selected_rows.push(id.clone());
                }
            }
        }
    })
    .on_page_change(|st: &mut ProState, p, _| st.page = p)
    .build(cx);

    let table_cm = ContextMenuArea::new("pro-wo-cm-area", table)
        .menu(
            ContextMenu::new("pro-wo-cm")
                .item(ContextMenuItem::new("new-order", app_loc.cm_new_order).icon(&icons::PLUS))
                .item(
                    ContextMenuItem::new("open-grid", app_loc.cm_open_grid)
                        .icon(&icons::TABLE_ICON),
                )
                .item(ContextMenuItem::edit(StandardEditAction::Copy))
                .item(ContextMenuItem::divider())
                .item(
                    ContextMenuItem::new("reset-filters", app_loc.cm_reset_filters)
                        .icon(&icons::RELOAD),
                )
                .on_select::<ProState>(|st, id, _| {
                    st.cm_last_action = id.to_owned();
                    match id {
                        "new-order" => st.modal_open = true,
                        "open-grid" => st.route = ProRoute::LiveGrid,
                        "reset-filters" => {
                            st.search = TextEdit::default();
                            st.status_filter = "All".into();
                            st.priority_filter = None;
                        }
                        "copy" => {
                            let summary = st
                                .orders
                                .iter()
                                .map(|o| format!("{}\t{}\t{}", o.id, o.service, o.priority))
                                .collect::<Vec<_>>()
                                .join("\n");
                            let _ = st.host.write_clipboard_text(&summary);
                            st.grid_last_tsv = summary;
                        }
                        _ => {}
                    }
                }),
        )
        .build(cx);

    let table_card = Card::new()
        .key("pro-wo-table-card")
        .child(table_cm)
        .build(cx);

    // Create Work Order Modal powered by `antd_pro_kit::SchemaForm`
    if s.modal_open {
        let fields = vec![
            SchemaField::text("title", if is_zh { "工单标题" } else { "Order Title" })
                .required(true)
                .rule(FormRule::min_len(3))
                .placeholder(if is_zh {
                    "例如：优化边缘网关长连接保活"
                } else {
                    "e.g., Tune Edge Gateway Keepalive"
                }),
            SchemaField::select(
                "service",
                if is_zh { "目标服务" } else { "Target Service" },
                vec![
                    SelectOption::new("api-gateway", "api-gateway"),
                    SelectOption::new("auth-core", "auth-core"),
                    SelectOption::new("gpu-scheduler", "gpu-scheduler"),
                ],
            )
            .required(true),
            SchemaField::radio(
                "priority",
                if is_zh { "优先级" } else { "Priority" },
                vec![
                    ChoiceOption::new("P0", "P0 Critical"),
                    ChoiceOption::new("P1", "P1 High"),
                    ChoiceOption::new("P2", "P2 Normal"),
                ],
            )
            .radio_button(RadioButtonStyle::Solid),
        ];

        let create_form = SchemaForm::new("pro-wo-schema", fields)
            .values(&s.create_values)
            .on_values_change(|st: &mut ProState, next, _| {
                st.create_values = next;
            })
            .on_submit(|st: &mut ProState, vals, _| {
                let title = vals.text("title").trim().to_owned();
                let svc = {
                    let s = vals.text("service").trim();
                    if s.is_empty() {
                        "api-gateway".to_owned()
                    } else {
                        s.to_owned()
                    }
                };
                let prio = {
                    let p = vals.text("priority").trim();
                    if p.is_empty() {
                        "P1".to_owned()
                    } else {
                        p.to_owned()
                    }
                };
                let num = st.next_order_num;
                st.next_order_num += 1;
                let id = format!("WO-{num}");
                st.orders.insert(
                    0,
                    WorkOrder {
                        id: id.clone(),
                        title,
                        service: svc,
                        priority: prio,
                        status: BadgeStatus::Processing,
                        status_label: "Running".into(),
                        owner: "Alice".into(),
                        sla_pct: 99.0,
                        created_at: "Just now".into(),
                    },
                );
                st.create_values = default_create_order_values();
                st.modal_open = false;
                st.messages.success(format!("Created {id}"));
                st.notifications.open(
                    NoticeKind::Success,
                    "Work Order Scheduled",
                    format!("{id} queued for execution."),
                );
            })
            .on_reset(|st: &mut ProState, _| {
                st.create_values = default_create_order_values();
            })
            .extra_actions(Slot::render(|c| {
                let cancel_lbl = c.pro_locale().crud.cancel.clone();
                Button::new(cancel_lbl)
                    .key("pro-wo-modal/cancel")
                    .on_press(|st: &mut ProState| st.modal_open = false)
                    .build(c)
            }))
            .build(cx);

        Modal::new(
            "pro-wo-modal",
            true,
            pro_loc.crud.create_title.clone(),
            create_form,
        )
        .no_footer()
        .focus_return("pro-wo-toolbar/create")
        .on_cancel(|st: &mut ProState, _| st.modal_open = false)
        .build(cx);
    }

    // Detail Inspection Drawer
    if let Some(inspected) = s
        .drawer_order_id
        .as_deref()
        .and_then(|id| s.orders.iter().find(|o| o.id == id))
    {
        let body = Watermark::new(
            format!("CONFIDENTIAL {}", inspected.id),
            col()
                .gap(16.0)
                .child(
                    Descriptions::new(vec![
                        DescriptionItem::text_ctx("Order ID", inspected.id.clone(), cx),
                        DescriptionItem::text_ctx("Service", inspected.service.clone(), cx),
                        DescriptionItem::text_ctx("Priority", inspected.priority.clone(), cx),
                        DescriptionItem::custom(
                            "Status",
                            Badge::status(inspected.status, inspected.status_label.clone())
                                .build(cx),
                        ),
                        DescriptionItem::text_ctx("Owner", inspected.owner.clone(), cx),
                        DescriptionItem::text_ctx("Created", inspected.created_at.clone(), cx),
                    ])
                    .title(inspected.title.clone())
                    .column(1)
                    .bordered(true)
                    .build(cx),
                )
                .child(
                    Card::new()
                        .key("pro-drawer-tl-card")
                        .title("Execution Audit Trail")
                        .child(
                            Timeline::new(vec![
                                TimelineItem::new("Submitted by on-call engineer")
                                    .label(inspected.created_at.clone())
                                    .color(TimelineColor::Blue),
                                TimelineItem::new("Pre-flight checks passed (0 alerts)")
                                    .label("T+2m")
                                    .color(TimelineColor::Green),
                                TimelineItem::new("Awaiting rollout verification")
                                    .label("Current")
                                    .color(TimelineColor::Gray),
                            ])
                            .build(cx),
                        )
                        .build(cx),
                ),
        )
        .build(cx);

        Drawer::new(
            "pro-wo-drawer",
            true,
            format!("{}: {}", pro_loc.crud.detail_title, inspected.id),
            body,
        )
        .size(460.0)
        .on_close(|st: &mut ProState, _| st.drawer_order_id = None)
        .build(cx);
    }

    col().w_full().gap(16.0).child(toolbar).child(table_card)
}
