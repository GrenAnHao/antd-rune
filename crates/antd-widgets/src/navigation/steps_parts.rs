//! Shared helpers for Ant Design `Steps`: palette tokens (`status.ts`) and concentric/RGSS indicators.

use rune::{Color, El, TextStyle, el, text};

use antd_primitives::circular_arc::{ArcCap, CircularArcSpec, build_circular_arc};
use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::alpha_over;

use super::{StepItem, StepStatus, StepsVariant};

#[derive(Clone, Copy)]
pub(super) struct StepPalette {
    pub title: Color,
    pub subtitle: Color,
    pub content: Color,
    pub custom_icon: Color,
    pub icon_bg: Color,
    pub icon_border: Color,
    pub icon_text: Color,
    pub icon_active_bg: Color,
    pub icon_active_border: Color,
    pub icon_active_text: Color,
    pub dot_bg: Color,
    pub dot_border: Color,
    pub hover_text: Color,
    pub hover_icon_bg: Color,
    pub hover_icon_border: Color,
    pub hover_icon_text: Color,
}

pub(super) fn resolve_step_palette(
    status: StepStatus,
    is_ellipsis: bool,
    variant: StepsVariant,
    theme: &AntTheme,
) -> StepPalette {
    let custom_icon = match status {
        StepStatus::Wait => theme.color_text_disabled,
        StepStatus::Process | StepStatus::Finish => theme.primary.base,
        StepStatus::Error => theme.error.base,
    };
    let (title, content, hover_text) = match status {
        StepStatus::Wait => (
            theme.color_text_secondary,
            theme.color_text_secondary,
            theme.primary.hover,
        ),
        StepStatus::Process | StepStatus::Finish => (
            theme.color_text,
            theme.color_text_secondary,
            theme.primary.hover,
        ),
        StepStatus::Error => (theme.error.base, theme.error.base, theme.error.hover),
    };
    let title = if is_ellipsis { theme.color_text_secondary } else { title };
    let subtitle = content;

    match variant {
        StepsVariant::Filled => match status {
            StepStatus::Wait => StepPalette {
                title,
                subtitle,
                content,
                custom_icon,
                icon_bg: theme.color_fill_tertiary,
                icon_border: Color::TRANSPARENT,
                icon_text: theme.color_text_secondary,
                icon_active_bg: theme.primary.base,
                icon_active_border: Color::TRANSPARENT,
                icon_active_text: theme.color_text_light_solid,
                dot_bg: theme.color_text_disabled,
                dot_border: Color::TRANSPARENT,
                hover_text,
                hover_icon_bg: theme.primary.bg_hover,
                hover_icon_border: Color::TRANSPARENT,
                hover_icon_text: theme.primary.base,
            },
            StepStatus::Process | StepStatus::Finish => StepPalette {
                title,
                subtitle,
                content,
                custom_icon,
                icon_bg: theme.primary.bg,
                icon_border: Color::TRANSPARENT,
                icon_text: theme.primary.base,
                icon_active_bg: theme.primary.base,
                icon_active_border: Color::TRANSPARENT,
                icon_active_text: theme.color_text_light_solid,
                dot_bg: theme.primary.base,
                dot_border: Color::TRANSPARENT,
                hover_text,
                hover_icon_bg: theme.primary.bg_hover,
                hover_icon_border: Color::TRANSPARENT,
                hover_icon_text: theme.primary.base,
            },
            StepStatus::Error => StepPalette {
                title,
                subtitle,
                content,
                custom_icon,
                icon_bg: theme.error.bg,
                icon_border: Color::TRANSPARENT,
                icon_text: theme.error.base,
                icon_active_bg: theme.error.base,
                icon_active_border: Color::TRANSPARENT,
                icon_active_text: theme.color_text_light_solid,
                dot_bg: theme.error.base,
                dot_border: Color::TRANSPARENT,
                hover_text,
                hover_icon_bg: theme.error.bg_hover,
                hover_icon_border: Color::TRANSPARENT,
                hover_icon_text: theme.error.base,
            },
        },
        StepsVariant::Outlined => match status {
            StepStatus::Wait => StepPalette {
                title,
                subtitle,
                content,
                custom_icon,
                icon_bg: theme.color_bg_container,
                icon_border: theme.color_text_disabled,
                icon_text: theme.color_text_disabled,
                icon_active_bg: theme.color_fill_tertiary,
                icon_active_border: theme.color_text_disabled,
                icon_active_text: theme.color_text_disabled,
                dot_bg: Color::TRANSPARENT,
                dot_border: theme.color_text_disabled,
                hover_text,
                hover_icon_bg: Color::TRANSPARENT,
                hover_icon_border: theme.primary.hover,
                hover_icon_text: theme.primary.hover,
            },
            StepStatus::Process | StepStatus::Finish => StepPalette {
                title,
                subtitle,
                content,
                custom_icon,
                icon_bg: theme.color_bg_container,
                icon_border: theme.primary.base,
                icon_text: theme.primary.base,
                icon_active_bg: theme.primary.bg,
                icon_active_border: theme.primary.base,
                icon_active_text: theme.primary.base,
                dot_bg: Color::TRANSPARENT,
                dot_border: theme.primary.base,
                hover_text,
                hover_icon_bg: Color::TRANSPARENT,
                hover_icon_border: theme.primary.hover,
                hover_icon_text: theme.primary.hover,
            },
            StepStatus::Error => StepPalette {
                title,
                subtitle,
                content,
                custom_icon,
                icon_bg: theme.color_bg_container,
                icon_border: theme.error.base,
                icon_text: theme.error.base,
                icon_active_bg: theme.error.bg,
                icon_active_border: theme.error.base,
                icon_active_text: theme.error.base,
                dot_bg: Color::TRANSPARENT,
                dot_border: theme.error.base,
                hover_text,
                hover_icon_bg: Color::TRANSPARENT,
                hover_icon_border: theme.error.hover,
                hover_icon_text: theme.error.hover,
            },
        },
    }
}

