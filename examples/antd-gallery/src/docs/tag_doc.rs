//! Dedicated 1:1 Official Ant Design v6.7.3 `Tag 标签` documentation page.

use antd_rune::data_display::tag::{
    CheckableTag, Tag, TagColor, TagGroup, TagGroupItem, TagPart, TagVariant,
};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, Key, KeyEvent, KeyHandler, TextEdit, col, row, text, text_input};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct TagDocState {
    control_tags: Vec<String>,
    control_adding: bool,
    control_edit: TextEdit,
    anim_tags: Vec<String>,
    anim_adding: bool,
    anim_edit: TextEdit,
    checkable: [bool; 4],
    draggable_order: Vec<String>,
    last_closed_msg: Option<String>,
}

impl Default for TagDocState {
    fn default() -> Self {
        Self {
            control_tags: vec!["Unremovable".into(), "Tag 2".into(), "Tag 3".into()],
            control_adding: false,
            control_edit: TextEdit::default(),
            anim_tags: vec!["Tag 1".into(), "Tag 2".into(), "Tag 3".into()],
            anim_adding: false,
            anim_edit: TextEdit::default(),
            checkable: [true, false, false, false],
            draggable_order: vec!["Tag 1".into(), "Tag 2".into(), "Tag 3".into()],
            last_closed_msg: None,
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_tag(meta, s, cx)
}

pub fn doc_tag(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: TagDocState = read_doc(cx, "state");

    // 1. Basic & Customize & Disabled (`demo/basic.tsx`, `demo/customize.tsx`, `demo/disabled.tsx`)
    let d_basic = col()
        .gap(10.0)
        .child(
            row()
                .gap(8.0)
                .flex_wrap()
                .center_y()
                .child(Tag::new("Tag 1").build(cx))
                .child(Tag::new("Link").href_style(true).build(cx))
                .child(
                    Tag::new("Prevent Default")
                        .key("tag-doc-prevdef")
                        .on_close(|gs: &mut GalleryState, _| {
                            mutate_doc::<TagDocState>(gs, "tag", "state", |d| {
                                d.last_closed_msg = Some("Clicked! Prevented close default.".into());
                            });
                        })
                        .build(cx),
                )
                .child(
                    Tag::new("Tag 2")
                        .key("tag-doc-c1")
                        .close_icon(&icons::CLOSE_CIRCLE)
                        .build(cx),
                )
                .child(
                    Tag::new("Tag 3")
                        .key("tag-doc-c2")
                        .close_icon(&icons::DELETE)
                        .build(cx),
                )
                .child(Tag::new("Close Text").key("tag-doc-ctext").close_label("Close").build(cx))
                .child(Tag::new("Disabled").disabled(true).closable(true).build(cx)),
        )
        .children(st.last_closed_msg.clone().map(|m| {
            text(m).font(theme.font_sm()).color(theme.color_text_secondary)
        }));

    // 2. Colorful (`demo/colorful.tsx`)
    let presets = [
        (PresetColor::Magenta, "magenta"),
        (PresetColor::Red, "red"),
        (PresetColor::Volcano, "volcano"),
        (PresetColor::Orange, "orange"),
        (PresetColor::Gold, "gold"),
        (PresetColor::Lime, "lime"),
        (PresetColor::Green, "green"),
        (PresetColor::Cyan, "cyan"),
        (PresetColor::Blue, "blue"),
        (PresetColor::Geekblue, "geekblue"),
        (PresetColor::Purple, "purple"),
    ];
    let customs = [
        ("#f50", hex(0xFF5500)),
        ("#2db7f5", hex(0x2DB7F5)),
        ("#87d068", hex(0x87D068)),
        ("#108ee9", hex(0x108EE9)),
    ];
    let mut d_colorful = col().gap(8.0);
    for (var, name) in [
        (TagVariant::Filled, "filled"),
        (TagVariant::Solid, "solid"),
        (TagVariant::Outlined, "outlined"),
    ] {
        d_colorful = d_colorful
            .child(
                Divider::new()
                    .text(format!("Presets ({name})"))
                    .orientation(DividerOrientation::Left)
                    .build(cx),
            )
            .child(row().gap(8.0).flex_wrap().children(presets.into_iter().map(|(p, lbl)| {
                Tag::new(lbl).preset(p).variant(var).build(cx)
            })))
            .child(row().gap(8.0).flex_wrap().children(customs.into_iter().map(|(lbl, c)| {
                Tag::new(lbl).color(TagColor::Custom(c)).variant(var).build(cx)
            })));
    }

    // 3. Control (`demo/control.tsx`) + Animation (`demo/animation.tsx`)
    let control_input = |in_key: &str, ed: &TextEdit, anim_mode: bool| {
        row()
            .key(format!("{in_key}-wrap"))
            .w(88.0)
            .h(22.0)
            .px(6.0)
            .center_y()
            .radius(theme.border_radius_sm)
            .fill(theme.color_bg_container)
            .border(1.0, theme.primary.base)
            .child(
                text_input(ed, theme.font_sm())
                    .key(in_key.to_owned())
                    .single_line()
                    .grow(1.0)
                    .color(theme.color_text)
                    .caret(theme.color_text, theme.primary.base.alpha(0.22))
                    .focusable(true)
                    .on_input_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, _| {
                        let gs = s.downcast::<GalleryState>();
                        let mut handled = false;
                        mutate_doc::<TagDocState>(gs, "tag", "state", |d| {
                            let (list, adding, edit) = if anim_mode {
                                (&mut d.anim_tags, &mut d.anim_adding, &mut d.anim_edit)
                            } else {
                                (&mut d.control_tags, &mut d.control_adding, &mut d.control_edit)
                            };
                            match &ev.key {
                                Key::Enter => {
                                    let trimmed = edit.text.trim().to_owned();
                                    if !trimmed.is_empty() && !list.contains(&trimmed) {
                                        list.push(trimmed);
                                    }
                                    edit.text.clear();
                                    *adding = false;
                                    handled = true;
                                }
                                Key::Escape => {
                                    edit.text.clear();
                                    *adding = false;
                                    handled = true;
                                }
                                Key::Text(ch) => {
                                    edit.text.push_str(ch);
                                    handled = true;
                                }
                                Key::Backspace if !edit.text.is_empty() => {
                                    edit.text.pop();
                                    handled = true;
                                }
                                _ => {}
                            }
                        });
                        handled
                    })),
            )
    };

