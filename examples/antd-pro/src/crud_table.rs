//! Work Orders CRUD Table, Filter Bar, Create Modal, Popconfirm & Inspect Drawer for `antd-pro`.

use antd_rune::desktop::{ContextMenu, ContextMenuArea, ContextMenuItem, StandardEditAction};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, TextEdit, col, row, text};

use crate::locale::ProLocale;
use crate::{ProRoute, ProState, WorkOrder};

pub fn view(s: &ProState, cx: &UiCtx) -> El {
    let loc = cx.locale_ext::<ProLocale>();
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

    let filter_card = Card::new()
        .key("pro-wo-filters")
        .child(
            Row::new()
                .gutter(10.0, 10.0)
                .col(Col::new(
                    5,
                    SearchInput::new("pro-wo-search", &s.search)
                        .placeholder(loc.wo_search_placeholder)
                        .on_edit(|st: &mut ProState| &mut st.search)
                        .build(cx),
                ))
                .col(Col::new(
                    9,
                    Segmented::new(
                        "pro-wo-status-seg",
                        vec![
                            SegmentedOption::new("All", "All"),
                            SegmentedOption::new("Running", "Running"),
                            SegmentedOption::new("Pending", "Pending"),
                            SegmentedOption::new("Resolved", "Resolved"),
                        ],
                        s.status_filter.clone(),
                    )
                    .block(true)
                    .on_change(|st: &mut ProState, v, _| {
                        st.status_filter = v.to_owned();
                        st.page = 1;
                    })
                    .build(cx),
                ))
                .col(Col::new(
                    5,
                    Select::new(
                        "pro-prio-filter",
                        vec![
                            SelectOption::new("P0", "P0 Critical"),
                            SelectOption::new("P1", "P1 High"),
                            SelectOption::new("P2", "P2 Normal"),
                        ],
                    )
                    .placeholder("All Priorities")
                    .allow_clear(true)
                    .value(s.priority_filter.as_deref())
                    .open(s.priority_open)
                    .on_toggle(|st: &mut ProState| st.priority_open = !st.priority_open)
                    .on_close(|st: &mut ProState, _| st.priority_open = false)
                    .on_choose(|st: &mut ProState, v, _| st.priority_filter = Some(v.to_owned()))
                    .on_clear(|st: &mut ProState, _| st.priority_filter = None)
                    .build(cx),
                ))
                .col(Col::new(
                    5,
                    Button::new(loc.wo_new_btn)
                        .key("pro-new-wo-btn")
                        .primary()
                        .block(true)
                        .icon(&icons::PLUS)
                        .on_press(|st: &mut ProState| {
                            st.modal_open = true;
                            st.title_error = None;
                        })
                        .build(cx),
                ))
                .build(cx),
        )
        .build(cx);

    let confirm_id = s.delete_confirm_id.clone();
    let visible_ids: Vec<String> = visible.iter().map(|w| w.id.clone()).collect();

    let table = Table::new(
        "pro-wo-table",
        vec![
            TableColumn::text("id", "Order ID", ColumnWidth::Fixed(96.0), |w: &WorkOrder| w.id.clone()).sortable(true),
            TableColumn::text("title", "Title", ColumnWidth::Flex(1.8), |w: &WorkOrder| w.title.clone()).sortable(true),
            TableColumn::text("service", "Service", ColumnWidth::Flex(1.0), |w: &WorkOrder| w.service.clone()).sortable(true),
            TableColumn::custom("priority", "Priority", ColumnWidth::Fixed(90.0), |w: &WorkOrder, _, cell_cx| {
                let tc = match w.priority.as_str() {
                    "P0" => TagColor::Error,
                    "P1" => TagColor::Warning,
                    _ => TagColor::Default,
                };
                Tag::new(w.priority.clone()).color(tc).build(cell_cx)
            })
            .sortable(true),
            TableColumn::custom("status", "Status", ColumnWidth::Fixed(116.0), |w: &WorkOrder, _, cell_cx| {
                Badge::status(w.status, w.status_label.clone()).build(cell_cx)
            }),
            TableColumn::custom("owner", "Owner", ColumnWidth::Fixed(130.0), |w: &WorkOrder, _, cell_cx| {
                let th = cell_cx.theme();
                let init = w.owner.chars().next().unwrap_or('A').to_string();
                row()
                    .gap(6.0)
                    .center_y()
                    .child(Avatar::text(init).size(AvatarSize::Small).bg(th.primary.base).build(cell_cx))
                    .child(text(w.owner.clone()).font(th.font_sm()).color(th.color_text))
            }),
            TableColumn::custom("actions", "Actions", ColumnWidth::Fixed(148.0), {
                let confirm_id = confirm_id.clone();
                move |w: &WorkOrder, _, cell_cx| {
                    let row_id = w.id.clone();
                    let row_id_inspect = row_id.clone();
                    let row_id_pop = row_id.clone();
                    let row_id_del = row_id.clone();
                    let pop_open = confirm_id.as_deref() == Some(row_id.as_str());

                    let inspect = Button::new("Inspect")
                        .key(format!("pro-inspect-{row_id}"))
                        .size(ComponentSize::Small)
                        .link_btn()
                        .on_press(move |st: &mut ProState| st.drawer_order_id = Some(row_id_inspect.clone()))
                        .build(cell_cx);

                    let del_trigger = Button::new("Delete")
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
                    .description("This removes the work order from the active queue.")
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

                    row()
                        .gap(4.0)
                        .center_y()
                        .child(inspect)
                        .child(del_pop)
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
                .item(ContextMenuItem::new("new-order", loc.cm_new_order).icon(&icons::PLUS))
                .item(ContextMenuItem::new("open-grid", loc.cm_open_grid).icon(&icons::TABLE_ICON))
                .item(ContextMenuItem::edit(StandardEditAction::Copy))
                .item(ContextMenuItem::divider())
                .item(ContextMenuItem::new("reset-filters", loc.cm_reset_filters).icon(&icons::RELOAD))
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
        .title(format!("{} ({})", loc.title_orders, visible.len()))
        .extra(
            Popconfirm::new(
                "pro-bulk-pop",
                s.delete_confirm_id.as_deref() == Some("__BULK__"),
                format!("Delete {} selected orders?", s.selected_rows.len()),
                Button::new(loc.wo_bulk_delete)
                    .key("pro-bulk-del")
                    .size(ComponentSize::Small)
                    .danger(true)
                    .disabled(s.selected_rows.is_empty())
                    .on_press(|st: &mut ProState| st.delete_confirm_id = Some("__BULK__".into()))
                    .build(cx),
            )
            .on_confirm(|st: &mut ProState, _| {
                let ids = std::mem::take(&mut st.selected_rows);
                let cnt = ids.len();
                st.orders.retain(|o| !ids.contains(&o.id));
                st.delete_confirm_id = None;
                st.messages.success(format!("Archived {cnt} orders"));
            })
            .on_cancel(|st: &mut ProState, _| st.delete_confirm_id = None)
            .build(cx),
        )
        .child(table_cm)
        .build(cx);

    // Create Work Order Modal
    let create_form = Form::new()
        .key("pro-wo-form")
        .layout(FormLayout::Vertical)
        .item(
            FormItem::new(
                "pro-fi-title",
                Input::new("pro-wo-title-input", &s.new_title)
                    .placeholder("e.g., Tune Edge Gateway Keepalive")
                    .status_opt(s.title_error.as_ref().map(|_| ValidateStatus::Error))
                    .on_edit(|st: &mut ProState| &mut st.new_title)
                    .on_change(|st: &mut ProState, _| {
                        if !st.new_title.text.trim().is_empty() {
                            st.title_error = None;
                        }
                    })
                    .build(cx),
            )
            .label("Order Title")
            .required(true)
            .error(s.title_error.as_deref())
            .build(cx),
        )
        .item(
            FormItem::new(
                "pro-fi-svc",
                Select::new(
                    "pro-wo-svc-sel",
                    vec![
                        SelectOption::new("api-gateway", "api-gateway"),
                        SelectOption::new("auth-core", "auth-core"),
                        SelectOption::new("gpu-scheduler", "gpu-scheduler"),
                    ],
                )
                .value(s.new_service.as_deref())
                .open(s.new_service_open)
                .on_toggle(|st: &mut ProState| st.new_service_open = !st.new_service_open)
                .on_close(|st: &mut ProState, _| st.new_service_open = false)
                .on_choose(|st: &mut ProState, v, _| st.new_service = Some(v.to_owned()))
                .build(cx),
            )
            .label("Target Service")
            .build(cx),
        )
        .item(
            FormItem::new(
                "pro-fi-prio",
                RadioGroup::new(
                    "pro-wo-prio-rg",
                    vec![
                        ChoiceOption::new("P0", "P0 Critical"),
                        ChoiceOption::new("P1", "P1 High"),
                        ChoiceOption::new("P2", "P2 Normal"),
                    ],
                    s.new_priority.clone(),
                )
                .option_type(RadioOptionType::Button)
                .button_style(RadioButtonStyle::Solid)
                .on_change(|st: &mut ProState, v, _| st.new_priority = v.to_owned())
                .build(cx),
            )
            .label("Priority")
            .build(cx),
        )
        .build(cx);

    Modal::new("pro-wo-modal", s.modal_open, "Create Work Order", create_form)
        .ok_text("Create Order")
        .focus_return("pro-new-wo-btn")
        .on_cancel(|st: &mut ProState, _| {
            st.modal_open = false;
            st.title_error = None;
        })
        .on_ok(|st: &mut ProState, _| {
            let trimmed = st.new_title.text.trim().to_owned();
            if trimmed.is_empty() {
                st.title_error = Some("Work order title is required".into());
                return;
            }
            let num = st.next_order_num;
            st.next_order_num += 1;
            let id = format!("WO-{num}");
            let svc = st.new_service.clone().unwrap_or_else(|| "api-gateway".into());
            st.orders.insert(
                0,
                WorkOrder {
                    id: id.clone(),
                    title: trimmed,
                    service: svc,
                    priority: st.new_priority.clone(),
                    status: BadgeStatus::Processing,
                    status_label: "Running".into(),
                    owner: "Alice".into(),
                    sla_pct: 99.0,
                    created_at: "Just now".into(),
                },
            );
            st.new_title = TextEdit::default();
            st.title_error = None;
            st.modal_open = false;
            st.messages.success(format!("Created {id}"));
            st.notifications.open(NoticeKind::Success, "Work Order Scheduled", format!("{id} queued for execution."));
        })
        .build(cx);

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
                        DescriptionItem::custom("Status", Badge::status(inspected.status, inspected.status_label.clone()).build(cx)),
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
                                TimelineItem::new("Submitted by on-call engineer").label(inspected.created_at.clone()).color(TimelineColor::Blue),
                                TimelineItem::new("Pre-flight checks passed (0 alerts)").label("T+2m").color(TimelineColor::Green),
                                TimelineItem::new("Awaiting rollout verification").label("Current").color(TimelineColor::Gray),
                            ])
                            .build(cx),
                        )
                        .build(cx),
                ),
        )
        .build(cx);

        Drawer::new("pro-wo-drawer", true, format!("Inspect {}", inspected.id), body)
            .size(460.0)
            .on_close(|st: &mut ProState, _| st.drawer_order_id = None)
            .build(cx);
    }

    col().w_full().gap(16.0).child(filter_card).child(table_card)
}
