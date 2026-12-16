//! Standalone Ant Design v6.7.3 documentation page for `Upload`
//! (existing demos + all 14 official mapped demos: basic, avatar, fileList, paste, directory,
//! upload-manually, upload-png-only, preview-file, max-count, transform-file,
//! upload-with-aliyun-oss, upload-custom-action-icon, crop-image, customize-progress-bar).

use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct UploadDocLocal {
    default_files: Vec<UploadFile>,
    controlled_files: Vec<UploadFile>,
    manual_files: Vec<UploadFile>,
    avatar_card_files: Vec<UploadFile>,
    avatar_circle_files: Vec<UploadFile>,
}

impl Default for UploadDocLocal {
    fn default() -> Self {
        Self {
            default_files: vec![
                UploadFile {
                    uid: "1".into(),
                    name: "xxx.png".into(),
                    status: UploadStatus::Uploading(33),
                },
                UploadFile {
                    uid: "2".into(),
                    name: "yyy.png".into(),
                    status: UploadStatus::Done,
                },
                UploadFile {
                    uid: "3".into(),
                    name: "zzz.png".into(),
                    status: UploadStatus::Error,
                },
            ],
            controlled_files: vec![UploadFile {
                uid: "c-1".into(),
                name: "xxx.png".into(),
                status: UploadStatus::Done,
            }],
            manual_files: Vec::new(),
            avatar_card_files: Vec::new(),
            avatar_circle_files: Vec::new(),
        }
    }
}