    let d_control = col()
        .gap(12.0)
        .child(
            row()
                .gap(8.0)
                .flex_wrap()
                .center_y()
                .children(st.control_tags.iter().enumerate().map(|(i, t)| {
                    let t_name = t.clone();
                    Tag::new(t.clone())
                        .key(format!("tag-ctrl-{t}"))
                        .closable(i != 0)
                        .on_close(move |gs: &mut GalleryState, _| {
                            mutate_doc::<TagDocState>(gs, "tag", "state", |d| {
                                d.control_tags.retain(|x| x != &t_name);
                            });
                        })
                        .build(cx)
                }))
                .child(if st.control_adding {
                    control_input("tag-ctrl-in", &st.control_edit, false)
                } else {
                    Tag::new("New Tag")
                        .key("tag-ctrl-add")
                        .icon(&icons::PLUS)
                        .dashed(true)
                        .on_press(|gs: &mut GalleryState, tx| {
                            mutate_doc::<TagDocState>(gs, "tag", "state", |d| {
                                d.control_adding = true;
                            });
                            tx.focus("tag-ctrl-in", false);
                        })
                        .build(cx)
                }),
        )
        .child(
            row()
                .gap(8.0)
                .flex_wrap()
                .center_y()
                .child(
                    TagGroup::new(
                        "tag-anim-grp",
                        st.anim_tags
                            .iter()
                            .map(|t| TagGroupItem::new(t.clone(), t.clone()).closable(true))
                            .collect(),
                    )
                    .animated(true)
                    .on_close(|gs: &mut GalleryState, id, _| {
                        mutate_doc::<TagDocState>(gs, "tag", "state", |d| {
                            d.anim_tags.retain(|x| x != id);
                        });
                    })
                    .build(cx),
                )
                .child(if st.anim_adding {
                    control_input("tag-anim-in", &st.anim_edit, true)
                } else {
                    Tag::new("New Tag")
                        .key("tag-anim-add")
                        .icon(&icons::PLUS)
                        .dashed(true)
                        .on_press(|gs: &mut GalleryState, tx| {
                            mutate_doc::<TagDocState>(gs, "tag", "state", |d| {
                                d.anim_adding = true;
                            });
                            tx.focus("tag-anim-in", false);
                        })
                        .build(cx)
                }),
        );

    // 4. Icon + Checkable + Status (`demo/icon.tsx`, `demo/checkable.tsx`, `demo/status.tsx`)
    let social = [
        ("Twitter", &icons::GLOBAL),
        ("Github", &icons::GITHUB),
        ("Rocket", &icons::ROCKET),
        ("Smile", &icons::SMILE),
    ];
    let d_icon_status = col()
        .gap(10.0)
        .child(
            row()
                .gap(8.0)
                .flex_wrap()
                .child(Tag::new("success").color(TagColor::Success).icon(&icons::CHECK_CIRCLE).build(cx))
                .child(Tag::new("processing").color(TagColor::Processing).icon(&icons::SYNC).icon_spin(true).build(cx))
                .child(Tag::new("warning").color(TagColor::Warning).icon(&icons::EXCLAMATION_CIRCLE).build(cx))
                .child(Tag::new("error").color(TagColor::Error).icon(&icons::CLOSE_CIRCLE).build(cx)),
        )
        .child(
            row()
                .gap(8.0)
                .flex_wrap()
                .children(social.into_iter().enumerate().map(|(idx, (lbl, ic))| {
                    CheckableTag::new(format!("tag-chk-{idx}"), lbl, st.checkable[idx])
                        .icon(ic)
                        .parts(PartModifiers::<TagPart>::default())
                        .on_change(move |gs: &mut GalleryState| {
                            mutate_doc::<TagDocState>(gs, "tag", "state", |d| {
                                d.checkable[idx] = !d.checkable[idx];
                            });
                        })
                        .build(cx)
                })),
        );

