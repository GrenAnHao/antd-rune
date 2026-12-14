//! Dedicated 1:1 Official Ant Design v6.7.3 `Splitter 分隔面板` documentation page.

use std::cell::RefCell;

use antd_rune::prelude::*;
use rune::{El, Shadow, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

thread_local! {
    static SPLIT_CONTROL_RESIZABLE: RefCell<bool> = const { RefCell::new(true) };
    static SPLIT_COLLAPSIBLE_MOTION: RefCell<bool> = const { RefCell::new(true) };
    static SPLIT_ICON_MODE: RefCell<&'static str> = const { RefCell::new("true") };
    static SPLIT_RESET_SIZES: RefCell<[f32; 3]> = const { RefCell::new([0.3, 0.4, 0.3]) };
}

fn desc(label: &str, theme: &AntTheme) -> El {
    col()
        .w_full()
        .h_full()
        .center()
        .child(
            text(label.to_owned())
                .font(theme.heading(5))
                .color(theme.color_text_secondary),
        )
}

fn demo_shell(height: f32, theme: &AntTheme, child: El) -> El {
    let shadow_alpha = if theme.dark { 0.36 } else { 0.10 };
    el().w_full()
        .h(height)
        .fill(theme.color_bg_container)
        .box_shadow(Shadow {
            blur: 10.0,
            color: antd_rune::rgba(0, 0, 0, shadow_alpha),
            ..Shadow::default()
        })
        .child(child)
}

pub fn doc_splitter(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let control_resizable = SPLIT_CONTROL_RESIZABLE.with(|c| *c.borrow());
    let motion = SPLIT_COLLAPSIBLE_MOTION.with(|c| *c.borrow());
    let icon_mode_key = SPLIT_ICON_MODE.with(|c| *c.borrow());
    let reset_sizes = SPLIT_RESET_SIZES.with(|c| *c.borrow());

    let icon_mode = match icon_mode_key {
        "auto" => ShowCollapsibleIcon::Auto,
        "false" => ShowCollapsibleIcon::Never,
        _ => ShowCollapsibleIcon::Always,
    };

    // 1. 基本用法 (demo/size.tsx)
    let d_size = demo_shell(
        200.0,
        theme,
        Splitter::panels(
            "split-basic",
            vec![
                SplitterPanel::new(desc("First", theme))
                    .default_size(0.4)
                    .min(0.2)
                    .max(0.7),
                SplitterPanel::new(desc("Second", theme)),
            ],
        )
        .build_panels(theme),
    );

    // 2. 受控模式 (demo/control.tsx)
    let d_control = col()
        .w_full()
        .gap(16.0)
        .child(demo_shell(
            200.0,
            theme,
            Splitter::new("split-control", desc("First", theme), desc("Second", theme))
                .bounds(0.05, 0.95)
                .resizable(control_resizable)
                .bind(|st: &mut GalleryState| &mut st.split_ratio)
                .build(s.split_ratio, theme),
        ))
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    Switch::new("split-control-sw", control_resizable)
                        .checked_children("Enabled")
                        .unchecked_children("Disabled")
                        .label("Enabled")
                        .on_change(|_st: &mut GalleryState| {
                            SPLIT_CONTROL_RESIZABLE.with(|c| {
                                let mut b = c.borrow_mut();
                                *b = !*b;
                            });
                        })
                        .build(theme),
                )
                .child(
                    Button::new("Reset")
                        .key("split-control-reset")
                        .on_press(|st: &mut GalleryState| st.split_ratio = 0.5)
                        .build(theme),
                ),
        );

    // 3. 垂直方向 (demo/vertical.tsx)
    let d_vertical = demo_shell(
        300.0,
        theme,
        Splitter::panels(
            "split-vert",
            vec![
                SplitterPanel::new(desc("First", theme)),
                SplitterPanel::new(desc("Second", theme)),
            ],
        )
        .vertical(true)
        .build_panels(theme),
    );

    // 4. 可折叠 (demo/collapsible.tsx)
    let collapsible_pair = |key: &'static str, layout: SplitterLayout| {
        Splitter::panels(
            key,
            vec![
                SplitterPanel::new(desc("First", theme))
                    .collapsible(true)
                    .min(0.2),
                SplitterPanel::new(desc("Second", theme)).collapsible(true),
            ],
        )
        .orientation(layout)
        .collapsible_motion(motion)
        .build_panels(theme)
    };
    let d_collapsible = col()
        .w_full()
        .gap(16.0)
        .child(
            row().gap(16.0).center_y().child(
                Switch::new("split-motion-sw", motion)
                    .checked_children("motion")
                    .unchecked_children("motion")
                    .label("motion")
                    .on_change(|_st: &mut GalleryState| {
                        SPLIT_COLLAPSIBLE_MOTION.with(|c| {
                            let mut b = c.borrow_mut();
                            *b = !*b;
                        });
                    })
                    .build(theme),
            ),
        )
        .child(demo_shell(
            200.0,
            theme,
            collapsible_pair("split-col-h", SplitterLayout::Horizontal),
        ))
        .child(demo_shell(
            300.0,
            theme,
            collapsible_pair("split-col-v", SplitterLayout::Vertical),
        ));

    // 5. 可折叠图标显示 (demo/collapsibleIcon.tsx)
    let d_collapsible_icon = col()
        .w_full()
        .gap(20.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    text("ShowCollapsibleIcon:")
                        .font(theme.font_base())
                        .color(theme.color_text),
                )
                .child(
                    RadioGroup::new(
                        "split-icon-mode-rg",
                        vec![
                            ChoiceOption::new("auto", "Auto"),
                            ChoiceOption::new("true", "True"),
                            ChoiceOption::new("false", "False"),
                        ],
                        icon_mode_key,
                    )
                    .on_change(|_st: &mut GalleryState, val, _| {
                        let next = match val {
                            "auto" => "auto",
                            "false" => "false",
                            _ => "true",
                        };
                        SPLIT_ICON_MODE.with(|c| *c.borrow_mut() = next);
                    })
                    .build(theme),
                ),
        )
        .child(demo_shell(
            200.0,
            theme,
            Splitter::panels(
                "split-col-icon",
                vec![
                    SplitterPanel::new(desc("First", theme))
                        .collapsible(true)
                        .show_collapsible_icon(icon_mode)
                        .min(0.2),
                    SplitterPanel::new(desc("Second", theme))
                        .collapsible(true)
                        .show_collapsible_icon(icon_mode),
                    SplitterPanel::new(desc("Third", theme))
                        .collapsible(true)
                        .show_collapsible_icon(icon_mode),
                ],
            )
            .build_panels(theme),
        ));

    // 6. 多面板 (demo/multiple.tsx)
    let d_multiple = demo_shell(
        200.0,
        theme,
        Splitter::panels(
            "split-multiple",
            vec![
                SplitterPanel::new(desc("Panel 1", theme)).collapsible(true),
                SplitterPanel::new(desc("Panel 2", theme)).collapsible_start(true),
                SplitterPanel::new(desc("Panel 3", theme)),
            ],
        )
        .build_panels(theme),
    );

    // 7. 复杂组合 (demo/group.tsx)
    let d_group = demo_shell(
        300.0,
        theme,
        Splitter::panels(
            "split-group-outer",
            vec![
                SplitterPanel::new(desc("Left", theme)).collapsible(true),
                SplitterPanel::new(
                    Splitter::panels(
                        "split-group-inner",
                        vec![
                            SplitterPanel::new(desc("Top", theme)),
                            SplitterPanel::new(desc("Bottom", theme)),
                        ],
                    )
                    .orientation(SplitterLayout::Vertical)
                    .build_panels(theme),
                ),
            ],
        )
        .build_panels(theme),
    );

    // 8. 延迟渲染模式 (demo/lazy.tsx)
    let d_lazy = col()
        .w_full()
        .gap(16.0)
        .child(demo_shell(
            200.0,
            theme,
            Splitter::panels(
                "split-lazy-h",
                vec![
                    SplitterPanel::new(desc("First", theme))
                        .default_size(0.4)
                        .min(0.2)
                        .max(0.7),
                    SplitterPanel::new(desc("Second", theme)),
                ],
            )
            .lazy(true)
            .build_panels(theme),
        ))
        .child(demo_shell(
            200.0,
            theme,
            Splitter::panels(
                "split-lazy-v",
                vec![
                    SplitterPanel::new(desc("First", theme))
                        .default_size(0.4)
                        .min(0.3)
                        .max(0.7),
                    SplitterPanel::new(desc("Second", theme)),
                ],
            )
            .orientation(SplitterLayout::Vertical)
            .lazy(true)
            .build_panels(theme),
        ));

    // 9. 双击重置 (demo/reset.tsx)
    let d_reset = demo_shell(
        200.0,
        theme,
        Splitter::panels(
            "split-reset-3",
            vec![
                SplitterPanel::new(desc("Panel 1", theme)).size(reset_sizes[0]),
                SplitterPanel::new(desc("Panel 2", theme)).size(reset_sizes[1]),
                SplitterPanel::new(desc("Panel 3", theme)).size(reset_sizes[2]),
            ],
        )
        .on_resize(|_st: &mut GalleryState, next, _| {
            if next.len() == 3 {
                SPLIT_RESET_SIZES.with(|c| *c.borrow_mut() = [next[0], next[1], next[2]]);
            }
        })
        .on_dragger_double_click(|_st: &mut GalleryState, _idx, _| {
            SPLIT_RESET_SIZES.with(|c| *c.borrow_mut() = [0.3, 0.4, 0.3]);
        })
        .build_panels(theme),
    );

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new(
                "splitter-size",
                "基本用法",
                "可以调整面板大小及设置限制范围。默认触发区宽 6px、居中抓手条 2px。",
                "Splitter::panels(\"split-basic\", vec![\n    SplitterPanel::new(first).default_size(0.4).min(0.2).max(0.7),\n    SplitterPanel::new(second),\n]).build_panels(&theme)",
                d_size,
            ),
            CodeBoxSpec::new(
                "splitter-control",
                "受控模式",
                "使用双向绑定或 on_resize 自由控制切分比例，支持动态禁用调整或一键重置。",
                "Splitter::new(\"split\", first, second)\n    .resizable(enabled)\n    .bind(|st: &mut State| &mut st.split_ratio)\n    .build(s.split_ratio, &theme)",
                d_control,
            ),
            CodeBoxSpec::new(
                "splitter-vertical",
                "垂直方向",
                "使用 vertical(true) / orientation(SplitterLayout::Vertical) 垂直切分区域。",
                "Splitter::panels(\"v-split\", vec![SplitterPanel::new(first), SplitterPanel::new(second)])\n    .vertical(true)\n    .build_panels(&theme)",
                d_vertical,
            ),
            CodeBoxSpec::new(
                "splitter-collapsible",
                "可折叠",
                "悬停分隔条两侧展开 12×24 / 24×12 快捷折叠按钮，支持 collapsible_motion(true) 平滑过渡。",
                "Splitter::panels(\"c-split\", vec![\n    SplitterPanel::new(first).collapsible(true).min(0.2),\n    SplitterPanel::new(second).collapsible(true),\n]).collapsible_motion(motion).build_panels(&theme)",
                d_collapsible,
            ),
            CodeBoxSpec::new(
                "splitter-collapsible-icon",
                "可折叠图标显示",
                "自定义面板快捷折叠按钮显示模式：Auto（悬停显示）/ Always（常驻）/ Never（隐藏）。",
                "SplitterPanel::new(pane)\n    .collapsible(true)\n    .show_collapsible_icon(ShowCollapsibleIcon::Always)",
                d_collapsible_icon,
            )
            .ribbon("5.27.0"),
            CodeBoxSpec::new(
                "splitter-multiple",
                "多面板",
                "支持任意数量 SplitterPanel 联动拖拽与逐边独立配置 collapsible。",
                "Splitter::panels(\"multi\", vec![\n    SplitterPanel::new(p1).collapsible(true),\n    SplitterPanel::new(p2).collapsible_start(true),\n    SplitterPanel::new(p3),\n]).build_panels(&theme)",
                d_multiple,
            ),
            CodeBoxSpec::new(
                "splitter-group",
                "复杂组合",
                "水平与垂直 Splitter 无边框嵌套组合，构建多栏工作台界面。",
                "Splitter::panels(\"outer\", vec![\n    SplitterPanel::new(left).collapsible(true),\n    SplitterPanel::new(Splitter::panels(\"inner\", vec![top, bottom]).vertical(true).build_panels(&theme)),\n]).build_panels(&theme)",
                d_group,
            ),
            CodeBoxSpec::new(
                "splitter-lazy",
                "延迟渲染模式",
                "设置 lazy(true) 拖拽期间仅移动半透明预览基准线，松手后统一更新面板尺寸。",
                "Splitter::panels(\"lazy\", vec![\n    SplitterPanel::new(first).default_size(0.4).min(0.2).max(0.7),\n    SplitterPanel::new(second),\n]).lazy(true).build_panels(&theme)",
                d_lazy,
            )
            .ribbon("5.23.0"),
            CodeBoxSpec::new(
                "splitter-reset",
                "双击重置",
                "通过 on_dragger_double_click 监听分隔条双击事件并重置受控面板比例。",
                "Splitter::panels(\"reset\", vec![p1, p2, p3])\n    .on_resize(...)\n    .on_dragger_double_click(...)\n    .build_panels(&theme)",
                d_reset,
            )
            .ribbon("6.3.0"),
        ],
        vec![
            ApiRow::new("layout / orientation / vertical", "布局方向 (Horizontal | Vertical)", "SplitterLayout / bool", "Horizontal"),
            ApiRow::new("lazy", "延迟渲染模式：拖拽时显示半透明预览条并在释放时提交", "bool", "false"),
            ApiRow::new("collapsible / collapsible_motion", "快捷折叠与折叠平滑动画 (0.3s ease-in-out)", "bool", "false"),
            ApiRow::new("show_collapsible_icon", "折叠按钮显示模式 (Auto | Always | Never)", "ShowCollapsibleIcon", "Auto"),
            ApiRow::new("on_resize / on_dragger_double_click", "面板尺寸变化与分隔条双击事件回调", "Callback", "-"),
            ApiRow::new("SplitterPanel::{default_size, size, min, max, resizable, collapsible}", "单面板初始/受控比例与最小最大范围配置", "SplitterPanel", "-"),
        ],
        vec![
            TokenRow::new("splitBarSize / splitTriggerSize / splitBarDraggableSize", "分隔线视觉宽度 / 拖拽热区宽度 / 抓手长度", "f32", "2 / 6 / 20"),
            TokenRow::new("color_bg_text_hover (controlItemBgHover)", "分隔轨与折叠按钮默认底色", "Color", "rgba(0,0,0,0.06)"),
            TokenRow::new("primary.bg / primary.bg_hover", "分隔轨及折叠按钮悬停/按压态颜色", "Color", "#e6f4ff / #bae0ff"),
            TokenRow::new("color_fill", "居中抓手药丸填充色", "Color", "rgba(0,0,0,0.15)"),
        ],
    )
}
