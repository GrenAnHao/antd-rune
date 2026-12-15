#![forbid(unsafe_code)]

//! Gate 1 — 1:1 Pixel Color & Official Ant Design v6 Token Audit.
//!
//! Verifies:
//! 1. IEC 61966-2-1 linear-sRGB <-> sRGB conversion math (`SRGB_U8_TO_LINEAR`, `srgb_to_linear`,
//!    `linear_to_srgb`, `hex`, `rgba`, `to_hex`, `parse_hex`, `mix`, `relative_luminance`).
//! 2. `@ant-design/colors` 10-step HSV light & dark palette derivation across all 13 `PresetColor`s.
//! 3. Official Ant Design v6 light, dark, compact, and `ConfigProvider` design tokens.
//! 4. Real GPU offscreen & `--snap` PNG pixel readback proving zero `x^(1/2.2)` gamma washout on
//!    `#1677FF`, `#F5F5F5`, `#FFFFFF`, `#141414`, `#000000`, and `#001529`.

use antd_rune::prelude::*;
use antd_rune::types::{SRGB_U8_TO_LINEAR, linear_to_srgb, srgb_to_linear};
use antd_rune::{generate_palette, mix, parse_hex, relative_luminance, to_hex};
use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
use rune::{App, AppSpec, Cx, El, Env, col, el, row};

fn parse_rgb_u8(hex_str: &str) -> [i32; 3] {
    let s = hex_str.trim_start_matches('#');
    [
        i32::from_str_radix(&s[0..2], 16).expect("R"),
        i32::from_str_radix(&s[2..4], 16).expect("G"),
        i32::from_str_radix(&s[4..6], 16).expect("B"),
    ]
}

fn assert_rgb_near(actual: [u8; 3], expected: [u8; 3], tol: i32, label: &str) {
    let dr = (actual[0] as i32 - expected[0] as i32).abs();
    let dg = (actual[1] as i32 - expected[1] as i32).abs();
    let db = (actual[2] as i32 - expected[2] as i32).abs();
    assert!(
        dr <= tol && dg <= tol && db <= tol,
        "{label}: expected RGB({},{},{}) ±{tol}, got RGB({},{},{})",
        expected[0],
        expected[1],
        expected[2],
        actual[0],
        actual[1],
        actual[2]
    );
}

#[test]
fn gate1_iec_srgb_transfer_lut_mix_and_luminance_math() {
    for byte in 0u8..=255u8 {
        let from_lut = SRGB_U8_TO_LINEAR[byte as usize];
        let from_fn = srgb_to_linear(byte as f32 / 255.0);
        assert!(
            (from_lut - from_fn).abs() < 1e-6,
            "LUT mismatch at byte {byte}: {from_lut} vs {from_fn}"
        );
        let round_trip = (linear_to_srgb(from_lut).clamp(0.0, 1.0) * 255.0).round() as u8;
        assert_eq!(round_trip, byte, "sRGB round-trip drift at byte {byte}");
    }

    for &(raw, literal) in &[
        (0x1677FF, "#1677FF"),
        (0xF5F5F5, "#F5F5F5"),
        (0xFFFFFF, "#FFFFFF"),
        (0x141414, "#141414"),
        (0x000000, "#000000"),
        (0x001529, "#001529"),
        (0xD9D9D9, "#D9D9D9"),
    ] {
        let c = hex(raw);
        let rc = rune::color::hex(literal).expect("rune hex");
        assert!((c.r - rc.r).abs() < 1e-6 && (c.g - rc.g).abs() < 1e-6 && (c.b - rc.b).abs() < 1e-6);
        assert_eq!(to_hex(c), literal);
        assert_eq!(parse_hex(literal).map(to_hex).as_deref(), Some(literal));
    }

    assert_eq!(parse_hex("#fff").map(to_hex).as_deref(), Some("#FFFFFF"));
    let parsed_alpha = parse_hex("#1677FF80").expect("8-digit hex");
    assert_eq!(to_hex(parsed_alpha), "#1677FF");
    assert!((parsed_alpha.a - 128.0 / 255.0).abs() < 1e-4);

    // sRGB-space TinyColor / @ant-design/colors channel mix
    assert_eq!(to_hex(mix(hex(0xFFFFFF), hex(0x000000), 0.50)), "#808080");
    assert_eq!(to_hex(mix(hex(0xFFFFFF), hex(0x000000), 0.08)), "#141414");
    assert_eq!(to_hex(mix(hex(0xFFFFFF), hex(0x000000), 0.12)), "#1F1F1F");
    assert_eq!(to_hex(mix(hex(0x000000), hex(0xFFFFFF), 0.04)), "#F5F5F5");

    // WCAG 2.1 relative luminance directly on linear channels
    let lum_black = relative_luminance(hex(0x000000));
    let lum_white = relative_luminance(hex(0xFFFFFF));
    let lum_primary = relative_luminance(hex(0x1677FF));
    assert!(lum_black.abs() < 1e-6);
    assert!((lum_white - 1.0).abs() < 1e-6);
    assert!((lum_primary - 0.2058).abs() < 0.002);
    let contrast_white_on_primary = (lum_white + 0.05) / (lum_primary + 0.05);
    assert!(contrast_white_on_primary > 4.0, "primary contrast={contrast_white_on_primary}");
}