    // 5. Draggable (`demo/draggable.tsx`)
    let d_draggable = col()
        .gap(8.0)
        .child(
            TagGroup::new(
                "tag-drag-grp",
                st.draggable_order
                    .iter()
                    .map(|t| TagGroupItem::new(t.clone(), t.clone()))
                    .collect(),
            )
            .draggable(true)
            .on_reorder(|gs: &mut GalleryState, next, _| {
                mutate_doc::<TagDocState>(gs, "tag", "state", |d| d.draggable_order = next);
            })
            .build(cx),
        )
        .child(
            text(format!("Order: {} (drag tags to reorder, Escape cancels)", st.draggable_order.join(" -> ")))
                .font(theme.font_sm())
                .color(theme.color_text_secondary),
        );

    let d_status_only = row()
        .gap(8.0)
        .flex_wrap()
        .child(Tag::new("success").color(TagColor::Success).icon(&icons::CHECK_CIRCLE).build(cx))
        .child(Tag::new("processing").color(TagColor::Processing).icon(&icons::SYNC).icon_spin(true).build(cx))
        .child(Tag::new("warning").color(TagColor::Warning).icon(&icons::EXCLAMATION_CIRCLE).build(cx))
        .child(Tag::new("error").color(TagColor::Error).icon(&icons::CLOSE_CIRCLE).build(cx));

    let d_checkable_only = row()
        .gap(8.0)
        .flex_wrap()
        .children(social.into_iter().enumerate().map(|(idx, (lbl, ic))| {
            CheckableTag::new(format!("tag-chk-solo-{idx}"), lbl, st.checkable[idx])
                .icon(ic)
                .parts(PartModifiers::<TagPart>::default())
                .on_change(move |gs: &mut GalleryState| {
                    mutate_doc::<TagDocState>(gs, "tag", "state", |d| {
                        d.checkable[idx] = !d.checkable[idx];
                    });
                })
                .build(cx)
        }));

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("tag-basic", "基本、自定义关闭按钮与禁用态", "支持链接模式、preventDefault 拦截、自定义 closeIcon/文本及 disabled。", "Tag::new(\"Tag\").close_icon(&icons::DELETE).build(cx)", d_basic),
            CodeBoxSpec::new("tag-colorful", "多彩标签与三种视觉变体 (filled / solid / outlined)", "涵盖 11 种预设色与自定义 hex 色值在三套变体下的对比度表现。", "Tag::new(\"magenta\").preset(PresetColor::Magenta).variant(TagVariant::Solid).build(cx)", d_colorful),
            CodeBoxSpec::new("tag-control", "动态添加、删除与动画过渡 (control & animation)", "支持点击 New Tag 展开输入框并回车追加，以及 TagGroup 缩放淡入退场动画。", "TagGroup::new(\"anim\", items).animated(true).on_close(...).build(cx)", d_control),
            CodeBoxSpec::new("tag-status", "预设语义状态标签 (status)", "成功、处理中（GPU 旋转 Sync）、警告及错误预设。", "Tag::new(\"processing\").color(TagColor::Processing).icon(&icons::SYNC).icon_spin(true).build(cx)", d_status_only),
            CodeBoxSpec::new("tag-checkable", "可选择标签 (checkable)", "点击切换选中态的可选标签。", "CheckableTag::new(\"k\", \"Github\", checked).icon(&icons::GITHUB).build(cx)", d_checkable_only),
            CodeBoxSpec::new("tag-icon", "带图标的可选择标签与状态组合", "CheckableTag 支持图标前缀并与图标状态联动。", "CheckableTag::new(\"k\", \"Github\", checked).icon(&icons::GITHUB).build(cx)", d_icon_status),
            CodeBoxSpec::new("tag-draggable", "拖拽排序标签组 (draggable + Escape 回滚)", "拖拽标签实时重排顺序，按 Escape 自动回滚到拖拽起始顺序。", "TagGroup::new(\"drag\", items).draggable(true).on_reorder(...).build(cx)", d_draggable),
        ],
        vec![
            ApiRow::new("variant / color", "标签视觉变体与语义/预设/自定义颜色", "TagVariant / TagColor", "Outlined / Default"),
            ApiRow::new("closable / close_icon / close_label", "可关闭能力、自定义关闭图标或文本", "bool / IconSource / String", "false"),
            ApiRow::new("CheckableTag::icon", "可选择标签前缀图标", "IconSource", "None"),
            ApiRow::new("TagGroup::draggable / animated", "标签组拖拽排序与增删过渡动画", "bool / bool", "false / true"),
            ApiRow::new("parts", "语义化结构样式覆盖", "PartModifiers<TagPart>", "Default"),
        ],
        vec![
            TokenRow::new("defaultBg / defaultColor", "默认标签背景与文字色", "Color", "colorFillQuaternary / colorText"),
        ],
    )
}
