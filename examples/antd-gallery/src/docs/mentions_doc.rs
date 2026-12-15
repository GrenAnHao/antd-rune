//! Dedicated Ant Design v6.7.3 documentation page for `Mentions`.

use antd_rune::data_entry::color_mentions::MentionOption;
use antd_rune::prelude::*;
use rune::{El, TextEdit, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Default)]
struct MentionsLocal {
    async_loading: bool,
    async_query: String,
    form_error: Option<String>,
    form_submitted: String,
    clear_single: TextEdit,
    clear_multi: TextEdit,
    popup_extra_hits: usize,
}

pub fn doc_mentions(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let loc = read_doc::<MentionsLocal>(cx, "mentions");
    let users: Vec<String> = vec!["afc163".into(), "zombieJ".into(), "antgroup".into(), "rune-gpu".into()];
    let mixed: Vec<String> = vec!["afc163".into(), "zombieJ".into(), "design-token".into(), "ant-design".into()];
    let empty_ed = TextEdit::default();
    let ro_ed = TextEdit::new("Hello @afc163 (readonly)");
    let top_seed = TextEdit::new("Type @ here");

    let d_basic = col().w_full().max_w(340.0).gap(10.0)
        .child(
            Mentions::new("men-doc-main", &s.mentions_edit, users.clone())
                .allow_clear(true)
                .on_edit(|st: &mut GalleryState| &mut st.mentions_edit)
                .on_clear(|st: &mut GalleryState, _| st.mentions_edit = TextEdit::default())
                .on_pick(|st: &mut GalleryState, user, _| {
                    let cur = st.mentions_edit.text.clone();
                    let next = if let Some(idx) = cur.rfind('@') {
                        format!("{}@{user} ", &cur[..idx])
                    } else {
                        format!("Hello @{user} ")
                    };
                    st.mentions_edit = TextEdit::new(next);
                })
                .build(cx),
        )
        .child(Text::new("提示：输入 `@` 呼出成员列表，支持上下键选择、回车插入与 Esc 关闭").secondary().build(cx));

    let async_opts = if loc.async_loading {
        Vec::new()
    } else {
        ["afc163", "zombieJ", "yesmeck", "ant-design"].iter()
            .filter(|u| loc.async_query.is_empty() || u.contains(&loc.async_query.to_ascii_lowercase()))
            .map(|u| {
                MentionOption::new(*u).label(Slot::render({
                    let u_s = (*u).to_owned();
                    move |cx| row().gap(8.0).center_y()
                        .child(AntIcon::new(&icons::USER).size(12.0).color(cx.theme().primary.base).build(cx))
                        .child(text(u_s.clone()).font(cx.theme().font_base()))
                }).with_search_text(*u))
            })
            .collect()
    };
    let d_async = col().w_full().max_w(340.0).gap(8.0)
        .child(
            Mentions::new("men-doc-async", &empty_ed, Vec::new())
                .options(async_opts)
                .loading(loc.async_loading)
                .on_search(|st: &mut GalleryState, q, _, _| {
                    mutate_doc::<MentionsLocal>(st, "mentions", "mentions", |l| {
                        l.async_query = q.to_owned();
                    });
                })
                .placeholder("输入 `@` 动态搜索成员")
                .build(cx),
        )
        .child(row().gap(8.0).center_y()
            .child(Switch::new("men-doc-load-sw", loc.async_loading).on_change(|st: &mut GalleryState| {
                mutate_doc::<MentionsLocal>(st, "mentions", "mentions", |l| l.async_loading = !l.async_loading);
            }).build(cx))
            .child(Text::new("模拟异步加载中 (loading)").secondary().build(cx)));

    let entities = Mentions::get_mentions(&s.mentions_edit.text, &["@"], " ");
    let mut d_form = col().w_full().max_w(360.0).gap(10.0)
        .child(
            Form::new().key("men-doc-form").layout(FormLayout::Vertical)
                .item(
                    FormItem::new(
                        "men-doc-fi",
                        Mentions::new("men-doc-form-in", &s.mentions_edit, users.clone())
                            .allow_clear(true)
                            .status_opt(loc.form_error.as_ref().map(|_| ValidateStatus::Error))
                            .on_edit(|st: &mut GalleryState| &mut st.mentions_edit)
                            .placeholder("请输入 `@` 提及至少 1 位成员")
                            .build(cx),
                    )
                    .label("Top coders")
                    .required(true)
                    .error(loc.form_error.as_deref())
                    .build(cx),
                )
                .item(FormItem::new(
                    "men-doc-fbtn",
                    Button::new("Submit").primary().on_press(|st: &mut GalleryState| {
                        let ents = Mentions::get_mentions(&st.mentions_edit.text, &["@"], " ");
                        mutate_doc::<MentionsLocal>(st, "mentions", "mentions", |l| {
                            if ents.is_empty() {
                                l.form_error = Some("At least one mention is required!".into());
                                l.form_submitted.clear();
                            } else {
                                l.form_error = None;
                                l.form_submitted = ents.iter().map(|e| format!("{}{}", e.prefix, e.value)).collect::<Vec<_>>().join(", ");
                            }
                        });
                    }).build(cx),
                ).build(cx))
                .build(cx),
        );
    if !loc.form_submitted.is_empty() || !entities.is_empty() {
        let info = if !loc.form_submitted.is_empty() { loc.form_submitted.clone() } else { format!("已识别 {} 位提及", entities.len()) };
        d_form = d_form.child(Tag::new(info).preset(PresetColor::Blue).build(cx));
    }

    let d_prefix = col().w_full().max_w(340.0).gap(10.0)
        .child(Mentions::new("men-doc-prefix", &empty_ed, mixed).prefixes(vec!["@".into(), "#".into()]).allow_clear(true).placeholder("输入 @ 提及成员，或输入 # 关联话题").build(cx));

    let d_readonly = col().w_full().max_w(340.0).gap(10.0)
        .child(Mentions::new("men-doc-dis", &ro_ed, users.clone()).disabled(true).build(cx))
        .child(Mentions::new("men-doc-ro", &ro_ed, users.clone()).read_only(true).build(cx));

    let d_placement = col().w_full().max_w(340.0).gap(10.0)
        .child(Mentions::new("men-doc-top", &top_seed, users.clone()).placement_top(true).allow_clear(true).placeholder("向上展开建议浮层 (placement = top)").build(cx));

    let d_popup_render = col().w_full().max_w(340.0).gap(8.0)
        .child(
            Mentions::new("men-doc-popup-render", &empty_ed, users.clone())
                .popup_render(move |cx, menu| {
                    col().w_full().child(menu)
                        .child(Divider::new().margin(4.0).build(cx))
                        .child(row().px(8.0).pb(4.0).justify_between().center_y()
                            .child(Text::new("Shortcut: Enter to mention").secondary().build(cx))
                            .child(Button::new("Hint").size(ComponentSize::Small).variant(ButtonVariant::Text).on_press(|st: &mut GalleryState| {
                                mutate_doc::<MentionsLocal>(st, "mentions", "mentions", |l| l.popup_extra_hits += 1);
                            }).build(cx)))
                })
                .placeholder("输入 `@` 查看自定义弹出底部栏")
                .build(cx),
        );

    let d_allow_clear = col().w_full().max_w(340.0).gap(10.0)
        .child(Mentions::new("men-doc-clr-1", &loc.clear_single, users.clone()).allow_clear(true).clear_icon(&icons::CLOSE_SQUARE_FILLED).placeholder("自定义清除图标").build(cx))
        .child(Mentions::new("men-doc-clr-2", &loc.clear_multi, users.clone()).allow_clear(true).auto_size(3, 5).placeholder("多行 Mentions 支持一键清空").build(cx));

    let d_variants = col().w_full().max_w(340.0).gap(10.0)
        .child(Mentions::new("men-doc-v-out", &empty_ed, users.clone()).variant(Variant::Outlined).placeholder("Outlined").build(cx))
        .child(Mentions::new("men-doc-filled", &empty_ed, users.clone()).variant(Variant::Filled).placeholder("Filled").build(cx))
        .child(Mentions::new("men-doc-v-none", &empty_ed, users.clone()).variant(Variant::Borderless).placeholder("Borderless").build(cx))
        .child(Mentions::new("men-doc-v-under", &empty_ed, users.clone()).variant(Variant::Underlined).placeholder("Underlined").build(cx));

    let d_auto_size = col().w_full().max_w(340.0).gap(10.0)
        .child(Mentions::new("men-doc-lg", &empty_ed, users.clone()).size(ComponentSize::Large).placeholder("Large (40px)").build(cx))
        .child(Mentions::new("men-doc-auto", &empty_ed, users.clone()).auto_size(2, 4).allow_clear(true).placeholder("多行自适应高度 (auto_size 2~4)").build(cx));

    let d_status = col().w_full().max_w(340.0).gap(10.0)
        .child(Mentions::new("men-doc-err", &empty_ed, users.clone()).status(ValidateStatus::Error).placeholder("Error status").build(cx))
        .child(Mentions::new("men-doc-warn", &empty_ed, users).status(ValidateStatus::Warning).placeholder("Warning status").build(cx));

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("men-basic", "基本使用", "自动检测光标处 `@` 前缀并实时过滤候选成员，支持键鼠选择与 Esc 关闭。", "Mentions::new(\"men\", &s.edit, users).allow_clear(true).build(cx)", d_basic),
            CodeBoxSpec::new("men-ro-size", "多行自适应与尺寸", "支持 Large / Middle / Small 尺寸与 auto_size 多行自增高。", "Mentions::new(\"men\", &edit, users).auto_size(2, 4).build(cx)", d_auto_size),
            CodeBoxSpec::new("men-variants", "形态变体", "支持 Outlined / Filled / Borderless / Underlined 四种 Ant Design v6 形态。", "Mentions::new(\"men\", &edit, users).variant(Variant::Filled).build(cx)", d_variants).ribbon("5.13+"),
            CodeBoxSpec::new("men-async", "异步加载与自定义选项 (loading / on_search)", "通过 `loading`、`on_search` 与 `MentionOption::label(Slot)` 异步检索候选人。", "Mentions::new(\"men\", &edit, vec![]).options(opts).loading(true).build(cx)", d_async),
            CodeBoxSpec::new("men-form", "配合表单与 Mention 解析 (get_mentions)", "通过 `Mentions::get_mentions` 提取提及实体并与 FormItem 校验联动。", "Mentions::get_mentions(&text, &[\"@\"], \" \")", d_form),
            CodeBoxSpec::new("men-prefix", "自定义触发字符 (prefix)", "通过 `prefixes(vec![\"@\", \"#\"])` 同时监听多种触发前缀字符。", "Mentions::new(\"men\", &edit, opts).prefixes(vec![\"@\".into(), \"#\".into()]).build(cx)", d_prefix),
            CodeBoxSpec::new("men-readonly", "只读与禁用", "区分 `disabled(true)` 禁用态与 `read_only(true)` 只读态。", "Mentions::new(\"men\", &edit, users).read_only(true).build(cx)", d_readonly),
            CodeBoxSpec::new("men-placement", "向上展开 (placement = top)", "通过 `placement_top(true)` 将建议浮层向上弹出。", "Mentions::new(\"men\", &edit, users).placement_top(true).build(cx)", d_placement),
            CodeBoxSpec::new("men-popup-render", "自定义弹出内容 (popupRender)", "通过 `popup_render` 在建议菜单下方渲染快捷键说明或动作栏。", "Mentions::new(\"men\", &edit, users).popup_render(|cx, menu| ...).build(cx)", d_popup_render),
            CodeBoxSpec::new("men-allow-clear", "带清除按钮 (allowClear)", "支持自定义 `clear_icon` 及多行文本域的带清除按钮交互。", "Mentions::new(\"men\", &edit, users).allow_clear(true).clear_icon(...).build(cx)", d_allow_clear),
            CodeBoxSpec::new("men-status", "自定义状态", "支持 Error / Warning 校验态边框与焦点光晕。", "Mentions::new(\"men\", &edit, users).status(ValidateStatus::Error).build(cx)", d_status),
        ],
        vec![
            ApiRow::new("options / suggestions", "Rich MentionOption(Slot) 或纯字符串候选列表", "Vec<MentionOption> / Vec<String>", "[]"),
            ApiRow::new("prefix / prefixes / split", "触发字符与提及分词分隔符", "String / Vec<String> / String", "[\"@\"] / \" \""),
            ApiRow::new("placement / placement_top / popup_placement", "建议浮层弹出方位", "Side / Placement", "BottomLeft"),
            ApiRow::new("auto_size / allow_clear / clear_icon", "多行自增高 / 一键清除 / 自定义清除图标", "Option<(usize, usize)> / bool / IconSource", "-"),
            ApiRow::new("loading / on_search / filter_option", "异步加载指示器与远程搜索回调", "bool / Fn(&mut S, &str, &str, &mut Tx)", "false"),
            ApiRow::new("popup_render / parts", "浮层装饰渲染与 MentionsPart 部位钩子", "Fn(&UiCtx, El) -> El / PartModifiers", "-"),
            ApiRow::new("Mentions::get_mentions", "从文本中提取 `{ prefix, value }` 提及实体", "fn(&str, &[&str], &str) -> Vec<MentionEntity>", "-"),
        ],
        vec![
            TokenRow::new("dropdownHeight", "提及候选面板最大高度", "f32", "250.0"),
            TokenRow::new("controlItemWidth", "候选面板最小宽度", "f32", "180.0"),
            TokenRow::new("zIndexPopup", "弹出菜单层级", "i32", "1050"),
            TokenRow::new("paddingInline", "输入框水平内边距", "f32", "11.0"),
        ],
    )
}
