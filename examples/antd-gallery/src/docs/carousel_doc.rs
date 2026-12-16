//! Dedicated 1:1 Official Ant Design v6.7.3 `Carousel 走马灯` documentation page.

use antd_rune::data_display::carousel::CarouselPart;
use antd_rune::data_entry::choice::{ChoiceOption, RadioOptionType};
use antd_rune::prelude::*;
use rune::{Color, El, TextStyle, col, el, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct CarouselDocLocal {
    dot_pos: DotPosition,
}

impl Default for CarouselDocLocal {
    fn default() -> Self {
        Self {
            dot_pos: DotPosition::Top,
        }
    }
}

fn make_slide(txt: &str, bg: Color) -> El {
    el().fill(bg)
        .center()
        .child(text(txt.to_owned()).font(TextStyle::new(16.0, 600.0)).color(Color::WHITE))
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_carousel(meta, s, cx)
}

pub fn doc_carousel(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let _ = cx.theme();
    let local: CarouselDocLocal = read_doc(cx, "state");

    let make_slides = || {
        let bg = hex(0x364D79);
        vec![
            make_slide("1", bg),
            make_slide("2", bg),
            make_slide("3", bg),
            make_slide("4", bg),
        ]
    };

    // 1. Basic (`demo/basic.tsx`)
    let d_basic = Carousel::new("car-doc-main", s.carousel_idx, make_slides())
        .height(160.0)
        .arrows(false)
        .on_change(|g: &mut GalleryState, idx, _| g.carousel_idx = idx)
        .build(cx);

    // 2. Placement (`demo/placement.tsx`)
    let pos_key = match local.dot_pos {
        DotPosition::Top => "top",
        DotPosition::Bottom => "bottom",
        DotPosition::Left => "start",
        DotPosition::Right => "end",
    };
    let d_placement = col()
        .w_full()
        .gap(8.0)
        .child(
            RadioGroup::new(
                "car-pos-seg",
                vec![
                    ChoiceOption::new("top", "Top"),
                    ChoiceOption::new("bottom", "Bottom"),
                    ChoiceOption::new("start", "Start"),
                    ChoiceOption::new("end", "End"),
                ],
                pos_key,
            )
            .option_type(RadioOptionType::Button)
            .on_change(|g: &mut GalleryState, v, _| {
                mutate_doc::<CarouselDocLocal>(g, "carousel", "state", |d| {
                    d.dot_pos = match v {
                        "bottom" => DotPosition::Bottom,
                        "start" => DotPosition::Left,
                        "end" => DotPosition::Right,
                        _ => DotPosition::Top,
                    };
                });
            })
            .build(cx),
        )
        .child(
            Carousel::new("car-doc-pos", 0, make_slides())
                .height(160.0)
                .arrows(false)
                .dot_position(local.dot_pos)
                .build(cx),
        );

    // 3. Autoplay (`demo/autoplay.tsx`)
    let d_auto = Carousel::new("car-doc-auto", 0, make_slides())
        .height(160.0)
        .arrows(false)
        .autoplay(true)
        .autoplay_badge(false)
        .build(cx);

    // 4. Fade effect (`demo/fade.tsx`)
    let d_fade = Carousel::new("car-doc-fade", 0, make_slides())
        .height(160.0)
        .fade(true)
        .arrows(false)
        .build(cx);

    // 5. Arrows + infinite=false (`demo/arrows.tsx`)
    let d_arrows = col()
        .w_full()
        .gap(16.0)
        .child(
            Carousel::new("car-doc-arrows-h", 0, make_slides())
                .height(160.0)
                .arrows(true)
                .infinite(false)
                .build(cx),
        )
        .child(
            Carousel::new("car-doc-arrows-v", 0, make_slides())
                .height(160.0)
                .arrows(true)
                .dot_position(DotPosition::Left)
                .infinite(false)
                .parts(PartModifiers::<CarouselPart>::default())
                .build(cx),
        );

    // 6. Autoplay dotDuration (`demo/dot-duration.tsx`)
    let d_dot_duration = Carousel::new("car-doc-duration", 0, make_slides())
        .height(160.0)
        .arrows(false)
        .autoplay(true)
        .autoplay_badge(false)
        .dot_duration(true)
        .autoplay_speed(5000.0)
        .pause_on_hover(true)
        .build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("car-basic", "基本轮播与切换箭头", "点击左右边缘箭头或底部 16px -> 24px 胶囊指示条切换面板。", "Carousel::new(\"car\", s.idx, slides).height(160.0).arrows(true).on_change(...).build(cx)", d_basic),
            CodeBoxSpec::new("car-placement", "指示点位置 (Top / Bottom / Left / Right)", "切换上方分段控制器，实时演示四个方位的水平/垂直胶囊指示条（非受控点击切换）。", "Carousel::new(\"car-pos\", 0, slides).dot_position(DotPosition::Left).arrows(false).build(cx)", d_placement),
            CodeBoxSpec::new("car-autoplay", "切换箭头、自动播放与渐显 (Autoplay & Fade)", "通过开关组合控制 arrows、autoplay 状态徽标与 fade 透明度过渡效果。", "Carousel::new(\"car-auto\", 0, slides).arrows(true).autoplay(true).fade(true).build(cx)", d_auto),
            CodeBoxSpec::new("car-fade", "渐显过渡 (Fade)", "对照官方 fade.tsx：开启 .fade(true) 采用纯透明度交叉淡入切换。", "Carousel::new(\"car-fade\", 0, slides).fade(true).build(cx)", d_fade),
            CodeBoxSpec::new("car-arrows", "导航箭头与非循环边界 (arrows & infinite = false)", "对照官方 arrows.tsx：关闭 infinite 时首/末页箭头自动进入禁用态，支持水平及垂直箭头。", "Carousel::new(\"car-arr\", 0, slides).arrows(true).infinite(false).build(cx)", d_arrows),
            CodeBoxSpec::new("car-dot-duration", "展示播放进度条与悬停暂停 (dotDuration)", "对照官方 dot-duration.tsx：激活指示条按 autoplay_speed(5000) 线性填充进度，悬停即暂停并收敛为 0-FPS 静止。", "Carousel::new(\"car-dur\", 0, slides).autoplay(true).dot_duration(true).autoplay_speed(5000.0).build(cx)", d_dot_duration),
        ],
        vec![
            ApiRow::new("height", "走马灯视口像素高度", "f32", "160.0"),
            ApiRow::new("arrows / infinite", "是否显示前后箭头 / 是否循环首尾切换", "bool", "true / true"),
            ApiRow::new("dots / dot_position", "指示条开关与四个方位停靠", "bool / DotPosition", "true / Bottom"),
            ApiRow::new("autoplay / autoplay_speed", "自动轮播标识与单页停留时长（ms）", "bool / f32", "false / 3000.0"),
            ApiRow::new("dot_duration / pause_on_hover", "激活指示条线性进度与鼠标悬停暂停", "bool", "false / true"),
            ApiRow::new("fade", "渐显淡入过渡模式（Scrollx | Fade）", "bool", "false"),
            ApiRow::new("parts", "语义化结构样式覆盖", "PartModifiers<CarouselPart>", "Default"),
            ApiRow::new("on_change", "切换面板索引回调（省略时自动启用非受控回退）", "Fn(&mut S, usize, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("dotWidth / dotActiveWidth", "未激活 / 激活指示条宽度", "f32", "16.0 / 24.0"),
            TokenRow::new("dotHeight / dotOffset", "指示条高度与边缘偏移", "f32", "3.0 / 12.0"),
            TokenRow::new("arrowSize / arrowOffset", "切换箭头大小与边缘距离", "f32", "16.0 / 8.0"),
        ],
    )
}
