use super::*;
use crate::types::{rgba, to_hex};

#[test]
fn default_light_and_dark_tokens_match_antd_v6() {
    let light = AntTheme::light();
    assert_eq!(to_hex(light.color_bg_base), "#FFFFFF");
    assert_eq!(to_hex(light.color_bg_container), "#FFFFFF");
    assert_eq!(to_hex(light.color_bg_elevated), "#FFFFFF");
    assert_eq!(to_hex(light.color_bg_layout), "#F5F5F5");
    assert_eq!(light.color_bg_spotlight, rgba(0, 0, 0, 0.85));
    assert_eq!(light.color_bg_mask, rgba(0, 0, 0, 0.45));
    assert_eq!(to_hex(light.color_border), "#D9D9D9");
    assert_eq!(to_hex(light.color_border_secondary), "#F0F0F0");
    assert_eq!(light.color_split, rgba(5, 5, 5, 0.06));
    assert_eq!(light.color_fill, rgba(0, 0, 0, 0.15));
    assert_eq!(light.color_fill_secondary, rgba(0, 0, 0, 0.06));
    assert_eq!(light.color_fill_tertiary, rgba(0, 0, 0, 0.04));
    assert_eq!(light.color_fill_quaternary, rgba(0, 0, 0, 0.02));
    assert_eq!(to_hex(light.color_fill_alter), "#FAFAFA");
    assert_eq!(light.color_text, rgba(0, 0, 0, 0.88));
    assert_eq!(light.color_text_secondary, rgba(0, 0, 0, 0.65));
    assert_eq!(light.color_text_tertiary, rgba(0, 0, 0, 0.45));
    assert_eq!(light.color_text_quaternary, rgba(0, 0, 0, 0.25));
    assert_eq!(to_hex(light.primary.base), "#1677FF");
    assert_eq!(light.control_height, 32.0);
    assert_eq!(
        (light.border_radius_xs, light.border_radius_sm, light.border_radius, light.border_radius_lg),
        (2.0, 4.0, 6.0, 8.0)
    );
    assert_eq!((light.font_size_sm, light.line_height_sm), (12.0, 20.0));
    assert_eq!((light.font_size, light.line_height_base), (14.0, 22.0));
    assert_eq!((light.font_size_lg, light.line_height_lg), (16.0, 24.0));
    assert_eq!(
        (
            light.font_size_heading_1,
            light.font_size_heading_2,
            light.font_size_heading_3,
            light.font_size_heading_4,
            light.font_size_heading_5,
            light.font_weight_strong,
        ),
        (38.0, 30.0, 24.0, 20.0, 16.0, 600.0)
    );
    assert_eq!(light.box_shadow_tertiary.len(), 3);
    assert_eq!(light.box_shadow_secondary.len(), 3);
    assert_eq!(light.box_shadow.len(), 3);
    assert_eq!(light.box_shadow_card.len(), 3);

    let dark = AntTheme::dark();
    assert!(dark.dark);
    assert_eq!(to_hex(dark.color_bg_base), "#000000");
    assert_eq!(to_hex(dark.color_bg_layout), "#000000");
    assert_eq!(to_hex(dark.color_bg_container), "#141414");
    assert_eq!(to_hex(dark.color_bg_elevated), "#1F1F1F");
    assert_eq!(to_hex(dark.color_bg_spotlight), "#424242");
    assert_eq!(to_hex(dark.color_border), "#424242");
    assert_eq!(to_hex(dark.color_border_secondary), "#303030");
    assert_eq!(dark.color_split, rgba(253, 253, 253, 0.12));
    assert_eq!(dark.color_fill, rgba(255, 255, 255, 0.18));
    assert_eq!(dark.color_fill_secondary, rgba(255, 255, 255, 0.12));
    assert_eq!(dark.color_fill_tertiary, rgba(255, 255, 255, 0.08));
    assert_eq!(dark.color_fill_quaternary, rgba(255, 255, 255, 0.04));
    assert_eq!(to_hex(dark.color_fill_alter), "#1D1D1D");
    assert_eq!(dark.color_text, rgba(255, 255, 255, 0.85));
    assert_eq!(dark.color_text_secondary, rgba(255, 255, 255, 0.65));
    assert_eq!(dark.color_text_tertiary, rgba(255, 255, 255, 0.45));
    assert_eq!(dark.color_text_quaternary, rgba(255, 255, 255, 0.25));

    let compact = AntTheme::compact();
    assert!(compact.compact);
    assert_eq!(compact.control_height, 28.0);
    assert_eq!(compact.font_size, 13.0);
}

#[test]
fn config_provider_derives_custom_seed_and_component_tokens() {
    let theme = ConfigProvider::new()
        .primary(hex(0x722ED1))
        .dark(true)
        .compact(true)
        .border_radius(8.0)
        .components(|c| {
            c.table_header_bg = Some(hex(0x262626));
        })
        .resolve();
    assert!(theme.dark && theme.compact);
    assert_eq!(theme.border_radius, 8.0);
    assert_eq!(to_hex(theme.components.table_header_bg), "#262626");
}
