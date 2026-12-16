//! Dedicated 1:1 Official Ant Design v6.7.3 `Typography 排版` documentation page.

use antd_rune::general::{
    ActionPlacement, EditTrigger, Link, Paragraph, Text, TextType, Title, TypographyEditable,
    TypographyPart,
};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct TypoDocState {
    editable_str: String,
    suffix_edit_str: String,
    custom_icon_str: String,
    trigger_str: String,
    trigger_mode: EditTrigger,
    custom_enter_str: String,
    no_enter_str: String,
    hide_tooltip_str: String,
    len_limited_str: String,
    controlled_rows: f32,
    controlled_expanded: bool,
    suffix_rows: f32,
}

impl Default for TypoDocState {
    fn default() -> Self {
        Self {
            editable_str: "This is an editable text.".into(),
            suffix_edit_str: "This is a loooooooooooooooooooooooooooooooong editable text with suffix.".into(),
            custom_icon_str: "Custom Edit icon and replace tooltip text.".into(),
            trigger_str: "Text or icon as trigger - click to start editing.".into(),
            trigger_mode: EditTrigger::Icon,
            custom_enter_str: "Editable text with a custom enter icon in edit field.".into(),
            no_enter_str: "Editable text with no enter icon in edit field.".into(),
            hide_tooltip_str: "Hide Edit tooltip.".into(),
            len_limited_str: "This is an editable text with limited length.".into(),
            controlled_rows: 2.0,
            controlled_expanded: false,
            suffix_rows: 1.0,
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_typography(meta, s, cx)
}

pub fn doc_typography(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: TypoDocState = read_doc(cx, "state");

    // 1. Basic (`demo/basic.tsx`)
    let block_content = "AntV 是蚂蚁集团全新一代数据可视化解决方案，致力于提供一套简单方便、专业可靠、不限可能的数据可视化最佳实践。";
    let bullet_link = |lbl: &str, key: &str| {
        row()
            .gap(8.0)
            .pl(16.0)
            .center_y()
            .child(text("◦").font(theme.font_base()).color(theme.color_text_secondary))
            .child(Link::new(lbl).key(key).build(cx))
    };
    let d_basic = col()
        .w_full()
        .gap(12.0)
        .child(Title::new("Introduction", 1).build(cx))
        .child(
            Paragraph::new("In the process of internal desktop applications development, many different design specs and implementations would be involved, which might cause designers and developers difficulties and duplication and reduce the efficiency of development.")
                .build(cx),
        )
        .child(
            Paragraph::new("After massive project practice and summaries, Ant Design, a design language for background applications, is refined by Ant UED Team, which aims to uniform the user interface specs for internal background projects, lower the unnecessary cost of design differences and implementation and liberate the resources of design and front-end development.")
                .build(cx),
        )
        .child(Title::new("Guidelines and Resources", 2).build(cx))
        .child(
            row()
                .flex_wrap()
                .gap(4.0)
                .center_y()
                .child(Text::new("We supply a series of design principles, practical patterns and high quality design resources (").build(cx))
                .child(Text::new("Sketch").code(true).build(cx))
                .child(Text::new("and").build(cx))
                .child(Text::new("Axure").code(true).build(cx))
                .child(Text::new("), to help people create their product prototypes beautifully and efficiently.").build(cx)),
        )
        .child(
            col()
                .gap(4.0)
                .child(bullet_link("Principles", "typo-b-lnk-1"))
                .child(bullet_link("Patterns", "typo-b-lnk-2"))
                .child(bullet_link("Resource Download", "typo-b-lnk-3")),
        )
        .child(
            row()
                .gap(4.0)
                .center_y()
                .child(Text::new("Press").build(cx))
                .child(Text::new("Esc").keyboard(true).build(cx))
                .child(Text::new("to exit...").build(cx)),
        )
        .child(Divider::new().build(cx))
        .child(Title::new("介绍", 1).build(cx))
        .child(
            Paragraph::new("蚂蚁的企业级产品是一个庞大且复杂的体系。这类产品不仅量级巨大且功能复杂，而且变动和并发频繁，常常需要设计与开发能够快速的做出响应。")
                .build(cx),
        )
        .child(Title::new("设计资源", 2).build(cx))
        .child(
            col()
                .gap(4.0)
                .child(bullet_link("设计原则", "typo-b-lnk-4"))
                .child(bullet_link("设计模式", "typo-b-lnk-5"))
                .child(bullet_link("设计资源", "typo-b-lnk-6")),
        )
        .child(
            rune::el()
                .w_full()
                .pl(12.0)
                .border_sides([0.0, 0.0, 0.0, 4.0], theme.color_border)
                .child(Paragraph::new(block_content).secondary().build(cx)),
        )
        .child(
            row()
                .gap(4.0)
                .center_y()
                .child(Text::new("按").build(cx))
                .child(Text::new("Esc").keyboard(true).build(cx))
                .child(Text::new("键退出阅读……").build(cx)),
        );

    // 2. Editable (`demo/editable.tsx`)
    let trigger_str_val = match st.trigger_mode {
        EditTrigger::Icon => "icon",
        EditTrigger::Text => "text",
        EditTrigger::Both => "both",
    };
    let d_editable = col()
        .w_full()
        .gap(10.0)
        .child(
            Paragraph::new(st.editable_str.clone())
                .key("typo-doc-edit-1")
                .editable_cfg(TypographyEditable::new().on_change(|gs: &mut GalleryState, val, _| {
                    mutate_doc::<TypoDocState>(gs, "typography", "state", |d| d.editable_str = val);
                }))
                .build(cx),
        )
        .child(
            Paragraph::new(st.suffix_edit_str.clone())
                .key("typo-doc-edit-suf")
                .editable_cfg(TypographyEditable::new().on_change(|gs: &mut GalleryState, val, _| {
                    mutate_doc::<TypoDocState>(gs, "typography", "state", |d| d.suffix_edit_str = val);
                }))
                .build(cx),
        )
        .child(
            Paragraph::new(st.custom_icon_str.clone())
                .key("typo-doc-edit-2")
                .editable_cfg(
                    TypographyEditable::new()
                        .icon(&icons::HIGHLIGHT)
                        .tooltip(Some("click to edit text".into()))
                        .on_change(|gs: &mut GalleryState, val, _| {
                            mutate_doc::<TypoDocState>(gs, "typography", "state", |d| d.custom_icon_str = val);
                        }),
                )
                .build(cx),
        )
        .child(
            row()
                .gap(8.0)
                .flex_wrap()
                .center_y()
                .child(text("Trigger edit with:").font(theme.font_base()).color(theme.color_text))
                .child(
                    RadioGroup::new(
                        "typo-doc-trig-rg",
                        vec![
                            ChoiceOption::new("icon", "icon"),
                            ChoiceOption::new("text", "text"),
                            ChoiceOption::new("both", "both"),
                        ],
                        trigger_str_val,
                    )
                    .on_change(|gs: &mut GalleryState, val, _| {
                        let m = match val {
                            "text" => EditTrigger::Text,
                            "both" => EditTrigger::Both,
                            _ => EditTrigger::Icon,
                        };
                        mutate_doc::<TypoDocState>(gs, "typography", "state", |d| d.trigger_mode = m);
                    })
                    .build(cx),
                ),
        )
        .child(
            Paragraph::new(st.trigger_str.clone())
                .key("typo-doc-edit-3")
                .editable_cfg(
                    TypographyEditable::new()
                        .trigger_type(st.trigger_mode)
                        .tooltip(Some("click to edit text".into()))
                        .on_change(|gs: &mut GalleryState, val, _| {
                            mutate_doc::<TypoDocState>(gs, "typography", "state", |d| d.trigger_str = val);
                        }),
                )
                .build(cx),
        )
        .child(
            Paragraph::new(st.custom_enter_str.clone())
                .key("typo-doc-edit-4")
                .editable_cfg(
                    TypographyEditable::new()
                        .icon(&icons::HIGHLIGHT)
                        .enter_icon(Some((&icons::CHECK).into()))
                        .on_change(|gs: &mut GalleryState, val, _| {
                            mutate_doc::<TypoDocState>(gs, "typography", "state", |d| d.custom_enter_str = val);
                        }),
                )
                .build(cx),
        )
        .child(
            Paragraph::new(st.no_enter_str.clone())
                .key("typo-doc-edit-5")
                .editable_cfg(
                    TypographyEditable::new()
                        .icon(&icons::HIGHLIGHT)
                        .enter_icon(None)
                        .on_change(|gs: &mut GalleryState, val, _| {
                            mutate_doc::<TypoDocState>(gs, "typography", "state", |d| d.no_enter_str = val);
                        }),
                )
                .build(cx),
        )
        .child(
            Paragraph::new(st.hide_tooltip_str.clone())
                .key("typo-doc-edit-hide")
                .editable_cfg(
                    TypographyEditable::new()
                        .tooltip(None)
                        .on_change(|gs: &mut GalleryState, val, _| {
                            mutate_doc::<TypoDocState>(gs, "typography", "state", |d| d.hide_tooltip_str = val);
                        }),
                )
                .build(cx),
        )
        .child(
            Paragraph::new(st.len_limited_str.clone())
                .key("typo-doc-edit-6")
                .editable_cfg(
                    TypographyEditable::new()
                        .max_length(50)
                        .tooltip(None)
                        .on_change(|gs: &mut GalleryState, val, _| {
                            mutate_doc::<TypoDocState>(gs, "typography", "state", |d| d.len_limited_str = val);
                        }),
                )
                .build(cx),
        )
        .child(Title::new("h1. Ant Design", 1).key("typo-doc-eh1").editable(true).build(cx))
        .child(Title::new("h2. Ant Design", 2).key("typo-doc-eh2").editable(true).build(cx))
        .child(Title::new("h3. Ant Design", 3).key("typo-doc-eh3").editable(true).build(cx))
        .child(Title::new("h4. Ant Design", 4).key("typo-doc-eh4").editable(true).build(cx))
        .child(Title::new("h5. Ant Design", 5).key("typo-doc-eh5").editable(true).build(cx));

    // 3. Copyable (`demo/copyable.tsx`)
    let d_copyable = col()
        .w_full()
        .gap(12.0)
        .child(Paragraph::new("This is a copyable text.").key("typo-doc-cp-1").copyable_default().build(cx))
        .child(
            Paragraph::new("Replace copy text.")
                .key("typo-doc-cp-2")
                .copy_text("Hello, Ant Design!")
                .build(cx),
        )
        .child(
            Paragraph::new("Custom Copy icon and replace tooltips text.")
                .key("typo-doc-cp-3")
                .copy_icons(&icons::SMILE, &icons::SMILE_FILLED)
                .copy_tooltips("click here", "you clicked!!")
                .build(cx),
        )
        .child(
            Paragraph::new("Hide Copy tooltips.")
                .key("typo-doc-cp-4")
                .copy_hide_tooltip(true)
                .build(cx),
        )
        .child(
            Paragraph::new("Request copy text.")
                .key("typo-doc-cp-req")
                .copy_text("Request text")
                .build(cx),
        )
        .child(
            Paragraph::new("Copy action at the start.")
                .key("typo-doc-cp-5")
                .copy_placement(ActionPlacement::Start)
                .build(cx),
        )
        .child(
            Text::new("")
                .key("typo-doc-cp-6")
                .copy_text("text to be copied")
                .parts(PartModifiers::<TypographyPart>::default())
                .build(cx),
        );

    // 4. Ellipsis Controlled & Suffix (`demo/ellipsis-controlled.tsx`, `demo/suffix.tsx`)
    let long_para = "Ant Design, a design language for background applications, is refined by Ant UED Team. ".repeat(6);
    let shakespeare = "To be, or not to be, that is the question: Whether it is nobler in the mind to suffer. The slings and arrows of outrageous fortune Or to take arms against a sea of troubles, And by opposing end them? To die: to sleep; No more; and by a sleep to say we end The heart-ache and the thousand natural shocks That flesh is heir to.";
    let d_ellipsis = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .w_full()
                .gap(16.0)
                .center_y()
                .child(
                    Switch::new("typo-doc-ctrl-sw", st.controlled_expanded)
                        .on_change(|gs: &mut GalleryState| {
                            mutate_doc::<TypoDocState>(gs, "typography", "state", |d| {
                                d.controlled_expanded = !d.controlled_expanded;
                            });
                        })
                        .build(cx),
                )
                .child(
                    Slider::new("typo-doc-ctrl-rows", st.controlled_rows)
                        .min(1.0)
                        .max(10.0)
                        .width(240.0)
                        .on_change(|gs: &mut GalleryState, val, _| {
                            mutate_doc::<TypoDocState>(gs, "typography", "state", |d| d.controlled_rows = val);
                        })
                        .build(cx),
                ),
        )
        .child(
            Paragraph::new(long_para)
                .key("typo-doc-ell-ctrl")
                .ellipsis_lines(st.controlled_rows.round().max(1.0) as usize)
                .expandable(true)
                .expanded(st.controlled_expanded)
                .symbol("Expand", "Collapse")
                .copyable_default()
                .on_expand(|gs: &mut GalleryState| {
                    mutate_doc::<TypoDocState>(gs, "typography", "state", |d| {
                        d.controlled_expanded = !d.controlled_expanded;
                    });
                })
                .build(cx),
        )
        .child(
            Slider::new("typo-doc-suf-rows", st.suffix_rows)
                .min(1.0)
                .max(6.0)
                .width(240.0)
                .on_change(|gs: &mut GalleryState, val, _| {
                    mutate_doc::<TypoDocState>(gs, "typography", "state", |d| d.suffix_rows = val);
                })
                .build(cx),
        )
        .child(
            Paragraph::new(shakespeare)
                .key("typo-doc-ell-suf")
                .ellipsis_lines(st.suffix_rows.round().max(1.0) as usize)
                .expandable(true)
                .suffix("--William Shakespeare")
                .build(cx),
        );

    // 5. Shimmer (`demo/shimmer.tsx`)
    let d_shimmer = Text::new("Thinking...")
        .key("typo-doc-shimmer")
        .shimmer(true)
        .build(cx);

    // 6. Title (`demo/title.tsx`)
    let d_title_solo = col()
        .gap(16.0)
        .child(Title::new("h1. Ant Design", 1).build(cx))
        .child(Title::new("h2. Ant Design", 2).build(cx))
        .child(Title::new("h3. Ant Design", 3).build(cx))
        .child(Title::new("h4. Ant Design", 4).build(cx))
        .child(Title::new("h5. Ant Design", 5).build(cx));

    // 7. Text (`demo/text.tsx`)
    let d_text_solo = Space::new()
        .vertical()
        .size(FlexGap::Small)
        .child(Text::new("Ant Design (default)").build(cx))
        .child(Text::new("Ant Design (secondary)").secondary().build(cx))
        .child(Text::new("Ant Design (success)").text_type(TextType::Success).build(cx))
        .child(Text::new("Ant Design (warning)").text_type(TextType::Warning).build(cx))
        .child(Text::new("Ant Design (danger)").text_type(TextType::Danger).build(cx))
        .child(Text::new("Ant Design (disabled)").disabled(true).build(cx))
        .child(Text::new("Ant Design (mark)").mark(true).build(cx))
        .child(Text::new("Ant Design (code)").code(true).build(cx))
        .child(Text::new("Ant Design (keyboard)").keyboard(true).build(cx))
        .child(Text::new("Ant Design (underline)").underline(true).build(cx))
        .child(Text::new("Ant Design (delete)").delete(true).build(cx))
        .child(Text::new("Ant Design (strong)").strong(true).build(cx))
        .child(Text::new("Ant Design (italic)").italic(true).build(cx))
        .child(Link::new("Ant Design (Link)").key("typo-text-link").build(cx))
        .build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("typo-basic", "基本排版组合 (basic)", "展示标题、段落、语义文本与列表的典型文档页面排版。", "Title::new(\"h1\", 1).build(cx); Paragraph::new(\"...\").build(cx)", d_basic),
            CodeBoxSpec::new("typo-title", "标题组件 (title)", "展示 h1 至 h5 五级标题排版尺度。", "Title::new(\"h1. Ant Design\", 1).build(cx)", d_title_solo),
            CodeBoxSpec::new("typo-text", "文本与链接组件 (text)", "内置 default/secondary/success/warning/danger/mark/code/kbd 样式。", "Text::new(\"Ant Design\").mark(true).build(cx)", d_text_solo),
            CodeBoxSpec::new("typo-editable", "可交互编辑 (editable: Enter 提交 / Escape 回滚)", "支持图标/点击文本触发、自定义图标与回车图标、隐藏提示及长度限制。", "Paragraph::new(val).editable_cfg(TypographyEditable::new().on_change(...)).build(cx)", d_editable),
            CodeBoxSpec::new("typo-copyable", "可复制文本与前置操作位 (copyable)", "支持自定义拷贝内容、切换前后图标、隐藏提示以及前置操作按钮位置。", "Paragraph::new(\"...\").copy_placement(ActionPlacement::Start).build(cx)", d_copyable),
            CodeBoxSpec::new("typo-ellipsis", "受控多行省略、展开/收起与后缀 (ellipsis-controlled & suffix)", "通过外部 Switch + Slider 控制展开状态与保留行数，支持 custom symbol 与 suffix。", "Paragraph::new(txt).ellipsis_lines(rows).expanded(open).suffix(\"--\").build(cx)", d_ellipsis),
            CodeBoxSpec::new("typo-shimmer", "流式微光扫掠动画 (shimmer)", "通过 GPU 着色器驱动文字高光斜向扫掠，关闭 motion 时自动静止在 0 FPS。", "Text::new(\"Thinking...\").shimmer(true).build(cx)", d_shimmer),
        ],
        vec![
            ApiRow::new("editable / editable_cfg", "启用内联编辑及触发模式/Enter/Escape/长度约束", "bool / TypographyEditable", "None"),
            ApiRow::new("copyable / copy_placement", "启用剪贴板拷贝与前置/后置操作位", "Fn / ActionPlacement", "End"),
            ApiRow::new("ellipsis_lines / expanded / suffix", "多行裁剪、受控展开状态与尾部后缀", "usize / bool / String", "-"),
            ApiRow::new("shimmer", "AI 流式扫光着色器效果（遵循 theme.motion）", "bool", "false"),
            ApiRow::new("parts", "语义化结构样式覆盖", "PartModifiers<TypographyPart>", "Default"),
        ],
        vec![
            TokenRow::new("titleMarginBottom", "标题底部外边距比例", "f32", "0.5em"),
        ],
    )
}