fn rail_progress_colors(
    status: StepStatus,
    next_status: Option<StepStatus>,
    theme: &AntTheme,
) -> (bool, Color) {
    let is_lit = status == StepStatus::Finish || next_status == Some(StepStatus::Error);
    let fill_c = if next_status == Some(StepStatus::Error) {
        theme.error.base
    } else {
        theme.primary.base
    };
    (is_lit, fill_c)
}

pub(super) fn build_nav_ink(steps_key: &str, step_key: &str, horizontal: bool, theme: &AntTheme) -> El {
    let mut ink = el()
        .key(format!("{step_key}/nav-ink"))
        .matched(format!("steps-nav-ink:{steps_key}"))
        .matched_motion(crate::motion::slide_anim(theme))
        .fill(theme.primary.base)
        .inert();
    ink = if horizontal {
        ink.pin(Some(0.0), None, Some(0.0), Some(0.0)).h(2.0)
    } else {
        ink.pin(None, Some(0.0), Some(0.0), Some(0.0)).w(2.0)
    };
    if theme.motion {
        ink = ink.animated_changes();
    }
    ink
}

pub(super) fn build_step_rail_h(
    rail_key: String,
    status: StepStatus,
    next_status: Option<StepStatus>,
    rail_ov: Option<Color>,
    rail_thick: f32,
    visible: bool,
    theme: &AntTheme,
) -> El {
    if !visible {
        return el().key(rail_key).grow(1.0).h(rail_thick).fill(Color::TRANSPARENT);
    }
    if let Some(ov) = rail_ov {
        return el().key(rail_key).grow(1.0).h(rail_thick).fill(ov);
    }
    let (is_lit, fill_c) = rail_progress_colors(status, next_status, theme);
    let mut fill = el()
        .key(format!("{rail_key}/fill"))
        .pin(Some(0.0), Some(0.0), None, Some(0.0))
        .w_frac(if is_lit { 1.0 } else { 0.0 })
        .fill(fill_c)
        .frame_motion(crate::motion::slide_anim(theme))
        .inert();
    if theme.motion {
        fill = fill.animated_changes();
    }
    el().key(rail_key)
        .grow(1.0)
        .h(rail_thick)
        .clip_x()
        .clip_y()
        .fill(theme.color_text_disabled)
        .child(fill)
}

