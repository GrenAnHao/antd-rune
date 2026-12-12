//! 3-Step Release Wizard (`Steps`, `Cascader`, `TreeSelect`, `RangePicker`, `Transfer`, `Upload`, `Result`, `QrCode`) for `antd-pro`.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row};

use crate::ProState;

pub fn view(s: &ProState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let steps = Steps::new(
        "pro-wiz-steps",
        s.wizard_step,
        vec![
            StepItem::new("Target & Window").description("Cluster, service & schedule"),
            StepItem::new("Canary & Manifest").description("Select nodes & upload artifacts"),
            StepItem::new("Verification").description("Signed release QR & receipt"),
        ],
    )
    .on_change(|st: &mut ProState, idx, _| {
        if idx <= 2 {
            st.wizard_step = idx;
        }
    })
    .build(theme);

    let body = match s.wizard_step {
        0 => {
            let form = Form::new()
                .key("pro-wiz-step0")
                .layout(FormLayout::Vertical)
                .item(
                    FormItem::new(
                        "wiz-tag",
                        Input::new("pro-wiz-tag-in", &s.release_tag)
                            .placeholder("v6.13.0-rc1")
                            .prefix_icon(&icons::TAG_ICON)
                            .on_edit(|st: &mut ProState| &mut st.release_tag)
                            .build(theme),
                    )
                    .label("Release Tag")
                    .required(true)
                    .build(theme),
                )
                .item(
                    Row::new()
                        .gutter(12.0, 12.0)
                        .col(Col::new(
                            12,
                            FormItem::new(
                                "wiz-cascader",
                                Cascader::new(
                                    "pro-wiz-region",
                                    vec![
                                        CascaderNode::new("cn", "China East").children(vec![
                                            CascaderNode::new("hz", "Hangzhou").children(vec![
                                                CascaderNode::new("prod-a", "Cluster Prod-A"),
                                                CascaderNode::new("prod-b", "Cluster Prod-B"),
                                            ]),
                                            CascaderNode::new("sh", "Shanghai"),
                                        ]),
                                        CascaderNode::new("us", "US West").children(vec![CascaderNode::new("or", "Oregon-1")]),
                                    ],
                                    s.region_path.clone(),
                                )
                                .open(s.region_open)
                                .on_toggle(|st: &mut ProState| st.region_open = !st.region_open)
                                .on_close(|st: &mut ProState, _| st.region_open = false)
                                .on_change(|st: &mut ProState, p, _| st.region_path = p)
                                .build(theme, layer),
                            )
                            .label("Target Region / Cluster")
                            .build(theme),
                        ))
                        .col(Col::new(
                            12,
                            FormItem::new(
                                "wiz-treesel",
                                TreeSelect::new(
                                    "pro-wiz-topo",
                                    vec![TreeNode::new("mesh", "Service Mesh").children(vec![
                                        TreeNode::new("gateway", "Edge Gateway"),
                                        TreeNode::new("billing", "Billing Ledger"),
                                        TreeNode::new("gpu-pool", "GPU Render Pool"),
                                    ])],
                                )
                                .value(s.topology_val.as_deref())
                                .expanded(s.topology_expanded.clone())
                                .open(s.topology_open)
                                .on_toggle(|st: &mut ProState| st.topology_open = !st.topology_open)
                                .on_close(|st: &mut ProState, _| st.topology_open = false)
                                .on_select(|st: &mut ProState, k, _| st.topology_val = Some(k.to_owned()))
                                .on_expand(|st: &mut ProState, k, _| {
                                    if let Some(p) = st.topology_expanded.iter().position(|x| x == k) {
                                        st.topology_expanded.remove(p);
                                    } else {
                                        st.topology_expanded.push(k.to_owned());
                                    }
                                })
                                .build(theme, layer),
                            )
                            .label("Service Topology")
                            .build(theme),
                        ))
                        .build(theme),
                )
                .item(
                    FormItem::new(
                        "wiz-range",
                        RangePicker::new("pro-wiz-range", s.win_start, s.win_end, s.win_view)
                            .open(s.win_open)
                            .on_toggle(|st: &mut ProState| st.win_open = !st.win_open)
                            .on_close(|st: &mut ProState, _| st.win_open = false)
                            .on_pick(|st: &mut ProState, d, _| {
                                if st.win_start.is_none() || st.win_end.is_some() {
                                    st.win_start = Some(d);
                                    st.win_end = None;
                                } else {
                                    st.win_end = Some(d);
                                }
                            })
                            .on_view_change(|st: &mut ProState, m, _| st.win_view = m)
                            .build(theme, layer),
                    )
                    .label("Maintenance Window")
                    .build(theme),
                )
                .build(theme);

            col()
                .key("wiz-body-0")
                .w_full()
                .gap(16.0)
                .child(form)
                .child(
                    row().justify_end().child(
                        Button::new("Next: Canary & Manifest")
                            .key("pro-wiz-next0")
                            .primary()
                            .on_press(|st: &mut ProState| st.wizard_step = 1)
                            .build(theme),
                    ),
                )
        }
        1 => col()
            .key("wiz-body-1")
            .w_full()
            .gap(16.0)
            .child(
                Row::new()
                    .gutter(16.0, 12.0)
                    .col(Col::new(
                        12,
                        Transfer::new(
                            "pro-wiz-transfer",
                            vec![
                                TransferItem::new("node-01", "hz-canary-01"),
                                TransferItem::new("node-02", "hz-canary-02"),
                                TransferItem::new("node-03", "hz-canary-03"),
                                TransferItem::new("node-04", "sh-edge-01"),
                            ],
                        )
                        .titles("Available Nodes", "Canary Pool")
                        .on_toggle_item(|st: &mut ProState, right, k, _| {
                            if right {
                                st.canary_transfer.toggle_right(k);
                            } else {
                                st.canary_transfer.toggle_left(k);
                            }
                        })
                        .on_move(|st: &mut ProState, to_right, _| {
                            if to_right {
                                st.canary_transfer.move_to_right();
                            } else {
                                st.canary_transfer.move_to_left();
                            }
                        })
                        .build(&s.canary_transfer, theme),
                    ))
                    .col(Col::new(
                        12,
                        col()
                            .w_full()
                            .gap(12.0)
                            .child(
                                FormItem::new(
                                    "wiz-slider",
                                    Slider::new("pro-wiz-slider", s.rollout_pct)
                                        .marks(vec![(0.0, "0%"), (25.0, "25%"), (50.0, "50%"), (100.0, "100%")])
                                        .on_change(|st: &mut ProState, v, _| st.rollout_pct = v)
                                        .build(theme),
                                )
                                .label(format!("Canary Traffic ({:.0}%)", s.rollout_pct))
                                .build(theme),
                            )
                            .child(
                                FormItem::new(
                                    "wiz-rollback",
                                    Switch::new("pro-wiz-rollback", s.auto_rollback)
                                        .label("Automatic Error Rollback")
                                        .checked_children("Auto")
                                        .unchecked_children("Manual")
                                        .on_change(|st: &mut ProState| st.auto_rollback = !st.auto_rollback)
                                        .build(theme),
                                )
                                .label("Automatic Error Rollback")
                                .build(theme),
                            )
                            .child(
                                Upload::new("pro-wiz-upload", s.manifest_files.clone())
                                    .dragger(true)
                                    .on_trigger(|st: &mut ProState, _| {
                                        let idx = st.manifest_files.len() + 1;
                                        st.manifest_files.push(UploadFile {
                                            uid: format!("m{idx}"),
                                            name: format!("canary-patch-{idx}.yaml"),
                                            status: UploadStatus::Done,
                                        });
                                    })
                                    .on_remove(|st: &mut ProState, uid, _| st.manifest_files.retain(|f| f.uid != uid))
                                    .build(theme),
                            ),
                    ))
                    .build(theme),
            )
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .child(
                        Button::new("Previous")
                            .key("pro-wiz-prev1")
                            .on_press(|st: &mut ProState| st.wizard_step = 0)
                            .build(theme),
                    )
                    .child(
                        Button::new("Publish Release")
                            .key("pro-wiz-publish")
                            .primary()
                            .on_press(|st: &mut ProState| {
                                st.wizard_step = 2;
                                st.notifications.open(
                                    NoticeKind::Success,
                                    "Release Published",
                                    format!("{} deployed to {} canary nodes.", st.release_tag.text, st.canary_transfer.target_keys.len()),
                                );
                            })
                            .build(theme),
                    ),
            ),
        _ => ResultView::new(ResultStatus::Success, format!("Release {} Verified", s.release_tag.text))
            .key("pro-wiz-result")
            .sub_title("Signed checksum and Canary pool rollout registered in cluster audit log.")
            .child(
                row()
                    .w_full()
                    .gap(24.0)
                    .center()
                    .child(
                        QrCode::new("pro-wiz-qr", format!("antd-release:{}", s.release_tag.text))
                            .size(120.0)
                            .build(theme),
                    )
                    .child(
                        Descriptions::new(vec![
                            DescriptionItem::text("Release Tag", s.release_tag.text.clone(), theme),
                            DescriptionItem::text("Cluster Path", s.region_path.join(" / "), theme),
                            DescriptionItem::text("Traffic Share", format!("{:.0}%", s.rollout_pct), theme),
                            DescriptionItem::text("Canary Nodes", format!("{}", s.canary_transfer.target_keys.len()), theme),
                        ])
                        .column(1)
                        .bordered(true)
                        .build(theme),
                    ),
            )
            .extra(
                row()
                    .gap(10.0)
                    .child(
                        Button::new("Start New Release")
                            .key("pro-wiz-reset")
                            .primary()
                            .on_press(|st: &mut ProState| st.wizard_step = 0)
                            .build(theme),
                    )
                    .child(
                        Button::new("Back to Dashboard")
                            .key("pro-wiz-done-dash")
                            .on_press(|st: &mut ProState| st.route = crate::ProRoute::Dashboard)
                            .build(theme),
                    ),
            )
            .build(theme),
    };

    Card::new()
        .key("pro-wiz-card")
        .title("Production Release Wizard")
        .extra(Tag::new(format!("Step {} / 3", s.wizard_step + 1)).preset(PresetColor::Blue).build(theme))
        .child(col().gap(20.0).child(steps).child(Divider::new().build(theme)).child(body))
        .build(theme)
}