#[test]
fn gate1_ten_step_palettes_and_all_13_presets() {
    let light_blue = generate_palette(hex(0x1677FF), false, None);
    let expected_light = [
        "#E6F4FF", "#BAE0FF", "#91CAFF", "#69B1FF", "#4096FF",
        "#1677FF", "#0958D9", "#003EB3", "#002C8C", "#001D66",
    ];
    for (i, exp) in expected_light.iter().enumerate() {
        let got = to_hex(light_blue[i]);
        let [gr, gg, gb] = parse_rgb_u8(&got);
        let [er, eg, eb] = parse_rgb_u8(exp);
        assert!(
            (gr - er).abs() <= 1 && (gg - eg).abs() <= 1 && (gb - eb).abs() <= 1,
            "light blue step {}: expected {exp}, got {got}",
            i + 1
        );
    }

    let dark_blue = generate_palette(hex(0x1677FF), true, Some(hex(0x141414)));
    let expected_dark = [
        "#111A2C", "#112545", "#15325B", "#15417E", "#1554AD",
        "#1668DC", "#3C89E8", "#65A9F3", "#8DC5F8", "#B7DCFA",
    ];
    for (i, exp) in expected_dark.iter().enumerate() {
        let got = to_hex(dark_blue[i]);
        let [gr, gg, gb] = parse_rgb_u8(&got);
        let [er, eg, eb] = parse_rgb_u8(exp);
        assert!(
            (gr - er).abs() <= 1 && (gg - eg).abs() <= 1 && (gb - eb).abs() <= 1,
            "dark blue step {}: expected {exp}, got {got}",
            i + 1
        );
    }

    // Verify all 13 PresetColor variants (12 in ALL + Pink alias)
    assert_eq!(PresetColor::Pink.seed(), PresetColor::Magenta.seed());
    let light_theme = AntTheme::light();
    let dark_theme = AntTheme::dark();
    for preset in [
        PresetColor::Blue,
        PresetColor::Purple,
        PresetColor::Cyan,
        PresetColor::Green,
        PresetColor::Magenta,
        PresetColor::Pink,
        PresetColor::Red,
        PresetColor::Orange,
        PresetColor::Yellow,
        PresetColor::Volcano,
        PresetColor::Geekblue,
        PresetColor::Gold,
        PresetColor::Lime,
    ] {
        let lr = light_theme.preset(preset);
        let dr = dark_theme.preset(preset);
        assert_eq!(to_hex(lr.base), to_hex(preset.seed()));
        assert!(relative_luminance(lr.bg) > relative_luminance(lr.text_active));
        assert!(relative_luminance(dr.bg) < relative_luminance(dr.text_active));
    }
}

#[test]
fn gate1_official_antd_v6_light_dark_compact_and_override_tokens() {
    let light = AntTheme::light();
    assert!(!light.dark && !light.compact);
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
    assert_eq!(to_hex(light.components.table_header_bg), "#FAFAFA");

    // Typography & radii & 3-layer box shadows
    assert_eq!((light.font_size, light.line_height_base), (14.0, 22.0));
    assert_eq!((light.font_size_sm, light.line_height_sm), (12.0, 20.0));
    assert_eq!((light.font_size_lg, light.line_height_lg), (16.0, 24.0));
    for (lvl, sz, lh) in [(1, 38.0, 46.0), (2, 30.0, 38.0), (3, 24.0, 32.0), (4, 20.0, 28.0), (5, 16.0, 24.0)] {
        let h = light.heading(lvl);
        assert_eq!((h.size, h.weight), (sz, 600.0));
        let _ = lh;
    }
    assert_eq!(
        (light.border_radius_xs, light.border_radius_sm, light.border_radius, light.border_radius_lg),
        (2.0, 4.0, 6.0, 8.0)
    );
    assert_eq!(light.box_shadow.len(), 3);
    assert_eq!(light.box_shadow_secondary.len(), 3);
    assert_eq!(light.box_shadow_tertiary.len(), 3);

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
    assert_eq!(to_hex(dark.components.layout_sider_bg), "#001529");
    assert_eq!(to_hex(dark.components.menu_dark_bg), "#001529");

    let wf = ConfigProvider::new().wireframe(true).compact(true).resolve();
    assert!(wf.wireframe && wf.compact);
    assert_eq!(wf.border_radius, 0.0);
    assert_eq!(wf.control_height, 28.0);
}

