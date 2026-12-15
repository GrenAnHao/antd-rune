//! Demos 19-25 for the Ant Design v6 `DatePicker` documentation page.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cursor, TextStyle, col, el, row, text};

use super::DP_DEMO;
use crate::state::GalleryState;

pub(super) fn demos_part_c(theme: &AntTheme, layer: &mut OverlayLayer) -> Vec<crate::code_box::CodeBoxSpec> {
    let view = CalendarDate::new(2026, 12, 1);
    let today = CalendarDate::new(2026, 12, 12);

    // 19. external-panel.tsx
    let (ext_dd, ext_panel, ext_date, ext_rdd, ext_rpanel, ext_rs, ext_re, ext_rv, ext_sel_s, _ext_sel_e) =
        DP_DEMO.with(|d| {
            let st = d.borrow();
            (
                st.ext_dd_open,
                st.ext_panel_open,
                st.ext_date,
                st.ext_rdd_open,
                st.ext_rpanel_open,
                st.ext_rstart,
                st.ext_rend,
                st.ext_rview,
                st.ext_rsel_start,
                st.ext_rsel_end,
            )
        });

    let menu_item_btn = |key: &str, lbl: &str, on_press: rune::TxHandler| {
        row()
            .key(key.to_owned())
            .role("menuitem")
            .label(lbl.to_owned())
            .w_full()
            .h(32.0)
            .px(12.0)
            .center_y()
            .radius(theme.border_radius_sm)
            .hover_fill(theme.color_fill_tertiary)
            .cursor(Cursor::Pointer)
            .keyboard_focus_only()
            .on_press(on_press)
            .child(text(lbl.to_owned()).font(theme.font_base()).color(theme.color_text))
    };

    if ext_dd {
        let mut dd_col = col().w(140.0).padding(4.0).gap(2.0)
            .child(menu_item_btn("dp-ext-today", "Today", rune::TxHandler::from_erased(|_, _| {
                DP_DEMO.with(|d| { let mut st = d.borrow_mut(); st.ext_date = CalendarDate::new(2026, 12, 12); st.ext_dd_open = false; st.ext_panel_open = false; });
            })))
            .child(menu_item_btn("dp-ext-tomorrow", "Tomorrow", rune::TxHandler::from_erased(|_, _| {
                DP_DEMO.with(|d| { let mut st = d.borrow_mut(); st.ext_date = CalendarDate::new(2026, 12, 13); st.ext_dd_open = false; st.ext_panel_open = false; });
            })))
            .child(menu_item_btn("dp-ext-custom", "Customize", rune::TxHandler::from_erased(|_, _| {
                DP_DEMO.with(|d| { d.borrow_mut().ext_panel_open = true; });
            })));
        if ext_panel {
            dd_col = dd_col.child(
                DatePanel::new("dp-ext-panel-inner", Some(ext_date))
                    .on_select(|_: &mut GalleryState, picked, _| {
                        DP_DEMO.with(|d| {
                            let mut st = d.borrow_mut();
                            st.ext_date = picked;
                            st.ext_panel_open = false;
                            st.ext_dd_open = false;
                        });
                    })
                    .build(theme),
            );
        }
        push_external_panel(
            layer,
            "dp-ext-dp-trig",
            "dp-ext-dp-scrim",
            dd_col,
            theme,
            rune::TxHandler::from_erased(|_, _| {
                DP_DEMO.with(|d| { let mut st = d.borrow_mut(); st.ext_dd_open = false; st.ext_panel_open = false; });
            }),
        );
    }

    if ext_rdd {
        let mut rdd_col = col().w(160.0).padding(4.0).gap(2.0)
            .child(menu_item_btn("dp-ext-7d", "7 days", rune::TxHandler::from_erased(|_, _| {
                DP_DEMO.with(|d| {
                    let mut st = d.borrow_mut();
                    st.ext_rstart = Some(CalendarDate::new(2026, 12, 12));
                    st.ext_rend = Some(CalendarDate::new(2026, 12, 19));
                    st.ext_rdd_open = false;
                    st.ext_rpanel_open = false;
                });
            })))
            .child(menu_item_btn("dp-ext-30d", "30 days", rune::TxHandler::from_erased(|_, _| {
                DP_DEMO.with(|d| {
                    let mut st = d.borrow_mut();
                    st.ext_rstart = Some(CalendarDate::new(2026, 12, 12));
                    st.ext_rend = Some(CalendarDate::new(2027, 1, 11));
                    st.ext_rdd_open = false;
                    st.ext_rpanel_open = false;
                });
            })))
            .child(menu_item_btn("dp-ext-rcustom", "Customize", rune::TxHandler::from_erased(|_, _| {
                DP_DEMO.with(|d| d.borrow_mut().ext_rpanel_open = true);
            })));
        if ext_rpanel {
            rdd_col = rdd_col.child(
                DatePanel::new("dp-ext-rpanel-inner", ext_sel_s.or(Some(today)))
                    .view_month(ext_rv)
                    .on_select(|_: &mut GalleryState, picked, _| {
                        DP_DEMO.with(|d| {
                            let mut st = d.borrow_mut();
                            st.ext_rstart = Some(picked);
                            st.ext_rend = Some(picked.add_days(3));
                            st.ext_rsel_start = st.ext_rstart;
                            st.ext_rsel_end = st.ext_rend;
                            st.ext_rpanel_open = false;
                            st.ext_rdd_open = false;
                        });
                    })
                    .build(theme),
            );
        }
        push_external_panel(
            layer,
            "dp-ext-rp-trig",
            "dp-ext-rp-scrim",
            rdd_col,
            theme,
            rune::TxHandler::from_erased(|_, _| {
                DP_DEMO.with(|d| { let mut st = d.borrow_mut(); st.ext_rdd_open = false; st.ext_rpanel_open = false; });
            }),
        );
    }

    let range_lbl = match (ext_rs, ext_re) {
        (Some(a), Some(b)) => format!("{} ~ {}", a.format_iso(), b.format_iso()),
        _ => "Select range".into(),
    };
    let d_external_panel = row()
        .w_full()
        .flex_wrap()
        .gap(32.0)
        .child(
            col().gap(10.0)
                .child(text("DatePicker").font(theme.font_base()).color(theme.color_text))
                .child(
                    row()
                        .key("dp-ext-dp-trig")
                        .role("button")
                        .label(ext_date.format_iso())
                        .gap(6.0)
                        .center_y()
                        .cursor(Cursor::Pointer)
                        .keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(|_, _| {
                            DP_DEMO.with(|d| { let mut st = d.borrow_mut(); st.ext_dd_open = !st.ext_dd_open; });
                        }))
                        .child(text(ext_date.format_iso()).font(theme.font_base()).color(theme.color_text))
                        .child(AntIcon::new(&icons::DOWN).size(12.0).color(theme.color_text_tertiary).build(theme)),
                ),
        )
        .child(
            col().gap(10.0)
                .child(text("RangePicker").font(theme.font_base()).color(theme.color_text))
                .child(
                    row()
                        .key("dp-ext-rp-trig")
                        .role("button")
                        .label(range_lbl.clone())
                        .gap(6.0)
                        .center_y()
                        .cursor(Cursor::Pointer)
                        .keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(|_, _| {
                            DP_DEMO.with(|d| { let mut st = d.borrow_mut(); st.ext_rdd_open = !st.ext_rdd_open; });
                        }))
                        .child(text(range_lbl).font(theme.font_base()).color(theme.color_text))
                        .child(AntIcon::new(&icons::DOWN).size(12.0).color(theme.color_text_tertiary).build(theme)),
                ),
        );

    // 20. buddhist-era.tsx
    let d2024 = CalendarDate::new(2024, 1, 1);
    let h4 = |lbl: &str| {
        el().mt(4.0)
            .mb(4.0)
            .child(text(lbl).font(TextStyle::new(20.0, 600.0).lh(28.0)).color(theme.color_text))
    };
    let d_buddhist = col()
        .w_full()
        .gap(8.0)
        .child(h4("By locale props"))
        .child(DatePicker::new("dp-be-1", Some(d2024), d2024).buddhist_era(true).build(theme, layer))
        .child(DatePicker::new("dp-be-2", Some(d2024), d2024).buddhist_era(true).show_time(true).build(theme, layer))
        .child(h4("By ConfigProvider"))
        .child(DatePicker::new("dp-be-3", Some(d2024), d2024).buddhist_era(true).build(theme, layer))
        .child(DatePicker::new("dp-be-4", Some(d2024), d2024).buddhist_era(true).show_time(true).build(theme, layer));

    // 21. status.tsx
    let d_status = col()
        .w_full()
        .gap(12.0)
        .child(DatePicker::new("dp-st-err", None, view).status(ValidateStatus::Error).block(true).build(theme, layer))
        .child(DatePicker::new("dp-st-warn", None, view).status(ValidateStatus::Warning).block(true).build(theme, layer))
        .child(RangePicker::new("dp-st-rerr", None, None, view).status(ValidateStatus::Error).block(true).build(theme, layer))
        .child(RangePicker::new("dp-st-rwarn", None, None, view).status(ValidateStatus::Warning).block(true).build(theme, layer));

    // 22. variant.tsx
    let mut var_row = |id_s: &str, id_r: &str, var: Variant, ph_s: &str, ph_rs: &str, ph_re: &str| {
        row()
            .w_full()
            .flex_wrap()
            .gap(8.0)
            .child(DatePicker::new(id_s, None, view).placeholder(ph_s).variant(var).build(theme, layer))
            .child(RangePicker::new(id_r, None, None, view).placeholders(ph_rs, ph_re).variant(var).build(theme, layer))
    };
    let d_variants = col()
        .w_full()
        .gap(12.0)
        .child(var_row("dp-var-out", "dp-rvar-out", Variant::Outlined, "Outlined", "Outlined Start", "Outlined End"))
        .child(var_row("dp-var-fill", "dp-rvar-fill", Variant::Filled, "Filled", "Filled Start", "Filled End"))
        .child(var_row("dp-var-none", "dp-rvar-none", Variant::Borderless, "Borderless", "Borderless Start", "Borderless End"))
        .child(var_row("dp-var-under", "dp-rvar-under", Variant::Underlined, "Underlined", "Underlined Start", "Underlined End"));

    // 23. style-class.tsx
    let obj_styles = PickerStyles::default()
        .root_border_color(theme.primary.base)
        .root_width(200.0)
        .input_italic(true)
        .suffix_opacity(0.85);
    let purple = hex(0x722ED1);
    let fn_primary = theme.primary.base;
    let d_style_class = col()
        .w_full()
        .gap(12.0)
        .child(
            DatePicker::new("dp-sc-obj", None, view)
                .placeholder("Object")
                .styles(obj_styles)
                .build(theme, layer),
        )
        .child(
            DatePicker::new("dp-sc-fn", None, view)
                .placeholder("Function")
                .size(ComponentSize::Large)
                .styles_fn(move |info| {
                    if info.size == ComponentSize::Large {
                        PickerStyles::default()
                            .root_border_color(purple)
                            .root_width(200.0)
                            .popup(
                                PickerPopupStyles::default()
                                    .container_border_color(purple)
                                    .container_radius(8.0),
                            )
                    } else {
                        PickerStyles::default().root_border_color(fn_primary).root_width(200.0)
                    }
                })
                .build(theme, layer),
        );

    // 24. placement.tsx
    let cur_pl = DP_DEMO.with(|d| d.borrow().placement);
    let pl_key = match cur_pl {
        Placement::TopRight => "topRight",
        Placement::BottomLeft => "bottomLeft",
        Placement::BottomRight => "bottomRight",
        _ => "topLeft",
    };
    let d_placement = col()
        .w_full()
        .gap(16.0)
        .child(
            RadioGroup::new(
                "dp-pl-rg",
                vec![
                    ChoiceOption::new("topLeft", "topLeft"),
                    ChoiceOption::new("topRight", "topRight"),
                    ChoiceOption::new("bottomLeft", "bottomLeft"),
                    ChoiceOption::new("bottomRight", "bottomRight"),
                ],
                pl_key,
            )
            .option_type(RadioOptionType::Button)
            .on_change(|_: &mut GalleryState, v, _| {
                DP_DEMO.with(|d| {
                    d.borrow_mut().placement = match v {
                        "topRight" => Placement::TopRight,
                        "bottomLeft" => Placement::BottomLeft,
                        "bottomRight" => Placement::BottomRight,
                        _ => Placement::TopLeft,
                    };
                });
            })
            .build(theme),
        )
        .child(DatePicker::new("dp-pl-single", None, view).placement(cur_pl).build(theme, layer))
        .child(RangePicker::new("dp-pl-range", None, None, view).placement(cur_pl).build(theme, layer));

    // 25. suffix.tsx
    let d_suffix = col()
        .w_full()
        .gap(12.0)
        .child(DatePicker::new("dp-suf-1", None, view).suffix_icon(&icons::SMILE).build(theme, layer))
        .child(DatePicker::new("dp-suf-2", None, view).suffix_icon(&icons::SMILE).picker(PickerMode::Month).build(theme, layer))
        .child(RangePicker::new("dp-suf-3", None, None, view).suffix_icon(&icons::SMILE).build(theme, layer))
        .child(DatePicker::new("dp-suf-4", None, view).suffix_icon(&icons::SMILE).picker(PickerMode::Week).build(theme, layer))
        .child(DatePicker::new("dp-suf-5", None, view).suffix_text("ab").build(theme, layer))
        .child(DatePicker::new("dp-suf-6", None, view).suffix_text("ab").picker(PickerMode::Month).build(theme, layer))
        .child(RangePicker::new("dp-suf-7", None, None, view).suffix_text("ab").build(theme, layer))
        .child(DatePicker::new("dp-suf-8", None, view).suffix_text("ab").picker(PickerMode::Week).build(theme, layer))
        .child(DatePicker::new("dp-suf-9", None, view).prefix_icon(&icons::SMILE).picker(PickerMode::Week).build(theme, layer))
        .child(DatePicker::new("dp-suf-10", None, view).prefix_text("Event Period").picker(PickerMode::Week).build(theme, layer))
        .child(RangePicker::new("dp-suf-11", None, None, view).prefix_icon(&icons::SMILE).picker(PickerMode::Week).build(theme, layer))
        .child(RangePicker::new("dp-suf-12", None, None, view).prefix_text("Event Period").picker(PickerMode::Week).build(theme, layer));

    vec![
        crate::code_box::CodeBoxSpec::new("dp-external-panel", "外部使用面板", "可通过 DatePanel 与 push_external_panel 在下拉菜单或外部容器内按需展示与驱动日历面板。", "Dropdown + DatePanel::new(\"panel\", Some(date)).on_select(...).build(&theme)", d_external_panel),
        crate::code_box::CodeBoxSpec::new("dp-buddhist-era", "佛历格式", "开启 buddhist_era(true) 后使用佛历年份 (公元年份 + 543) 展示与解析。", "DatePicker::new(\"dp\", Some(d), d).buddhist_era(true).show_time(true).build(&theme, &mut layer)", d_buddhist).ribbon("5.14.0"),
        crate::code_box::CodeBoxSpec::new("dp-status", "自定义状态", "使用 status 为 DatePicker / RangePicker 添加 Error 或 Warning 校验状态。", "DatePicker::new(\"dp\", None, v).status(ValidateStatus::Error).block(true).build(&theme, &mut layer)", d_status),
        crate::code_box::CodeBoxSpec::new("dp-variants", "形态变体", "支持 Outlined / Filled / Borderless / Underlined 四种 Ant Design v6 形态。", "RangePicker::new(\"rp\", None, None, v).variant(Variant::Filled).build(&theme, &mut layer)", d_variants).ribbon("5.13.0"),
        crate::code_box::CodeBoxSpec::new("dp-style-class", "自定义语义结构的样式和类", "通过 styles 对象或 styles_fn 状态函数精细定制触发器与弹出容器边框、圆角和文本样式。", "DatePicker::new(\"dp\", None, v).styles_fn(|info| ...).build(&theme, &mut layer)", d_style_class).ribbon("6.0.0"),
        crate::code_box::CodeBoxSpec::new("dp-placement", "弹出位置", "可以通过 placement 手动指定弹出的位置（topLeft / topRight / bottomLeft / bottomRight）。", "RangePicker::new(\"rp\", None, None, v).placement(Placement::TopLeft).build(&theme, &mut layer)", d_placement),
        crate::code_box::CodeBoxSpec::new("dp-suffix", "前后缀", "自定义选择器前缀 (prefix) 与后缀 (suffix) 图标或文案。", "DatePicker::new(\"dp\", None, v).prefix_text(\"Event Period\").picker(PickerMode::Week).build(&theme, &mut layer)", d_suffix).ribbon("6.7.0"),
    ]
}
