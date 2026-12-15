//! Dedicated official Ant Design v6.7.3 doc pages for `Transfer` and `Upload`.
//! `TimePicker` and `TreeSelect` live in standalone `time_picker_doc.rs` and `tree_select_doc.rs`.

use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Default)]
struct TransferLocal {
    disabled: bool,
    oneway: TransferState,
}

impl TransferLocal {
    fn seeded() -> Self {
        Self {
            disabled: false,
            oneway: TransferState {
                target_keys: vec!["ow2".into(), "ow4".into()],
                left_checked: vec!["ow1".into()],
                right_checked: Vec::new(),
            },
        }
    }
}

#[derive(Clone, Default)]
struct UploadLocal {
    preview_msg: Option<String>,
}

pub(super) fn doc_transfer(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let tr_local = cx
        .store()
        .get_or_insert_with(cx.scope(), "transfer", TransferLocal::seeded);
    let (tr_dis, ow_state) = (tr_local.disabled, tr_local.oneway);

    let basic_items = || {
        vec![
            TransferItem::new("k1", "content1 · Button"),
            TransferItem::new("k2", "content2 · Select"),
            TransferItem::new("k3", "content3 · Table"),
            TransferItem::new("k4", "content4 · Modal"),
            TransferItem::new("k5", "content5 · Tree").disabled(true),
        ]
    };
    let search_items = || {
        vec![
            TransferItem::new("s1", "Design Tokens v6"),
            TransferItem::new("s2", "WGPU DX12 Renderer"),
            TransferItem::new("s3", "AccessKit Semantics"),
            TransferItem::new("s4", "Spring Physics"),
            TransferItem::new("s5", "Flex & Grid Layout"),
            TransferItem::new("s6", "Zero-Drift Overlays"),
        ]
    };
    let oneway_items = || {
        vec![
            TransferItem::new("ow1", "Alert"),
            TransferItem::new("ow2", "Drawer"),
            TransferItem::new("ow3", "Modal"),
            TransferItem::new("ow4", "Notification"),
            TransferItem::new("ow5", "Popconfirm").disabled(true),
        ]
    };

    let d_basic = col()
        .gap(12.0)
        .items_start()
        .child(
            Transfer::new("tr-doc-main", basic_items())
                .titles("Source 源列表", "Target 目标列表")
                .disabled(tr_dis)
                .on_toggle_item(|st: &mut GalleryState, right, k, _| {
                    if right { st.transfer.toggle_right(k); } else { st.transfer.toggle_left(k); }
                })
                .on_move(|st: &mut GalleryState, to_right, _| {
                    if to_right { st.transfer.move_to_right(); } else { st.transfer.move_to_left(); }
                })
                .build(&s.transfer, cx),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(text("Disabled:").font(theme.font_base()).color(theme.color_text_secondary))
                .child(
                    Switch::new("tr-doc-dis-sw", tr_dis)
                        .small(true)
                        .on_change(|st: &mut GalleryState| {
                            mutate_doc::<TransferLocal>(st, "transfer", "transfer", |l| {
                                if l.oneway.target_keys.is_empty() && l.oneway.left_checked.is_empty() {
                                    *l = TransferLocal::seeded();
                                }
                                l.disabled = !l.disabled;
                            });
                        })
                        .build(cx),
                ),
        );

    let search_init = TransferState {
        target_keys: vec!["s2".into(), "s5".into()],
        left_checked: Vec::new(),
        right_checked: Vec::new(),
    };
    let d_search = Transfer::new("tr-doc-search", search_items())
        .titles("Source", "Target")
        .show_search(true)
        .operations("to right", "to left")
        .list_size(230.0, 268.0)
        .build(&search_init, cx);

    let d_oneway = Transfer::new("tr-doc-oneway", oneway_items())
        .titles("Source", "Target")
        .one_way(true)
        .on_toggle_item(|st: &mut GalleryState, right, k, _| {
            mutate_doc::<TransferLocal>(st, "transfer", "transfer", |l| {
                if right { l.oneway.toggle_right(k); } else { l.oneway.toggle_left(k); }
            });
        })
        .on_move(|st: &mut GalleryState, to_right, _| {
            mutate_doc::<TransferLocal>(st, "transfer", "transfer", |l| {
                if to_right { l.oneway.move_to_right(); }
            });
        })
        .on_remove_target(|st: &mut GalleryState, k, _| {
            mutate_doc::<TransferLocal>(st, "transfer", "transfer", |l| l.oneway.remove_from_right(k));
        })
        .build(&ow_state, cx);

    let d_status = col()
        .gap(16.0)
        .child(
            Transfer::new("tr-doc-err", basic_items())
                .titles("Error Source", "Error Target")
                .status(ValidateStatus::Error)
                .list_size(196.0, 180.0)
                .build(&TransferState::default(), cx),
        )
        .child(
            Transfer::new("tr-doc-warn", basic_items())
                .titles("Warning Source", "Warning Target")
                .status(ValidateStatus::Warning)
                .list_size(196.0, 180.0)
                .build(&TransferState::default(), cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        false,
        vec![
            CodeBoxSpec::new("tr-basic", "基本用法与禁用切换", "40px 头部含三态全选与条目计数，选中行呈现主色浅底高亮，支持单项禁用与整体禁用切换。", "Transfer::new(\"tr\", items).titles(\"Source\", \"Target\").on_toggle_item(...).on_move(...).build(&s.transfer, &theme)", d_basic),
            CodeBoxSpec::new("tr-search", "带搜索框与自定义操作文案", "开启 show_search(true) 在双栏顶部渲染实时键盘搜索过滤框，并配合 operations 自定义操作按钮文案。", "Transfer::new(\"tr-s\", items).show_search(true).operations(\"to right\", \"to left\").build(&state, &theme)", d_search).ribbon("6.0+"),
            CodeBoxSpec::new("tr-oneway", "单向样式 (oneWay)", "开启 one_way(true) 仅保留向右穿梭按钮，目标栏每行直接提供删除图标一键移回源列表。", "Transfer::new(\"tr-ow\", items).one_way(true).on_remove_target(...).build(&state, &theme)", d_oneway),
            CodeBoxSpec::new("tr-status", "自定义状态", "使用 status(ValidateStatus::Error | Warning) 为双栏穿梭框添加校验边框。", "Transfer::new(\"tr-err\", items).status(ValidateStatus::Error).build(&state, &theme)", d_status),
        ],
        vec![
            ApiRow::new("items / titles", "数据源列表与左右双栏标题", "Vec<TransferItem> / (&str, &str)", "[] / (\"Source\", \"Target\")"),
            ApiRow::new("TransferState", "管理 target_keys / left_checked / right_checked", "TransferState", "Default"),
            ApiRow::new("show_search", "在左右双栏顶部显示实时搜索框", "bool", "false"),
            ApiRow::new("one_way", "展示为单向样式（目标栏逐行删除）", "bool", "false"),
            ApiRow::new("operations", "中间操作按钮自定义文案", "Option<(String, String)>", "None (> / <)"),
            ApiRow::new("status / disabled", "校验状态 (Error | Warning) / 整体禁用开关", "ValidateStatus / bool", "- / false"),
            ApiRow::new("list_size / show_select_all", "单栏宽高 / 是否显示头部全选复选框", "(f32, f32) / bool", "(212, 240) / true"),
            ApiRow::new("on_toggle_item / on_move / on_remove_target", "勾选、穿梭与单向删除回调", "Fn(...)", "-"),
        ],
        vec![
            TokenRow::new("listWidth / listWidthLG", "穿梭框默认 / 带搜索单栏宽度", "f32", "180.0~212.0 / 250.0"),
            TokenRow::new("listHeight", "穿梭框单栏默认高度", "f32", "200.0~240.0"),
            TokenRow::new("headerHeight / itemHeight", "面板头部与列表行高度", "f32", "40.0 / 32.0"),
            TokenRow::new("itemPaddingBlock", "列表项垂直内边距", "f32", "5.0"),
        ],
    )
}

pub(super) fn doc_upload(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let preview_msg = read_doc::<UploadLocal>(cx, "upload").preview_msg;
    let mut demo_files = s.upload_files.clone();
    if !demo_files.iter().any(|f| f.status == UploadStatus::Error) {
        demo_files.push(UploadFile {
            uid: "err-sample".into(),
            name: "corrupted-archive.bin".into(),
            status: UploadStatus::Error,
        });
    }

    let d_click = Upload::new("up-doc-btn", demo_files)
        .on_trigger(|st: &mut GalleryState, _| {
            let n = st.upload_files.len() + 1;
            st.upload_files.push(UploadFile {
                uid: format!("f{n}"),
                name: format!("release-asset-{n}.tar.gz"),
                status: UploadStatus::Done,
            });
        })
        .on_remove(|st: &mut GalleryState, uid, _| st.upload_files.retain(|f| f.uid != uid))
        .build(cx);

    let d_dragger = Upload::new("up-doc-drag", s.upload_files.clone())
        .dragger(true)
        .on_trigger(|st: &mut GalleryState, _| {
            let n = st.upload_files.len() + 1;
            st.upload_files.push(UploadFile {
                uid: format!("f{n}"),
                name: format!("dragger-bundle-{n}.wasm"),
                status: UploadStatus::Done,
            });
        })
        .on_remove(|st: &mut GalleryState, uid, _| st.upload_files.retain(|f| f.uid != uid))
        .build(cx);

    let card_init = vec![
        UploadFile { uid: "p1".into(), name: "hero-banner.png".into(), status: UploadStatus::Done },
        UploadFile { uid: "p2".into(), name: "uploading.png".into(), status: UploadStatus::Uploading(58) },
        UploadFile { uid: "p3".into(), name: "broken.png".into(), status: UploadStatus::Error },
    ];
    let circle_init = vec![
        UploadFile { uid: "c1".into(), name: "avatar.png".into(), status: UploadStatus::Done },
    ];
    let mut d_cards = col()
        .w_full()
        .gap(14.0)
        .child(
            Upload::new("up-doc-pic-card", card_init)
                .picture_card()
                .max_count(5)
                .on_preview(|st: &mut GalleryState, uid, _| {
                    mutate_doc::<UploadLocal>(st, "upload", "upload", |l| {
                        l.preview_msg = Some(format!("正在预览文件: {uid}"));
                    });
                })
                .build(cx),
        )
        .child(
            Upload::new("up-doc-pic-circle", circle_init)
                .picture_circle()
                .max_count(3)
                .build(cx),
        );
    if let Some(msg) = preview_msg {
        d_cards = d_cards.child(Tag::new(msg).preset(PresetColor::Blue).build(cx));
    }

    let pic_list_init = vec![
        UploadFile { uid: "pl1".into(), name: "antd-v6-overview.png".into(), status: UploadStatus::Done },
        UploadFile { uid: "pl2".into(), name: "dx12-capture.png".into(), status: UploadStatus::Uploading(64) },
        UploadFile { uid: "pl3".into(), name: "invalid.png".into(), status: UploadStatus::Error },
    ];
    let d_picture = col()
        .w_full()
        .gap(12.0)
        .child(
            Upload::new("up-doc-pic-list", pic_list_init)
                .picture()
                .button_text("Upload Picture")
                .build(cx),
        )
        .child(
            Upload::new("up-doc-max1", vec![UploadFile { uid: "m1".into(), name: "latest.pdf".into(), status: UploadStatus::Done }])
                .max_count(1)
                .button_text("Upload (Max: 1)")
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("up-click", "点击上传与多态文件列表", "支持 Done 附件图标、Uploading 旋转加载图标 + 2px 进度条、Error 红色错误态及悬停显现删除图标。", "Upload::new(\"up\", s.files.clone()).on_trigger(...).on_remove(...).build(&theme)", d_click),
            CodeBoxSpec::new("up-dragger", "拖拽上传 (Upload.Dragger)", "开启 .dragger(true) 渲染虚线边框与 48px 主色 INBOX 图标区域，悬停边框高亮为主色。", "Upload::new(\"up-drag\", s.files.clone()).dragger(true).build(&theme)", d_dragger),
            CodeBoxSpec::new("up-picture-card", "照片墙与圆形照片墙", "支持 picture_card() (102×102 方形圆角) 与 picture_circle() (圆形)，悬停呈现暗色遮罩与预览/删除操作。", "Upload::new(\"up-card\", files).picture_card().max_count(5).build(&theme)", d_cards).ribbon("5.2+"),
            CodeBoxSpec::new("up-picture-style", "图片列表样式与数量限制", "picture() 渲染 66px 高度的缩略图卡片列表；max_count(1) 每次上传自动替换最新文件。", "Upload::new(\"up-pic\", files).picture().max_count(1).build(&theme)", d_picture),
        ],
        vec![
            ApiRow::new("files", "当前上传文件列表", "Vec<UploadFile>", "[]"),
            ApiRow::new("list_type", "内建列表样式 (Text | Picture | PictureCard | PictureCircle)", "UploadListType", "Text"),
            ApiRow::new("dragger", "拖拽大面板形态开关", "bool", "false"),
            ApiRow::new("max_count", "限制上传数量（为 1 时自动替换最新文件）", "Option<usize>", "None"),
            ApiRow::new("button_text / title / hint", "按钮文案 / 拖拽区主提示与副说明文案", "Option<String>", "官方默认文案"),
            ApiRow::new("disabled", "是否禁用上传交互", "bool", "false"),
            ApiRow::new("UploadStatus", "文件状态 (Done | Uploading(u8) | Error)", "UploadStatus", "Done"),
            ApiRow::new("on_trigger / on_remove / on_preview", "触发上传、移除与预览回调", "Fn(...)", "-"),
        ],
        vec![
            TokenRow::new("pictureCardSize", "照片墙卡片宽高 (controlHeightLG × 2.55)", "f32", "102.0"),
            TokenRow::new("uploadThumbnailSize", "图片列表缩略图与拖拽 INBOX 图标尺寸", "f32", "48.0"),
            TokenRow::new("actionsColor", "文件操作图标默认色", "Color", "rgba(0,0,0,0.45)"),
            TokenRow::new("colorFillAlter", "拖拽区与照片墙上传格默认背景色", "Color", "#FAFAFA / #1D1D1D"),
            TokenRow::new("colorBgMask", "照片墙悬停操作遮罩背景色", "Color", "rgba(0,0,0,0.45)"),
        ],
    )
}