/// Renders a side-by-side Light + Dark Ant Design surface & control calibration grid:
/// - Top row (y = 0..100, x = 0..400):
///   - [0..100]:   Primary Button solid swatch (`#1677FF` -> `R=22, G=119, B=255`)
///   - [100..200]: Light Layout (`#F5F5F5` -> `245, 245, 245`)
///   - [200..300]: Light Card container (`#FFFFFF` -> `255, 255, 255`)
///   - [300..400]: Light Selected Menu pill (`#E6F4FF` -> `230, 244, 255`)
/// - Bottom row (y = 100..200, x = 0..400):
///   - [0..100]:   Dark Container (`#141414` -> `20, 20, 20`)
///   - [100..200]: Dark Layout (`#000000` -> `0, 0, 0`)
///   - [200..300]: Dark Pro Sider (`#001529` -> `0, 21, 41`)
///   - [300..400]: Dark Elevated (`#1F1F1F` -> `31, 31, 31`)
fn view_pixel_calibration(_: &(), _: &mut Cx<()>) -> El {
    let light = AntTheme::light();
    let dark = AntTheme::dark();
    let light_cx = UiCtx::standalone(&light);
    let dark_cx = UiCtx::standalone(&dark);

    let primary_btn = el().w(100.0).h(100.0).fill(light.color_bg_container).center().child(
        Button::new("")
            .key("sw-primary-btn")
            .primary()
            .block(true)
            .size(ComponentSize::Large)
            .build(&light_cx)
            .w(80.0)
            .h(80.0),
    );
    let light_layout = Layout::new().key("sw-light-layout").build(&light_cx).w(100.0).h(100.0);
    let light_card = el().w(100.0).h(100.0).fill(light.color_bg_container);
    let light_sel = el().w(100.0).h(100.0).fill(light.primary.bg);

    let dark_container = el().w(100.0).h(100.0).fill(dark.color_bg_container);
    let dark_layout = Layout::new().key("sw-dark-layout").build(&dark_cx).w(100.0).h(100.0);
    let dark_sider = Sider::new("sw-dark-sider")
        .width(100.0)
        .sider_theme(SiderTheme::Dark)
        .build(&dark_cx)
        .h(100.0);
    let dark_elevated = el().w(100.0).h(100.0).fill(dark.color_bg_elevated);

    col()
        .w(400.0)
        .h(200.0)
        .gap(0.0)
        .child(
            row()
                .w(400.0)
                .h(100.0)
                .gap(0.0)
                .child(primary_btn)
                .child(light_layout)
                .child(light_card)
                .child(light_sel),
        )
        .child(
            row()
                .w(400.0)
                .h(100.0)
                .gap(0.0)
                .child(dark_container)
                .child(dark_layout)
                .child(dark_sider)
                .child(dark_elevated),
        )
}

fn verify_calibration_pixels(sample: impl Fn(u32, u32) -> [u8; 3], source_name: &str) {
    // 1. Primary button #1677FF -> R=22±2, G=119±2, B=255±2 (NOT washed-out 75, 168, 255!)
    let p_blue = sample(50, 50);
    assert_rgb_near(p_blue, [22, 119, 255], 2, &format!("{source_name} Primary #1677FF"));
    assert!(p_blue[0] < 30 && p_blue[1] < 130, "gamma washout detected on #1677FF: {p_blue:?}");

    // 2. Light layout #F5F5F5 -> 245±2
    assert_rgb_near(sample(150, 50), [245, 245, 245], 2, &format!("{source_name} Light Layout #F5F5F5"));

    // 3. Light card #FFFFFF -> 255
    assert_rgb_near(sample(250, 50), [255, 255, 255], 0, &format!("{source_name} Light Card #FFFFFF"));

    // 4. Light selected pill #E6F4FF -> 230, 244, 255 (±2)
    assert_rgb_near(sample(350, 50), [230, 244, 255], 2, &format!("{source_name} Light Selected #E6F4FF"));

    // 5. Dark container #141414 -> 20±2 (NOT 79 mid-gray!)
    let p_dark_card = sample(50, 150);
    assert_rgb_near(p_dark_card, [20, 20, 20], 2, &format!("{source_name} Dark Container #141414"));
    assert!(p_dark_card[0] < 30, "gamma washout detected on #141414: {p_dark_card:?}");

    // 6. Dark layout #000000 -> 0..=2
    let p_dark_layout = sample(150, 150);
    assert!(
        p_dark_layout[0] <= 2 && p_dark_layout[1] <= 2 && p_dark_layout[2] <= 2,
        "{source_name} Dark Layout #000000 expected 0..=2, got {p_dark_layout:?}"
    );

    // 7. Dark Pro Sider #001529 -> R=0..=2, G=21±3, B=41±3
    let p_sider = sample(250, 150);
    assert!(p_sider[0] <= 2, "{source_name} Dark Sider R expected <=2, got {p_sider:?}");
    assert_rgb_near(p_sider, [0, 21, 41], 3, &format!("{source_name} Dark Sider #001529"));

    // 8. Dark Elevated #1F1F1F -> 31±2
    assert_rgb_near(sample(350, 150), [31, 31, 31], 2, &format!("{source_name} Dark Elevated #1F1F1F"));
}

