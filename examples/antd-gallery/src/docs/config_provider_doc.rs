//! Dedicated 1:1 Official Ant Design v6.7.3 `ConfigProvider 全局化配置` documentation page.

use antd_rune::data_display::calendar::Calendar;
use antd_rune::data_entry::picker::CalendarDate;
use antd_rune::icons;
use antd_rune::locale::AntLocale;
use antd_rune::prelude::*;
use rune::{El, TextEdit, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::{GalleryChromeTokens, GalleryShellLocale, GalleryState};

#[derive(Clone)]
struct CfgDocState {
    loc_tag: String,
    seed_hex: u32,
    radius: f32,
    nested_dark: bool,
    size: ComponentSize,
    theme_inp: TextEdit,
    size_inp: TextEdit,
    density: DensityProfile,
    ext_zh: bool,
    ext_dark: bool,
    holder_modal_open: bool,
}

impl Default for CfgDocState {
    fn default() -> Self {
        Self {
            loc_tag: "en-US".into(),
            seed_hex: 0x1677FF,
            radius: 6.0,
            nested_dark: false,
            size: ComponentSize::Middle,
            theme_inp: TextEdit::new("Scoped token input"),
            size_inp: TextEdit::new("Sized Input"),
            density: DensityProfile::Standard,
            ext_zh: true,
            ext_dark: false,
            holder_modal_open: false,
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_config_provider(meta, s, cx)
}

pub fn doc_config_provider(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let st: CfgDocState = read_doc(cx, "state");

    // 1. Locale (`demo/locale.tsx`)
    let loc_pack = if st.loc_tag == "zh-CN" {
        AntLocale::zh_cn()
    } else {
        AntLocale::en_us()
    };
    let d_locale = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "cfg-loc-seg",
                vec![
                    SegmentedOption::new("en-US", "English (en-US)"),
                    SegmentedOption::new("zh-CN", "中文 (zh-CN)"),
                ],
                st.loc_tag.clone(),
            )
            .on_change(|gs: &mut GalleryState, val, _| {
                mutate_doc::<CfgDocState>(gs, "config-provider", "state", |c| c.loc_tag = val.to_owned());
            })
            .build(cx),
        )
        .child(
            ConfigProvider::from_ctx(cx).locale(loc_pack).render_ctx(cx, |scx| {
                col()
                    .gap(12.0)
                    .child(
                        row()
                            .flex_wrap()
                            .gap(12.0)
                            .child(Empty::new().build(scx))
                            .child(
                                rune::el().w(300.0).child(
                                    Calendar::new("cfg-loc-cal", CalendarDate::new(2026, 12, 12))
                                        .fullscreen(false)
                                        .build(scx),
                                ),
                            ),
                    )
                    .child(
                        Popconfirm::uncontrolled(
                            "cfg-loc-pop",
                            "Locale Popconfirm",
                            Button::new("Trigger Popconfirm").key("cfg-pop-btn").build(scx),
                        )
                        .build(scx),
                    )
            }),
        );

    // 2. Theme & Nested Theme (`demo/theme.tsx`)
    let seeds = [
        ("Blue", 0x1677FF),
        ("Green", 0x52C41A),
        ("Purple", 0x722ED1),
        ("Coral", 0xFA541C),
    ];
    let d_theme = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .children(seeds.into_iter().map(|(name, hx)| {
                    let active = st.seed_hex == hx;
                    Button::new(name)
                        .key(format!("cfg-seed-{name}"))
                        .size(ComponentSize::Small)
                        .primary()
                        .variant(if active { ButtonVariant::Solid } else { ButtonVariant::Outlined })
                        .on_press(move |gs: &mut GalleryState| {
                            mutate_doc::<CfgDocState>(gs, "config-provider", "state", |c| c.seed_hex = hx);
                        })
                        .build(cx)
                }))
                .child(
                    Slider::new("cfg-rad-sld", st.radius)
                        .min(0.0)
                        .max(16.0)
                        .width(120.0)
                        .on_change(|gs: &mut GalleryState, v, _| {
                            mutate_doc::<CfgDocState>(gs, "config-provider", "state", |c| c.radius = v);
                        })
                        .build(cx),
                )
                .child(
                    Switch::new("cfg-dark-sw", st.nested_dark)
                        .on_change(|gs: &mut GalleryState| {
                            mutate_doc::<CfgDocState>(gs, "config-provider", "state", |c| c.nested_dark = !c.nested_dark);
                        })
                        .build(cx),
                ),
        )
        .child(
            ConfigProvider::from_ctx(cx)
                .primary(hex(st.seed_hex))
                .border_radius(st.radius)
                .dark(st.nested_dark)
                .render_ctx(cx, |scx| {
                    let t = scx.theme();
                    col()
                        .w_full()
                        .padding(16.0)
                        .gap(10.0)
                        .radius(t.border_radius_lg)
                        .fill(t.color_bg_container)
                        .border(1.0, t.color_border_secondary)
                        .child(
                            row()
                                .flex_wrap()
                                .gap(10.0)
                                .child(Button::new("Scoped Primary").key("cfg-th-btn").primary().build(scx))
                                .child(Input::new("cfg-th-inp", &st.theme_inp).width(180.0).build(scx)),
                        )
                        .child(
                            ConfigProvider::from_ctx(scx)
                                .primary(hex(0x00B96B))
                                .render_ctx(scx, |inner_cx| {
                                    row()
                                        .gap(8.0)
                                        .center_y()
                                        .child(Text::new("Nested override:").secondary().build(inner_cx))
                                        .child(Button::new("Emerald Child").key("cfg-th-inner").primary().build(inner_cx))
                                }),
                        )
                }),
        );

    // 3. Wave (`demo/wave.tsx`)
    let d_wave = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            ConfigProvider::from_ctx(cx)
                .wave_disabled(true)
                .render_ctx(cx, |scx| {
                    Button::new("Disabled Wave").key("cfg-wave-off").primary().build(scx)
                }),
        )
        .child(
            ConfigProvider::from_ctx(cx)
                .wave_inset(true)
                .render_ctx(cx, |scx| {
                    Button::new("Inset Wave").key("cfg-wave-inset").primary().build(scx)
                }),
        )
        .child(Button::new("Default Wave").key("cfg-wave-def").primary().build(cx));

    // 4. Component Size (`demo/size.tsx`)
    let d_size = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "cfg-sz-seg",
                vec![
                    SegmentedOption::new("small", "Small"),
                    SegmentedOption::new("middle", "Middle"),
                    SegmentedOption::new("large", "Large"),
                ],
                match st.size {
                    ComponentSize::Small => "small",
                    ComponentSize::Middle => "middle",
                    ComponentSize::Large => "large",
                },
            )
            .on_change(|gs: &mut GalleryState, val, _| {
                mutate_doc::<CfgDocState>(gs, "config-provider", "state", |c| {
                    c.size = match val {
                        "small" => ComponentSize::Small,
                        "large" => ComponentSize::Large,
                        _ => ComponentSize::Middle,
                    };
                });
            })
            .build(cx),
        )
        .child(
            ConfigProvider::from_ctx(cx)
                .component_size(st.size)
                .render_ctx(cx, |scx| {
                    row()
                        .flex_wrap()
                        .gap(10.0)
                        .center_y()
                        .child(Button::new("Sized Button").key("cfg-sz-btn").primary().build(scx))
                        .child(Input::new("cfg-sz-inp", &st.size_inp).width(180.0).build(scx))
                }),
        );

    // 5. Holder Render (`demo/holderRender.tsx`)
    let d_holder = ConfigProvider::from_ctx(cx)
        .render_ctx(cx, |scx| {
            let t = scx.theme();
            Modal::method(
                ModalConfirmKind::Confirm,
                "cfg-hr-modal-dlg",
                st.holder_modal_open,
                "ConfigProvider Holder Modal",
                text("Modal opened under ConfigProvider subtree context.")
                    .font(t.font_base())
                    .color(t.color_text_secondary)
                    .wrap(),
            )
            .focus_return("cfg-hr-modal")
            .on_ok(|gs: &mut GalleryState, _| {
                mutate_doc::<CfgDocState>(gs, "config-provider", "state", |c| c.holder_modal_open = false);
            })
            .on_cancel(|gs: &mut GalleryState, _| {
                mutate_doc::<CfgDocState>(gs, "config-provider", "state", |c| c.holder_modal_open = false);
            })
            .build(scx);
            row()
                .flex_wrap()
                .gap(8.0)
                .child(
                    Button::new("message")
                        .key("cfg-hr-msg")
                        .primary()
                        .on_press_tx(|gs: &mut GalleryState, tx| {
                            gs.feedback.message.push_timed(NoticeKind::Info, "This is a normal message", tx);
                        })
                        .build(scx),
                )
                .child(
                    Button::new("notification")
                        .key("cfg-hr-ntf")
                        .primary()
                        .on_press_tx(|gs: &mut GalleryState, tx| {
                            gs.feedback.notify_timed(NoticeKind::Info, "Notification Title", "Global ConfigProvider notification holder.", tx);
                        })
                        .build(scx),
                )
                .child(
                    Button::new("Modal")
                        .key("cfg-hr-modal")
                        .primary()
                        .on_press(|gs: &mut GalleryState| {
                            mutate_doc::<CfgDocState>(gs, "config-provider", "state", |c| c.holder_modal_open = true);
                        })
                        .build(scx),
                )
        });

    // 6. Desktop-First Density & Extensibility Showcase (IdeDense + CustomToken/Locale + Slot/PartModifiers)
    let density_key = match st.density {
        DensityProfile::Standard => "standard",
        DensityProfile::Compact => "compact",
        DensityProfile::DesktopCompact => "desktop-compact",
        DensityProfile::IdeDense => "ide-dense",
    };
    let ext_locale = if st.ext_zh {
        AntLocale::zh_cn().with_ext(GalleryShellLocale::for_locale("zh-CN"))
    } else {
        AntLocale::en_us().with_ext(GalleryShellLocale::for_locale("en-US"))
    };
    let ext_cx = ConfigProvider::from_ctx(cx)
        .dark(st.ext_dark)
        .density(st.density)
        .locale(ext_locale)
        .register_token::<GalleryChromeTokens>()
        .apply_to_ctx(cx);
    let slot_badge = Slot::render(|scx| {
        let ext = scx.theme_ext::<GalleryChromeTokens>();
        let t = scx.theme();
        el().key("cfg-slot-badge")
            .px(8.0)
            .py(3.0)
            .radius(t.border_radius_sm)
            .fill(ext.density_badge_bg)
            .border(1.0, t.color_border)
            .child(
                text(format!(
                    "{} · {} · controlH={:.0}px",
                    ext.density_label,
                    scx.locale().lang_tag(),
                    ext.control_height,
                ))
                .font(t.font_tabular(t.font_size_sm))
                .color(ext.density_badge_fg),
            )
    })
    .render_el(&ext_cx);
    let parts_btn = Button::new(if st.ext_zh {
        "PartModifiers 定制按钮"
    } else {
        "PartModifiers Button"
    })
    .key("cfg-parts-btn")
    .icon(&icons::SETTING)
    .parts(PartModifiers::<ButtonPart>::new().map_root(|node, t| {
        node.border(1.5, t.primary.base)
    }))
    .build(&ext_cx);
    let d_nested = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    Segmented::new(
                        "cfg-density-seg",
                        vec![
                            SegmentedOption::new("standard", "Standard"),
                            SegmentedOption::new("compact", "Compact"),
                            SegmentedOption::new("desktop-compact", "DesktopCompact"),
                            SegmentedOption::new("ide-dense", "IdeDense (24px)"),
                        ],
                        density_key,
                    )
                    .size(ComponentSize::Small)
                    .on_change(|gs: &mut GalleryState, val, _| {
                        mutate_doc::<CfgDocState>(gs, "config-provider", "state", |c| {
                            c.density = match val {
                                "compact" => DensityProfile::Compact,
                                "desktop-compact" => DensityProfile::DesktopCompact,
                                "ide-dense" => DensityProfile::IdeDense,
                                _ => DensityProfile::Standard,
                            };
                        });
                    })
                    .build(cx),
                )
                .child(
                    Switch::new("cfg-locale-sw", st.ext_zh)
                        .checked_children("中文")
                        .unchecked_children("EN")
                        .on_change(|gs: &mut GalleryState| {
                            mutate_doc::<CfgDocState>(gs, "config-provider", "state", |c| {
                                c.ext_zh = !c.ext_zh;
                            });
                        })
                        .build(cx),
                )
                .child(
                    Switch::new("cfg-ext-dark-sw", st.ext_dark)
                        .on_change(|gs: &mut GalleryState| {
                            mutate_doc::<CfgDocState>(gs, "config-provider", "state", |c| {
                                c.ext_dark = !c.ext_dark;
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(Button::new("Scoped Primary").key("cfg-local-btn").primary().build(&ext_cx))
                .child(parts_btn)
                .child(slot_badge),
        );

    let demos = vec![
        CodeBoxSpec::new("cfg-locale", "国际化 (locale)", "通过 ConfigProvider::locale 动态切换子树中所有组件的文案与日历周起始规则。", "ConfigProvider::from_ctx(cx).locale(AntLocale::zh_cn()).render_ctx(cx, ...)", d_locale),
        CodeBoxSpec::new("cfg-nested", "桌面高密度梯度与扩展契约 (IdeDense / CustomToken / PartModifiers)", "切换 Standard / Compact / DesktopCompact / IdeDense (24px) 密度梯度及 CustomToken / CustomLocale / Slot / PartModifiers 扩展能力。", "ConfigProvider::from_ctx(cx).density(DensityProfile::IdeDense).register_token::<GalleryChromeTokens>().apply_to_ctx(cx)", d_nested),
        CodeBoxSpec::new("cfg-theme", "动态主题与嵌套覆盖 (theme)", "支持局部主色、圆角、暗黑模式以及多层嵌套子主题令牌继承。", "ConfigProvider::from_ctx(cx).primary(hex(0x722ED1)).render_ctx(cx, ...)", d_theme),
        CodeBoxSpec::new("cfg-wave", "点击水波纹配置 (wave)", "通过 wave_disabled(true) 与 wave_inset(true) 全局控制组件点击波纹效果。", "ConfigProvider::from_ctx(cx).wave_disabled(true).render_ctx(cx, ...)", d_wave),
        CodeBoxSpec::new("cfg-size", "组件尺寸 (size)", "统一覆盖作用域内 Button、Input、Select 等组件的默认大小。", "ConfigProvider::from_ctx(cx).component_size(size).render_ctx(cx, ...)", d_size),
        CodeBoxSpec::new("cfg-holder-render", "全局持有器上下文 (holderRender)", "将局部 ConfigProvider 上下文应用于反馈触发入口。", "ConfigProvider::from_ctx(cx).component_size(ComponentSize::Small).render_ctx(cx, ...)", d_holder),
    ];

    let apis = vec![
        ApiRow::new("primary / border_radius / dark / compact", "种子色、基础圆角及算法组合", "Color / f32 / bool", "-"),
        ApiRow::new("locale", "注入 AntLocale 国际化语言包", "AntLocale", "en_us"),
        ApiRow::new("component_size / density", "默认控件尺寸或高密度模式", "ComponentSize / DensityProfile", "Middle / Standard"),
        ApiRow::new("wave_disabled / wave_inset", "全局禁用或切换内凹点击波纹", "bool", "false"),
        ApiRow::new("render_empty", "全局自定义空状态占位渲染钩子", "Fn(&str, &UiCtx) -> El", "None"),
        ApiRow::new("button_default_bg_disabled / button_dashed_bg_disabled", "覆盖禁用态按钮背景令牌", "Option<Color>", "None"),
        ApiRow::new("render_ctx", "在派生 UiCtx 上下文中构建局部子树", "FnOnce(&UiCtx) -> T", "-"),
    ];

    let tokens = vec![
        TokenRow::new("seed.color_primary", "全局品牌主色种子", "Color", "#1677FF"),
        TokenRow::new("seed.motion", "全局动画开关键", "bool", "true"),
    ];

    render_doc_page(meta, s, cx, true, demos, apis, tokens)
}
