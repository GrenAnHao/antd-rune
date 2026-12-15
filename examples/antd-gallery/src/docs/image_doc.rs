//! Dedicated 1:1 Official Ant Design v6.7.3 `Image 图片` documentation page.

use antd_rune::data_display::image::{
    AntImage, ImageCoverPlacement, ImagePlaceholder, ImagePreviewGroup, PreviewImageItem,
};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Color, Cursor, El, TxHandler, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct ImageDocState {
    controlled_open: bool,
    scale_step: f32,
    generating_pct: f32,
    generating: bool,
    nested_modal: bool,
    group_current: usize,
}

impl Default for ImageDocState {
    fn default() -> Self {
        Self {
            controlled_open: false,
            scale_step: 0.5,
            generating_pct: 64.0,
            generating: false,
            nested_modal: false,
            group_current: 0,
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_image(meta, s, cx)
}

pub fn doc_image(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: ImageDocState = read_doc(cx, "state");

    // 1. Basic (`demo/basic.tsx` + `demo/fallback.tsx` + `demo/previewSrc.tsx`)
    let d_basic = row()
        .gap(16.0)
        .flex_wrap()
        .child(
            AntImage::new("img-doc-basic", "Ant Design Banner")
                .size(200.0, 140.0)
                .src("https://zos.alipayobjects.com/rmsportal/jkjgkEfvpUPVyRjUImniVslZfWPnJuuZ.png")
                .build(cx),
        )
        .child(
            AntImage::new("img-doc-fallback", "Broken")
                .size(200.0, 140.0)
                .fallback(true)
                .build(cx),
        )
        .child(
            AntImage::new("img-doc-prevsrc", "Blur Thumb -> HD")
                .size(200.0, 140.0)
                .gradient(theme.preset(PresetColor::Cyan).base, theme.preset(PresetColor::Purple).base)
                .preview_src("HD Lightbox Source")
                .build(cx),
        );

    // 2. PreviewGroup (`preview-group`, `preview-group-visible`, `preview-group-top-progress`)
    let group_items = vec![
        PreviewImageItem::new("Photo 1")
            .size(150.0, 120.0)
            .gradient(theme.primary.base, theme.preset(PresetColor::Cyan).base),
        PreviewImageItem::new("Photo 2")
            .size(150.0, 120.0)
            .gradient(theme.preset(PresetColor::Purple).base, theme.preset(PresetColor::Magenta).base),
        PreviewImageItem::new("Photo 3")
            .size(150.0, 120.0)
            .gradient(theme.success.base, theme.preset(PresetColor::Gold).base),
    ];
    let d_group = col()
        .gap(12.0)
        .child(
            ImagePreviewGroup::new("img-doc-grp")
                .items(group_items.clone())
                .count_render(|cur, total| format!("Current {cur} / Total {total}"))
                .on_change(|gs: &mut GalleryState, cur, _prev, _| {
                    mutate_doc::<ImageDocState>(gs, "image", "state", |d| d.group_current = cur);
                })
                .build(cx),
        )
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(
                    ImagePreviewGroup::new("img-doc-grp-single")
                        .items(group_items)
                        .visible_count(1)
                        .build(cx),
                )
                .child(
                    text(format!("Active group index: {} (click thumbnail to switch/zoom/pan)", st.group_current + 1))
                        .font(theme.font_sm())
                        .color(theme.color_text_secondary),
                ),
        );

    // 3. Controlled Preview (`demo/controlled-preview.tsx`)
    let d_controlled = col()
        .gap(12.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(text("scaleStep:").font(theme.font_base()).color(theme.color_text))
                .child(
                    InputNumber::new("img-doc-step", st.scale_step as f64)
                        .min(0.1)
                        .max(5.0)
                        .step(0.1)
                        .precision(1)
                        .width(100.0)
                        .on_change(|gs: &mut GalleryState, val, _| {
                            mutate_doc::<ImageDocState>(gs, "image", "state", |d| {
                                d.scale_step = val as f32;
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new("show image preview")
                        .key("img-doc-ctrl-btn")
                        .primary()
                        .on_press(|gs: &mut GalleryState| {
                            mutate_doc::<ImageDocState>(gs, "image", "state", |d| {
                                d.controlled_open = true;
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            AntImage::new("img-doc-controlled", "Controlled Preview")
                .size(180.0, 120.0)
                .scale_step(st.scale_step)
                .open(st.controlled_open)
                .on_open_change(|gs: &mut GalleryState, next, _| {
                    mutate_doc::<ImageDocState>(gs, "image", "state", |d| {
                        d.controlled_open = next;
                    });
                })
                .build(cx),
        );

    // 4. Placeholder (`demo/placeholder.tsx`)
    let d_placeholder = col()
        .gap(12.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new(if st.generating { "Reset Ready" } else { "Advance +25%" })
                        .key("img-doc-gen-btn")
                        .primary()
                        .on_press(|gs: &mut GalleryState| {
                            mutate_doc::<ImageDocState>(gs, "image", "state", |d| {
                                if d.generating_pct >= 100.0 {
                                    d.generating_pct = 25.0;
                                    d.generating = true;
                                } else {
                                    d.generating_pct = (d.generating_pct + 25.0).min(100.0);
                                    d.generating = d.generating_pct < 100.0;
                                }
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            row()
                .gap(12.0)
                .flex_wrap()
                .child(
                    AntImage::new("img-doc-ph-0", "0%")
                        .size(130.0, 130.0)
                        .loading(true)
                        .placeholder(ImagePlaceholder::Progress {
                            percent: Some(0.0),
                            label: None,
                        })
                        .build(cx),
                )
                .child(
                    AntImage::new("img-doc-ph-custom", "custom")
                        .size(130.0, 130.0)
                        .loading(true)
                        .placeholder(ImagePlaceholder::Custom(Slot::text("loading...")))
                        .build(cx),
                )
                .child(
                    AntImage::new("img-doc-ph-gen", "generating")
                        .size(130.0, 130.0)
                        .loading(st.generating || st.generating_pct < 100.0)
                        .placeholder(ImagePlaceholder::Progress {
                            percent: Some(st.generating_pct),
                            label: Some(format!("Generating {:.0}%", st.generating_pct)),
                        })
                        .build(cx),
                ),
        );

    // 5. Mask & CoverPlacement (`demo/mask.tsx`, `demo/coverPlacement.tsx`, `demo/preview-mask.tsx`)
    let d_mask = row()
        .gap(12.0)
        .flex_wrap()
        .child(
            AntImage::new("img-doc-mask-blur", "Blur")
                .size(110.0, 110.0)
                .mask_blur(true)
                .cover("blur")
                .build(cx),
        )
        .child(
            AntImage::new("img-doc-mask-top", "Top Cover")
                .size(110.0, 110.0)
                .cover_placement(ImageCoverPlacement::Top)
                .cover("Top")
                .build(cx),
        )
        .child(
            AntImage::new("img-doc-mask-bottom", "Bottom Cover")
                .size(110.0, 110.0)
                .cover_placement(ImageCoverPlacement::Bottom)
                .cover("Bottom")
                .build(cx),
        )
        .child(
            AntImage::new("img-doc-mask-none", "No Mask")
                .size(110.0, 110.0)
                .mask_enabled(false)
                .cover("No mask")
                .build(cx),
        );

    // 6. Custom Renderers (`demo/imageRender.tsx`, `demo/toolbarRender.tsx`, `demo/preview-imgInfo.tsx`)
    let d_custom = row()
        .gap(16.0)
        .flex_wrap()
        .child(
            AntImage::new("img-doc-custom-media", "Video / Info Card")
                .size(180.0, 120.0)
                .src("media-clip.mp4")
                .alt("custom preview")
                .no_actions()
                .image_render(|info, cx| {
                    let t = cx.theme();
                    col()
                        .w(360.0)
                        .h(220.0)
                        .radius(t.border_radius_lg)
                        .fill(hex(0x141924))
                        .center()
                        .gap(8.0)
                        .child(
                            AntIcon::new(&icons::PLAY_CIRCLE)
                                .size(44.0)
                                .color(t.primary.base)
                                .build(cx),
                        )
                        .child(
                            text(format!("{} | {:.0}x{:.0} @ {:.0}%", info.src, info.width, info.height, info.transform.scale * 100.0))
                                .font(t.font_sm())
                                .color(Color::WHITE),
                        )
                })
                .build(cx),
        )
        .child(
            ImagePreviewGroup::new("img-doc-toolbar")
                .item(PreviewImageItem::new("Logo 1").gradient(theme.primary.base, theme.info.base))
                .item(PreviewImageItem::new("Logo 2").gradient(theme.preset(PresetColor::Gold).base, theme.warning.base))
                .scale_range(1.0, 50.0)
                .toolbar_render(|info, cx| {
                    let t = cx.theme();
                    let pill = |k: &str, lbl: &str, h: TxHandler| {
                        el().key(k.to_owned())
                            .px(10.0)
                            .py(6.0)
                            .radius(14.0)
                            .fill(Color::WHITE.alpha(0.12))
                            .cursor(Cursor::Pointer)
                            .on_press(h)
                            .child(text(lbl.to_owned()).font(t.font_sm()).color(Color::WHITE))
                    };
                    row()
                        .gap(8.0)
                        .px(16.0)
                        .py(6.0)
                        .radius(100.0)
                        .fill(Color::BLACK.alpha(0.55))
                        .child(pill("tb-flipx", "FlipX", info.on_flip_x.clone()))
                        .child(pill("tb-rot", "Rot+90", info.on_rotate_right.clone()))
                        .child(pill("tb-zin", "Zoom+", info.on_zoom_in.clone()))
                        .child(pill("tb-reset", "Reset", info.on_reset.clone()))
                })
                .build(cx),
        );

    // 7. Nested in Modal (`demo/nested.tsx`)
    if st.nested_modal {
        let modal = Modal::new(
            "img-doc-modal",
            true,
            "Modal Preview",
            ImagePreviewGroup::new("img-doc-nested-grp")
                .item(PreviewImageItem::new("Nested A"))
                .item(PreviewImageItem::new("Nested B").gradient(theme.preset(PresetColor::Purple).base, theme.primary.base))
                .build(cx),
        )
        .on_cancel(|gs: &mut GalleryState, _| {
            mutate_doc::<ImageDocState>(gs, "image", "state", |d| d.nested_modal = false);
        })
        .on_ok(|gs: &mut GalleryState, _| {
            mutate_doc::<ImageDocState>(gs, "image", "state", |d| d.nested_modal = false);
        })
        .build(cx);
        cx.push_modal(modal);
    }
    let d_nested = Button::new("showModal")
        .key("img-doc-nested-btn")
        .on_press(|gs: &mut GalleryState| {
            mutate_doc::<ImageDocState>(gs, "image", "state", |d| d.nested_modal = true);
        })
        .build(cx);

    let d_fallback = AntImage::new("img-doc-fb-solo", "Fallback Broken")
        .size(200.0, 140.0)
        .fallback(true)
        .build(cx);

    let d_preview_src = AntImage::new("img-doc-prv-solo", "High Resolution")
        .size(200.0, 140.0)
        .preview_src("HD 2048px")
        .build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("img-basic", "基本用法 (basic)", "点击缩略图开启全屏 Lightbox 预览，支持滚轮缩放、拖拽平移、旋转、镜像翻转与重置。", "AntImage::new(\"img\", \"Hero\").size(200.0, 140.0).build(cx)", d_basic),
            CodeBoxSpec::new("img-fallback", "容错处理 (fallback)", "加载失败显示占位符与损毁图像容错态。", "AntImage::new(\"img\", \"Broken\").fallback(true).build(cx)", d_fallback),
            CodeBoxSpec::new("img-preview", "自定义高清预览图 (previewSrc / preview)", "缩略图与弹层放大图可使用不同的高清资源地址。", "AntImage::new(\"img\", \"HD\").preview_src(\"HD\").build(cx)", d_preview_src),
            CodeBoxSpec::new("img-preview-group", "多图预览相册 (PreviewGroup)", "支持多张图片组预览、左右切换箭头、键盘方向键与自定义 countRender 顶部计数器。", "ImagePreviewGroup::new(\"grp\").items(items).count_render(|c, t| ...).build(cx)", d_group),
            CodeBoxSpec::new("img-controlled", "受控预览与缩放步长 (scaleStep)", "通过外部状态 open / on_open_change 与 InputNumber 控制缩放增量。", "AntImage::new(\"img\", \"Ctrl\").open(open).scale_step(step).on_open_change(...).build(cx)", d_controlled),
            CodeBoxSpec::new("img-placeholder", "渐进加载与进度占位 (placeholder)", "对照 placeholder.tsx：支持环形进度指示器、动态百分比更新及自定义加载占位。", "AntImage::new(\"img\", \"Gen\").loading(true).placeholder(ImagePlaceholder::Progress { .. }).build(cx)", d_placeholder),
            CodeBoxSpec::new("img-mask", "遮罩风格与封面位置 (mask & coverPlacement)", "支持高斯模糊 backdrop_blur、顶部/底部/居中封面与禁用遮罩层。", "AntImage::new(\"img\", \"Blur\").mask_blur(true).cover_placement(ImageCoverPlacement::Top).build(cx)", d_mask),
            CodeBoxSpec::new("img-custom-render", "自定义预览节点与工具栏 (imageRender / toolbarRender)", "在 Lightbox 弹窗中注入自定义媒体内容节点或完全接管操作工具栏。", "AntImage::new(...).image_render(|info, cx| ...).toolbar_render(|info, cx| ...).build(cx)", d_custom),
            CodeBoxSpec::new("img-nested", "Modal 内嵌套相册预览 (nested)", "在打开的 Modal 中再触发 ImagePreviewGroup，弹窗 z-order 与 Escape 退栈互不干扰。", "Modal::new(...).content(ImagePreviewGroup::new(...).build(cx)).build(cx)", d_nested),
        ],
        vec![
            ApiRow::new("preview_src / fallback", "高清预览地址 / 加载失败容错占位", "String / bool", "None / false"),
            ApiRow::new("scale_step / scale_range", "缩放步进与最小/最大缩放倍率范围", "f32 / (f32, f32)", "0.25 / (0.5, 3.0)"),
            ApiRow::new("mask_blur / cover_placement", "预览遮罩磨砂与封面停靠方位", "bool / ImageCoverPlacement", "false / Center"),
            ApiRow::new("image_render / toolbar_render", "自定义预览画布与底部工具栏渲染器", "Fn(&ImagePreviewCtx, &UiCtx) -> El", "None"),
            ApiRow::new("ImagePreviewGroup", "多图相册容器（前后切换、计数、键盘导航与拖拽）", "ImagePreviewGroup", "-"),
            ApiRow::new("parts", "语义化结构样式覆盖", "PartModifiers<ImagePart>", "Default"),
        ],
        vec![
            TokenRow::new("previewOperationSize", "工具栏按钮尺寸", "f32", "36.0"),
            TokenRow::new("maskBg", "预览遮罩默认透明度背景", "Color", "rgba(0,0,0,0.50)"),
        ],
    )
}