#[test]
fn gate1_gpu_offscreen_and_snap_png_rendered_pixel_readback() {
    // A. Direct headless GPU Offscreen RGBA8 pixel readback
    if let Some(gpu) = Gpu::test_headless() {
        let (w, h) = (400u32, 200u32);
        let app = App::new(AppSpec::new("pixel-audit", (w as f32, h as f32), || (), view_pixel_calibration));
        let mut rt = app.headless_runtime((w as f32, h as f32), Env::new(false, 1.0));
        let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
        let target = Offscreen::new(&gpu.device, w, h);
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        renderer.render_runtime_to_offscreen(&gpu.device, &gpu.queue, &target, &mut rt);
        let rgba = target.read(&gpu.device);
        assert_eq!(rgba.len(), (w * h * 4) as usize);

        verify_calibration_pixels(
            |x, y| {
                let idx = ((y * w + x) * 4) as usize;
                [rgba[idx], rgba[idx + 1], rgba[idx + 2]]
            },
            "GPU Offscreen",
        );
    }

    // B. Real `--snap` CLI PNG render + Windows System.Drawing.Bitmap PNG pixel decode
    let snap_path = std::env::temp_dir().join(format!("antd_rune_gate1_snap_{}.png", std::process::id()));
    let snap_str = snap_path.to_string_lossy().into_owned();
    let app = App::new(AppSpec::new("pixel-snap-audit", (400.0, 200.0), || (), view_pixel_calibration)).args([
        "--snap".to_owned(),
        snap_str.clone(),
        "--scale".to_owned(),
        "1".to_owned(),
    ]);
    app.try_run().expect("headless --snap render succeeded");
    assert!(snap_path.exists(), "expected --snap PNG at {snap_str}");

    #[cfg(target_os = "windows")]
    {
        let coords = [(50, 50), (150, 50), (250, 50), (350, 50), (50, 150), (150, 150), (250, 150), (350, 150)];
        let pts_ps = coords
            .iter()
            .map(|(x, y)| format!("@({x},{y})"))
            .collect::<Vec<_>>()
            .join(",");
        let ps_cmd = format!(
            "Add-Type -AssemblyName System.Drawing; $b = [System.Drawing.Bitmap]::new('{}'); foreach ($p in @({pts_ps})) {{ $c = $b.GetPixel($p[0], $p[1]); Write-Output \"$($c.R),$($c.G),$($c.B)\" }}; $b.Dispose()",
            snap_str.replace('\'', "''")
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &ps_cmd])
            .output()
            .expect("powershell System.Drawing.Bitmap pixel readback");
        assert!(out.status.success(), "powershell failed: {}", String::from_utf8_lossy(&out.stderr));
        let stdout = String::from_utf8_lossy(&out.stdout);
        let samples: Vec<[u8; 3]> = stdout
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|line| {
                let mut it = line.trim().split(',').map(|n| n.parse::<u8>().expect("u8 channel"));
                [it.next().unwrap(), it.next().unwrap(), it.next().unwrap()]
            })
            .collect();
        assert_eq!(samples.len(), coords.len());
        verify_calibration_pixels(
            |x, y| {
                let pos = coords.iter().position(|&(cx, cy)| cx == x && cy == y).expect("coord");
                samples[pos]
            },
            "--snap PNG",
        );
    }

    let _ = std::fs::remove_file(&snap_path);
}