pub(super) fn build_step_rail_v(
    rail_key: String,
    status: StepStatus,
    next_status: Option<StepStatus>,
    rail_ov: Option<Color>,
    rail_thick: f32,
    theme: &AntTheme,
) -> El {
    if let Some(ov) = rail_ov {
        return el().key(rail_key).w(rail_thick).min_h(22.0).grow(1.0).fill(ov);
    }
    let (is_lit, fill_c) = rail_progress_colors(status, next_status, theme);
    let mut fill = el()
        .key(format!("{rail_key}/fill"))
        .pin(Some(0.0), Some(0.0), Some(0.0), None)
        .h_frac(if is_lit { 1.0 } else { 0.0 })
        .fill(fill_c)
        .frame_motion(crate::motion::slide_anim(theme))
        .inert();
    if theme.motion {
        fill = fill.animated_changes();
    }
    el().key(rail_key)
        .w(rail_thick)
        .min_h(22.0)
        .grow(1.0)
        .clip_x()
        .clip_y()
        .fill(theme.color_text_disabled)
        .child(fill)
}

pub(super) fn make_step_label(title: &str, idx: usize) -> String {
    if title.trim().is_empty() {
        format!("Step {}", idx + 1)
    } else {
        title.to_owned()
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_step_indicator(
    wave_key: &str,
    item: &StepItem,
    origin_index: Option<usize>,
    status: StepStatus,
    is_active: bool,
    keep_nav_inactive_style: bool,
    clickable: bool,
    initial: usize,
    small: bool,
    is_dot: bool,
    is_inline: bool,
    icon_sz: f32,
    heading_h: f32,
    percent: Option<f32>,
    icon_radius_pct: Option<f32>,
    pal: &StepPalette,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let icon_glyph_sz = if small { 12.0 } else { 14.0 };
    let num_font = if small { theme.font_sm() } else { theme.font_base() };
    let use_active_icon = is_active && !keep_nav_inactive_style;

    if let Some(ref custom_ic) = item.icon {
        let is_ell = origin_index.is_none();
        let ic_sz = if is_ell {
            if small { 18.0 } else { 24.0 }
        } else if is_dot {
            12.0
        } else if small {
            18.0
        } else {
            24.0
        };
        return el()
            .w(icon_sz)
            .h(icon_sz)
            .center()
            .child(
                AntIcon::new(custom_ic.clone())
                    .size(ic_sz)
                    .color(pal.custom_icon)
                    .spin(item.icon_spin)
                    .build(cx),
            );
    }

    if is_dot {
        let dot_sz: f32 = if is_inline {
            6.0
        } else if use_active_icon {
            10.0
        } else {
            8.0
        };
        let box_d = if is_inline { 6.0 } else { 10.0 };
        let anim = crate::motion::slide_anim(theme);
        let mut dot = if pal.dot_border.a > 0.0 && pal.dot_bg != pal.dot_border {
            let inner_d = (dot_sz - 4.0).max(2.0);
            let inner_fill = alpha_over(pal.dot_bg, theme.color_bg_container);
            let mut inner_dot = el()
                .key(format!("{wave_key}/dot-inner"))
                .w(inner_d)
                .h(inner_d)
                .radius(inner_d * 0.5)
                .fill(inner_fill)
                .frame_motion(anim);
            if theme.motion {
                inner_dot = inner_dot.animated_changes();
            }
            el().key(format!("{wave_key}/dot"))
                .w(dot_sz)
                .h(dot_sz)
                .radius(dot_sz * 0.5)
                .fill(pal.dot_border)
                .center()
                .frame_motion(anim)
                .child(inner_dot)
        } else {
            el().key(format!("{wave_key}/dot"))
                .w(dot_sz)
                .h(dot_sz)
                .radius(dot_sz * 0.5)
                .fill(pal.dot_bg)
                .frame_motion(anim)
        };
        if theme.motion {
            dot = dot.animated_changes();
        }
        return el()
            .w(box_d)
            .h(if is_inline { box_d } else { heading_h })
            .center()
            .child(dot);
    }

    let badge_bg = if use_active_icon {
        pal.icon_active_bg
    } else {
        pal.icon_bg
    };
    let badge_border = if use_active_icon {
        pal.icon_active_border
    } else {
        pal.icon_border
    };
    let badge_fg = if use_active_icon {
        pal.icon_active_text
    } else {
        pal.icon_text
    };

    let num_str = origin_index.map_or(String::new(), |oi| (initial + oi + 1).to_string());
    let inner = match status {
        StepStatus::Finish => {
            let mut ic = AntIcon::new(&crate::icons::CHECK)
                .size(icon_glyph_sz)
                .color(badge_fg);
            if clickable && !use_active_icon {
                ic = ic.group_color(pal.hover_icon_text);
            }
            ic.build(cx)
        }
        StepStatus::Error => {
            let mut ic = AntIcon::new(&crate::icons::CLOSE)
                .size(icon_glyph_sz)
                .color(badge_fg);
            if clickable && !use_active_icon {
                ic = ic.group_color(pal.hover_icon_text);
            }
            ic.build(cx)
        }
        StepStatus::Process | StepStatus::Wait => {
            let mut t = text(num_str).font(TextStyle::new(num_font.size, 400.0).lh(num_font.line_height)).color(badge_fg);
            if clickable && !use_active_icon {
                t = t.group_color(pal.hover_icon_text);
            }
            t
        }
    };

    let icon_rad = icon_sz * icon_radius_pct.unwrap_or(0.5).clamp(0.0, 0.5);
    let wave_overlay = clickable
        .then(|| {
            let wave_c = if status == StepStatus::Error {
                theme.error.base
            } else {
                theme.primary.base
            };
            crate::wave::overlay(cx, wave_key, wave_c, [icon_rad; 4], [1.0; 4])
        })
        .flatten();

    let icon_key = format!("{wave_key}/icon");
    let mut circle = if badge_border.a <= 0.0 || badge_border == badge_bg {
        let mut disk = el()
            .key(icon_key)
            .w(icon_sz)
            .h(icon_sz)
            .radius(icon_rad)
            .fill(badge_bg)
            .center()
            .child(inner);
        if clickable && !use_active_icon && pal.hover_icon_bg.a > 0.0 {
            disk = disk.group_fill(alpha_over(pal.hover_icon_bg, theme.color_bg_container));
        }
        disk
    } else {
        let inner_d = (icon_sz - 2.0).max(4.0);
        let inner_rad = (icon_rad - 1.0).max(0.0);
        let inner_fill = alpha_over(badge_bg, theme.color_bg_container);
        let mut outer = el()
            .key(icon_key)
            .w(icon_sz)
            .h(icon_sz)
            .radius(icon_rad)
            .fill(badge_border)
            .center();
        let mut mid = el()
            .w(inner_d)
            .h(inner_d)
            .radius(inner_rad)
            .fill(inner_fill)
            .center()
            .child(inner);
        if clickable && !use_active_icon {
            if pal.hover_icon_border.a > 0.0 {
                outer = outer.group_fill(pal.hover_icon_border);
            }
            if pal.hover_icon_bg.a > 0.0 {
                mid = mid.group_fill(alpha_over(pal.hover_icon_bg, theme.color_bg_container));
            }
        }
        outer.child(mid)
    };

    if let Some(wave) = wave_overlay {
        circle = circle.child(wave);
    }

    if status == StepStatus::Process
        && let Some(pct) = percent
    {
        let outer_sz = icon_sz + 8.0;
        let arc = build_circular_arc(CircularArcSpec {
            size: outer_sz,
            stroke_width: 2.0,
            start_rad: -std::f32::consts::FRAC_PI_2,
            sweep_rad: std::f32::consts::TAU,
            frac: (pct / 100.0).clamp(0.0, 1.0),
            success_frac: None,
            cap: ArcCap::Round,
            steps: None,
            trail_color: theme.color_split,
            active_color: theme.primary.base,
            success_color: theme.success.base,
            gradient_stops: None,
        })
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
        return el()
            .w(outer_sz)
            .h(outer_sz)
            .center()
            .child(circle)
            .child(arc);
    }

    circle
}