pub fn doc_upload(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let loc = read_doc::<UploadDocLocal>(cx, "upload");

    // 1. Existing up-click (defaultFileList.tsx)
    let d_click = Upload::new("up-doc-click", loc.default_files.clone())
        .button_text("Upload")
        .on_change(|st: &mut GalleryState, files, _| {
            let mut added = None;
            mutate_doc::<UploadDocLocal>(st, "upload", "upload", |l| {
                if files.len() > l.default_files.len() {
                    added = files.last().map(|f| f.name.clone());
                }
                l.default_files = files.to_vec();
            });
            if let Some(name) = added {
                st.feedback.message.success(format!("已上传 {name}"));
            }
        })
        .build(cx);

    // 2. up-basic (basic.tsx)
    let d_basic = Upload::new("up-doc-basic", Vec::new())
        .button_text("Click to Upload")
        .build(cx);

    // 3. up-avatar (avatar.tsx: picture-card + picture-circle side by side)
    let d_avatar = row()
        .flex_wrap()
        .gap(16.0)
        .child(
            Upload::new("up-doc-avatar", loc.avatar_card_files.clone())
                .picture_card()
                .show_upload_list(false)
                .button_text("Upload")
                .max_count(1)
                .accept("image/*")
                .on_change(|st: &mut GalleryState, files, _| {
                    mutate_doc::<UploadDocLocal>(st, "upload", "upload", |l| {
                        l.avatar_card_files = files.to_vec();
                    });
                })
                .build(cx),
        )
        .child(
            Upload::new("up-doc-avatar-circle", loc.avatar_circle_files.clone())
                .picture_circle()
                .show_upload_list(false)
                .button_text("Upload")
                .max_count(1)
                .accept("image/*")
                .on_change(|st: &mut GalleryState, files, _| {
                    mutate_doc::<UploadDocLocal>(st, "upload", "upload", |l| {
                        l.avatar_circle_files = files.to_vec();
                    });
                })
                .build(cx),
        );

    // 4. Existing up-dragger (drag.tsx)
    let d_dragger = Upload::new("up-doc-drag", Vec::new())
        .dragger(true)
        .title("Click or drag file to this area to upload")
        .hint("Support for a single or bulk upload. Strictly prohibited from uploading company data or other banned files.")
        .build(cx);

    // 5. Existing up-picture-card (picture-card.tsx / picture-circle.tsx)
    let pic_files = vec![
        UploadFile {
            uid: "pc-1".into(),
            name: "image.png".into(),
            status: UploadStatus::Done,
        },
        UploadFile {
            uid: "pc-2".into(),
            name: "image.png".into(),
            status: UploadStatus::Uploading(50),
        },
        UploadFile {
            uid: "pc-3".into(),
            name: "image.png".into(),
            status: UploadStatus::Error,
        },
    ];
    let d_cards = col()
        .w_full()
        .gap(12.0)
        .child(
            Upload::new("up-doc-card", pic_files.clone())
                .picture_card()
                .button_text("Upload")
                .max_count(8)
                .build(cx),
        )
        .child(
            Upload::new("up-doc-circle", pic_files)
                .picture_circle()
                .button_text("Upload")
                .max_count(8)
                .build(cx),
        );

    // 6. Existing up-picture-style (picture-style.tsx)
    let pic_style_files = vec![
        UploadFile {
            uid: "ps-1".into(),
            name: "xxx.png".into(),
            status: UploadStatus::Uploading(33),
        },
        UploadFile {
            uid: "ps-2".into(),
            name: "yyy.png".into(),
            status: UploadStatus::Done,
        },
        UploadFile {
            uid: "ps-3".into(),
            name: "zzz.png".into(),
            status: UploadStatus::Error,
        },
    ];
    let d_picture = Upload::new("up-doc-pic", pic_style_files)
        .picture()
        .button_text("Upload")
        .button_primary(true)
        .max_count(5)
        .build(cx);

    // 7. up-fileList (controlled)
    let d_filelist = col()
        .w_full()
        .gap(8.0)
        .child(
            Upload::new("up-doc-filelist", loc.controlled_files.clone())
                .button_text("Upload")
                .on_change(|st: &mut GalleryState, files, _| {
                    mutate_doc::<UploadDocLocal>(st, "upload", "upload", |l| {
                        l.controlled_files = files.to_vec();
                    });
                })
                .build(cx),
        );

    // 8. up-paste (paste.tsx)
    let d_paste = Upload::new("up-doc-paste", Vec::new())
        .pastable(true)
        .button_text("Paste or click to upload")
        .build(cx);

    // 9. up-directory
    let d_dir = Upload::new("up-doc-dir", Vec::new())
        .directory(true)
        .button_text("Upload Directory")
        .build(cx);

    // 10. up-upload-manually
    let d_manual = Upload::new("up-doc-manual", loc.manual_files.clone())
        .manual(true)
        .button_text("Select File")
        .on_change(|st: &mut GalleryState, files, _| {
            mutate_doc::<UploadDocLocal>(st, "upload", "upload", |l| {
                l.manual_files = files.to_vec();
            });
        })
        .on_start_upload(|st: &mut GalleryState, _| {
            mutate_doc::<UploadDocLocal>(st, "upload", "upload", |l| {
                for f in &mut l.manual_files {
                    f.status = UploadStatus::Done;
                }
            });
            st.feedback.message.success("上传成功");
        })
        .build(cx);

    // 11. up-upload-png-only
    let d_png = Upload::new("up-doc-png", Vec::new())
        .accept(".png")
        .before_upload(|name| {
            if name.to_ascii_lowercase().ends_with(".png") {
                Ok(())
            } else {
                Err(format!("{name} is not a png file"))
            }
        })
        .button_text("Upload png only")
        .build(cx);

    // 12. up-preview-file (preview-file.tsx)
    let d_preview = Upload::new("up-doc-preview", Vec::new())
        .picture()
        .button_text("Upload")
        .build(cx);

    // 13. up-max-count (max-count.tsx)
    let d_max_count = col()
        .w_full()
        .gap(24.0)
        .child(
            Upload::new("up-doc-mc1", Vec::new())
                .picture()
                .max_count(1)
                .button_text("Upload (Max: 1)")
                .build(cx),
        )
        .child(
            Upload::new("up-doc-mc3", Vec::new())
                .picture()
                .max_count(3)
                .button_text("Upload (Max: 3)")
                .build(cx),
        );

    // 14. up-transform-file (transform-file.tsx)
    let d_transform = Upload::new("up-doc-transform", Vec::new())
        .picture()
        .transform_name(|name| format!("watermarked_{name}"))
        .button_text("Upload")
        .build(cx);

    // 15. up-upload-with-aliyun-oss (upload-with-aliyun-oss.tsx)
    let d_oss = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(text("Photos :").font(theme.font_base()).color(theme.color_text))
        .child(
            Upload::new("up-doc-oss", Vec::new())
                .button_text("Click to Upload")
                .build(cx),
        );

    // 16. up-upload-custom-action-icon
    let custom_cfg = UploadShowListConfig::new()
        .show_download_icon(true)
        .download_icon(&icons::DOWNLOAD)
        .show_remove_icon(true)
        .remove_icon(&icons::STAR)
        .extra(|_| "(1.18MB)".to_owned());
    let d_custom_icons = Upload::new(
        "up-doc-custom-act",
        vec![
            UploadFile {
                uid: "ca-1".into(),
                name: "xxx.png".into(),
                status: UploadStatus::Done,
            },
            UploadFile {
                uid: "ca-2".into(),
                name: "yyy.png".into(),
                status: UploadStatus::Done,
            },
            UploadFile {
                uid: "ca-3".into(),
                name: "zzz.png".into(),
                status: UploadStatus::Error,
            },
        ],
    )
    .button_text("Upload")
    .show_upload_list_config(custom_cfg)
    .on_download(|st: &mut GalleryState, uid, _| {
        st.feedback.message.info(format!("下载文件 {uid}"));
    })
    .build(cx);

    // 17. up-crop-image
    let d_crop = Upload::new(
        "up-doc-crop",
        vec![UploadFile {
            uid: "cr-1".into(),
            name: "image.png".into(),
            status: UploadStatus::Done,
        }],
    )
    .picture_card()
    .button_text("Upload")
    .crop_image(true)
    .max_count(5)
    .build(cx);

    // 18. up-customize-progress-bar
    let prog_cfg = UploadProgressConfig::new()
        .stroke_gradient(hex(0x108EE9), hex(0x87D068))
        .stroke_width(3.0)
        .format(|pct| format!("{pct}%"));
    let d_progress = Upload::new("up-doc-progress", Vec::new())
        .button_text("Click to Upload")
        .progress_config(prog_cfg)
        .build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("up-basic", "点击上传", "经典款式，用户点击按钮弹出文件选择框。", "Upload::new(\"up\", files).build(cx)", d_basic),
            CodeBoxSpec::new("up-click", "受控列表与删除", "受控添加及删除多态文件条目。", "Upload::new(\"up\", files).on_trigger(...).on_remove(...).build(cx)", d_click),
            CodeBoxSpec::new("up-avatar", "用户头像 (Avatar)", "隐藏文件列表并将首张上传结果直接内嵌展示于卡片框内，支持切换圆形样式。", "Upload::new(\"up\", files).picture_card().show_upload_list(false).build(cx)", d_avatar),
            CodeBoxSpec::new("up-fileList", "已上传的文件列表控制", "完全受控维护多文件列表。", "Upload::new(\"up\", loc.files).on_trigger(...).build(cx)", d_filelist),
            CodeBoxSpec::new("up-picture-card", "照片墙与圆形照片墙", "支持 picture_card 与 picture_circle，悬停遮罩内置预览弹窗与删除操作。", "Upload::new(\"up\", files).picture_card().build(cx)", d_cards).ribbon("5.2+"),
            CodeBoxSpec::new("up-picture-style", "图片列表样式", "上传文件为图片时以 66px 高度缩略图卡片展示。", "Upload::new(\"up\", files).picture().build(cx)", d_picture),
            CodeBoxSpec::new("up-dragger", "拖拽上传 (Dragger)", "点击或拖拽文件至高亮虚线区域上传，悬停与拖入态同步变化。", "Upload::new(\"up\", files).dragger(true).build(cx)", d_dragger),
            CodeBoxSpec::new("up-directory", "文件夹上传 (Directory)", "开启 directory(true) 通过 cx.host().pick_folder() 上传整个目录。", "Upload::new(\"up\", files).directory(true).build(cx)", d_dir),
            CodeBoxSpec::new("up-paste", "粘贴上传 (Pastable)", "开启 pastable(true) 支持 Ctrl/Cmd+V 从剪贴板直接创建上传文件。", "Upload::new(\"up\", files).pastable(true).build(cx)", d_paste),
            CodeBoxSpec::new("up-upload-manually", "手动上传 (Manual)", "先暂存待传文件，点击 Start Upload 后批量完成状态迁移。", "Upload::new(\"up\", files).manual(true).on_start_upload(...).build(cx)", d_manual),
            CodeBoxSpec::new("up-upload-png-only", "只上传 PNG (Before Upload)", "配合 accept 与 before_upload 拦截非法扩展名并给出错误提示。", "Upload::new(\"up\", files).accept(\".png\").before_upload(...).build(cx)", d_png),
            CodeBoxSpec::new("up-preview-file", "自定义文件预览弹窗", "内置旋转与缩放操作工具栏的 Modal 文件预览窗口，支持 Escape 返回焦点。", "Upload::new(\"up\", files).picture_card().build(cx)", d_preview),
            CodeBoxSpec::new("up-max-count", "限制数量 (Max Count)", "max_count(1) 替换旧文件，max_count(3) 到达上限隐藏添加框。", "Upload::new(\"up\", files).max_count(1).build(cx)", d_max_count),
            CodeBoxSpec::new("up-transform-file", "上传前文件名变换", "通过 transform_name 在入队前修改上传文件名。", "Upload::new(\"up\", files).transform_name(|n| ...).build(cx)", d_transform),
            CodeBoxSpec::new("up-upload-with-aliyun-oss", "阿里云 OSS 表单直传", "演示签名元数据配合自定义直传触发。", "Upload::new(\"up-oss\", files).build(cx)", d_oss),
            CodeBoxSpec::new("up-upload-custom-action-icon", "自定义交互图标与扩展信息", "通过 UploadShowListConfig 替换下载/删除图标并追加文件大小信息。", "Upload::new(\"up\", files).show_upload_list_config(cfg).build(cx)", d_custom_icons),
            CodeBoxSpec::new("up-crop-image", "上传前裁切图片 (Crop Modal)", "点击图片预览打开带 1:1 / 4:3 / 16:9 裁切比例与缩放旋转的编辑弹窗。", "Upload::new(\"up\", files).picture_card().crop_image(true).build(cx)", d_crop),
            CodeBoxSpec::new("up-customize-progress-bar", "自定义进度条样式", "渐变进度条与自定义百分比格式化器。", "Upload::new(\"up\", files).progress_config(cfg).build(cx)", d_progress),
        ],
        vec![
            ApiRow::new("directory / pastable / manual", "目录选择、粘贴上传与手动触发队列", "bool", "false"),
            ApiRow::new("accept / before_upload", "文件类型限制与上传前校验钩子", "Option / Fn", "None"),
            ApiRow::new("crop_image", "开启带比例裁切编辑的 Modal 预览窗", "bool", "false"),
            ApiRow::new("show_upload_list_config", "自定义图标与附加文本", "UploadShowListConfig", "默认显示预览/删除"),
            ApiRow::new("progress_config", "自定义渐变进度条宽与文案格式化", "UploadProgressConfig", "默认 2px 主色"),
            ApiRow::new("parts", "子部件扩展插槽 (UploadPart)", "PartModifiers<UploadPart>", "默认空"),
        ],
        vec![
            TokenRow::new("colorPrimary", "拖拽悬停与进度条高亮主色", "Color", "#1677ff"),
            TokenRow::new("colorFillAlter", "照片墙添加块与拖拽框填充色", "Color", "rgba(0,0,0,0.02)"),
        ],
    )
}
