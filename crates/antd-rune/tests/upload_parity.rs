//! Headless parity tests for `Upload` (`HeadlessHost`, `for_state`, and `RuneNativeHost`:
//! async OS dialogs, drag-and-drop, clipboard paste, and GPU image thumbnails).
#![forbid(unsafe_code)]

use std::path::PathBuf;

use antd_rune::prelude::*;
use antd_rune::testing::RuneTestHarness;
use antd_rune::testing::assertions::{assert_no_duplicate_keys, assert_no_sticky_mouse_focus};
use antd_rune::testing::drivers::{click_key, key_center, press_hold_release};
use rune::{El, ElementInfo, Key, KeyEvent, Mods, Runtime, col};

#[cfg(feature = "native-host")]
use {antd_rune::RuneNativeHost, rune::{ClipboardContent, ClipboardImage, Env, FileDialogKind}, std::rc::Rc, std::time::{SystemTime, UNIX_EPOCH}};

fn sample_png_bytes() -> Vec<u8> {
    let crc32 = |data: &[u8]| -> u32 {
        data.iter().fold(0xFFFF_FFFFu32, |mut c, &b| {
            c ^= u32::from(b);
            for _ in 0..8 { c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 }; }
            c
        }) ^ 0xFFFF_FFFF
    };
    let chunk = |tag: &[u8; 4], data: &[u8], out: &mut Vec<u8>| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend_from_slice(tag);
        out.extend_from_slice(data);
        out.extend_from_slice(&crc32(&out[start..]).to_be_bytes());
    };
    let raw: [u8; 18] = [0, 22, 119, 255, 255, 82, 196, 26, 255, 0, 250, 173, 20, 255, 255, 77, 79, 255];
    let (s1, s2) = raw.iter().fold((1u32, 0u32), |(a, b), &x| {
        let na = (a + u32::from(x)) % 65521;
        (na, (b + na) % 65521)
    });
    let len = raw.len() as u16;
    let mut zlib = vec![0x78, 0x01, 0x01];
    zlib.extend_from_slice(&len.to_le_bytes());
    zlib.extend_from_slice(&(!len).to_le_bytes());
    zlib.extend_from_slice(&raw);
    zlib.extend_from_slice(&((s2 << 16) | s1).to_be_bytes());
    let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
    chunk(b"IHDR", &[0, 0, 0, 2, 0, 0, 0, 2, 8, 6, 0, 0, 0], &mut out);
    chunk(b"IDAT", &zlib, &mut out);
    chunk(b"IEND", &[], &mut out);
    out
}

fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements().into_iter().find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing live element `{key}`"))
}
fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements().into_iter().any(|e| !e.exiting && e.key.as_deref() == Some(key))
}
fn a11y_joined<S: 'static>(rt: &Runtime<S>) -> String {
    rt.elements().into_iter().filter(|e| !e.exiting).flat_map(|e| e.label.into_iter().chain(e.text)).collect::<Vec<_>>().join(" | ")
}
fn send_key<S: 'static>(rt: &mut Runtime<S>, key: Key, mods: Mods) {
    let ev = KeyEvent { key, mods };
    rt.key(ev.clone());
    let _ = rt.key_up(ev);
    let _ = rt.frame(1.0 / 60.0);
}

#[test]
fn on_remove_preserves_picker_and_manual_upload_lifecycle() {
    #[derive(Default)]
    struct App {
        removed: Vec<String>,
        ctrl_manual: Vec<UploadFile>,
        ctrl_changes: usize,
        started: bool,
    }
    fn view(st: &App, cx: &UiCtx) -> El {
        let up_rm = Upload::new("up-rm", vec![UploadFile { uid: "u0".into(), name: "seed.png".into(), status: UploadStatus::Done }])
            .on_remove(|s: &mut App, uid, _| s.removed.push(uid.to_owned()))
            .build(cx);
        let up_man = Upload::new("up-man", Vec::new()).manual(true).build(cx);
        let up_ctrl = Upload::new("up-ctrl", st.ctrl_manual.clone())
            .manual(true)
            .on_change(|s: &mut App, files, _| { s.ctrl_manual = files.to_vec(); s.ctrl_changes += 1; })
            .on_start_upload(|s: &mut App, _| {
                for f in &mut s.ctrl_manual { f.status = UploadStatus::Done; }
                s.started = true;
            })
            .build(cx);
        col().padding(12.0).gap(12.0).child(up_rm).child(up_man).child(up_ctrl)
    }

    let mut h = RuneTestHarness::new(App::default(), view, (800.0, 680.0));
    click_key(h.runtime_mut(), "up-rm/del-u0");
    assert_eq!(h.state().removed, vec!["u0"]);
    assert!(!a11y_joined(h.runtime()).contains("seed.png"));

    h.host().push_files(["picked.png"]);
    click_key(h.runtime_mut(), "up-rm/btn");
    assert!(a11y_joined(h.runtime()).contains("picked.png"));

    assert!(find_el(h.runtime(), "up-man/start-upload").disabled);
    h.host().push_files(["queued.zip"]);
    click_key(h.runtime_mut(), "up-man/btn");
    assert!(a11y_joined(h.runtime()).contains("queued.zip"));
    assert!(!find_el(h.runtime(), "up-man/start-upload").disabled);
    click_key(h.runtime_mut(), "up-man/start-upload");
    assert!(find_el(h.runtime(), "up-man/start-upload").disabled);

    h.host().push_files(["ctrl.tar"]);
    click_key(h.runtime_mut(), "up-ctrl/btn");
    assert_eq!(h.state().ctrl_changes, 1);
    assert!(matches!(h.state().ctrl_manual[0].status, UploadStatus::Uploading(0)));
    click_key(h.runtime_mut(), "up-ctrl/start-upload");
    assert!(h.state().started);
    assert_eq!(h.state().ctrl_manual[0].status, UploadStatus::Done);
    assert_no_duplicate_keys(h.runtime());
}

#[test]
fn pastable_for_state_drop_and_picture_preview() {
    struct App;
    fn view(_: &App, cx: &UiCtx) -> El {
        let up_paste = Upload::new("up-paste", Vec::new()).pastable(true).build(cx);
        let up_card = Upload::new("up-card", Vec::new()).picture_card().accept(".png").for_state::<App>().build(cx);
        let up_pic = Upload::new("up-pic", vec![UploadFile { uid: "p1".into(), name: "photo.png".into(), status: UploadStatus::Done }])
            .picture().build(cx);
        col().padding(12.0).gap(12.0).child(up_paste).child(up_card).child(up_pic)
    }

    let mut h = RuneTestHarness::new(App, view, (800.0, 720.0));
    h.host().set_clipboard_files([PathBuf::from("clip.png")]);
    click_key(h.runtime_mut(), "up-paste/btn");
    send_key(h.runtime_mut(), Key::Text("v".into()), Mods { ctrl: true, ..Mods::default() });
    assert!(a11y_joined(h.runtime()).contains("clip.png"));

    h.host().clear_clipboard();
    h.host().set_clipboard_image_png(sample_png_bytes());
    send_key(h.runtime_mut(), Key::Text("v".into()), Mods { ctrl: true, ..Mods::default() });
    assert!(a11y_joined(h.runtime()).contains("pasted-image.png"));

    h.host().push_files(["space-pick.png"]);
    h.update_state(|_, tx| tx.focus("up-paste/btn", true));
    let _ = h.step(0.016);
    send_key(h.runtime_mut(), Key::Text(" ".into()), Mods::default());
    assert!(a11y_joined(h.runtime()).contains("space-pick.png"));

    let card_pt = Some(key_center(h.runtime(), "up-card/card-trigger"));
    h.runtime_mut().drag_files(vec![PathBuf::from("bad.txt")], card_pt);
    let _ = h.step(0.016);
    h.runtime_mut().drop_files(vec![PathBuf::from("bad.txt")], card_pt);
    let _ = h.step(0.016);
    assert!(find_el(h.runtime(), "up-card/notice").text.as_deref().unwrap_or("").contains("does not match accepted type"));
    h.runtime_mut().drop_files(vec![PathBuf::from("good.png")], card_pt);
    let _ = h.step(0.016);
    assert!(a11y_joined(h.runtime()).contains("good.png") && !has_key(h.runtime(), "up-card/notice"));

    press_hold_release(h.runtime_mut(), "up-pic/name-p1", 2, 1.0 / 60.0);
    assert!(has_key(h.runtime(), "up-pic/preview-modal"));
    send_key(h.runtime_mut(), Key::Escape, Mods::default());
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!has_key(h.runtime(), "up-pic/preview-modal"));
    assert_no_sticky_mouse_focus(h.runtime());
}

#[cfg(feature = "native-host")]
struct NativeApp { store: WidgetStore, host: Rc<RuneNativeHost<NativeApp>> }

#[cfg(feature = "native-host")]
fn native_temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("antd_rune_{tag}_{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos()));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}
#[cfg(feature = "native-host")]
fn native_ctx(st: &NativeApp, cx: &mut rune::Cx<NativeApp>) -> UiCtx {
    let host: Rc<dyn DesktopHost> = Rc::clone(&st.host) as Rc<dyn DesktopHost>;
    let ui = UiCtx::new(AntTheme::light(), AntLocale::en_us(), st.store.clone(), host);
    antd_rune::configure_cx(cx, ui.theme());
    ui
}

#[cfg(feature = "native-host")]
#[test]
fn native_host_dialogs_cancel_accept_and_directory() {
    fn view(st: &NativeApp, cx: &mut rune::Cx<NativeApp>) -> El {
        let ui = native_ctx(st, cx);
        let body = col().padding(12.0).gap(12.0)
            .child(Upload::new("nat-accept", Vec::new()).accept(".png").max_count(2).build(&ui))
            .child(Upload::new("nat-single", Vec::new()).max_count(1).build(&ui))
            .child(Upload::new("nat-dir", Vec::new()).directory(true).build(&ui));
        AntApp::new(body).build(&ui)
    }
    let tmp = native_temp_dir("dialogs");
    let (png, txt, sub) = (tmp.join("sample.png"), tmp.join("other.txt"), tmp.join("folder"));
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(&png, sample_png_bytes()).unwrap();
    std::fs::write(&txt, b"hello").unwrap();
    std::fs::write(sub.join("a.txt"), b"a").unwrap();
    std::fs::write(sub.join("b.png"), sample_png_bytes()).unwrap();

    let state = NativeApp { store: WidgetStore::new(), host: Rc::new(RuneNativeHost::new()) };
    let mut rt = Runtime::new(state, view, (800.0, 680.0), Env::default());
    let _ = rt.frame(0.0);

    click_key(&mut rt, "nat-accept/btn");
    let (kind, opts) = rt.file_dialog().expect("native file dialog opened");
    assert_eq!(kind, FileDialogKind::Open);
    assert!(rt.file_dialog_multiple() && !opts.filters.is_empty());
    rt.resolve_file_dialog_files(None).unwrap();
    let _ = rt.frame(1.0 / 60.0);
    assert!(!a11y_joined(&rt).contains("sample.png"));

    click_key(&mut rt, "nat-accept/btn");
    rt.resolve_file_dialog_files(Some(vec![png.clone()])).unwrap();
    let _ = (rt.frame(1.0 / 60.0), rt.frame(1.0 / 60.0));
    assert!(a11y_joined(&rt).contains("sample.png"));

    click_key(&mut rt, "nat-single/btn");
    assert!(!rt.file_dialog_multiple());
    rt.resolve_file_dialog(Some(png)).unwrap();
    let _ = rt.frame(1.0 / 60.0);
    click_key(&mut rt, "nat-single/btn");
    rt.resolve_file_dialog(Some(txt)).unwrap();
    let _ = rt.frame(1.0 / 60.0);
    assert!(a11y_joined(&rt).contains("other.txt"));

    click_key(&mut rt, "nat-dir/btn");
    assert_eq!(rt.file_dialog().unwrap().0, FileDialogKind::Folder);
    rt.resolve_file_dialog(Some(sub)).unwrap();
    let _ = rt.frame(1.0 / 60.0);
    assert!(a11y_joined(&rt).contains("a.txt") && a11y_joined(&rt).contains("b.png"));
    let _ = std::fs::remove_dir_all(&tmp);
}

#[cfg(feature = "native-host")]
#[test]
fn native_host_dragger_hover_drop_global_paste_and_png_decode() {
    fn view(st: &NativeApp, cx: &mut rune::Cx<NativeApp>) -> El {
        let ui = native_ctx(st, cx);
        let body = col().padding(12.0).gap(12.0)
            .child(Upload::new("nat-drag", Vec::new()).dragger(true).build(&ui))
            .child(Upload::new("nat-gp", Vec::new()).pastable(true).build(&ui));
        AntApp::new(body).build(&ui)
    }
    let tmp = native_temp_dir("drop_paste");
    let (png, png_bytes) = (tmp.join("hero.png"), sample_png_bytes());
    std::fs::write(&png, &png_bytes).unwrap();
    let state = NativeApp { store: WidgetStore::new(), host: Rc::new(RuneNativeHost::new()) };
    assert!(state.host.load_image_file(&png).is_some() && state.host.load_image_bytes(&png_bytes).is_some());

    let mut rt = Runtime::new(state, view, (800.0, 680.0), Env::default());
    let _ = rt.frame(0.0);
    let theme = AntTheme::light();
    let (dx, dy) = key_center(&rt, "nat-drag/dragger");
    rt.pointer_move(dx, dy);
    let _ = rt.frame(1.0 / 60.0);
    let hov = find_el(&rt, "nat-drag/dragger");
    assert_eq!((hov.fill, hov.effective_fill), (theme.color_fill_alter, Some(theme.color_fill_alter)));
    assert_ne!(hov.fill, theme.primary.bg);

    rt.drag_files(vec![png.clone()], Some((dx, dy)));
    let _ = rt.frame(1.0 / 60.0);
    assert_eq!(find_el(&rt, "nat-drag/dragger").fill, theme.primary.bg);
    rt.drop_files(vec![png], Some((dx, dy)));
    let _ = rt.frame(1.0 / 60.0);
    assert!(a11y_joined(&rt).contains("hero.png") && find_el(&rt, "nat-drag/dragger").fill == theme.color_fill_alter);

    assert!(!rt.has_focus());
    let clip = ClipboardContent::new("").with_image(ClipboardImage::from_png(png_bytes).expect("valid png"));
    rt.paste_content(clip);
    let _ = rt.frame(1.0 / 60.0);
    assert!(a11y_joined(&rt).contains("pasted-image.png"));
    let _ = std::fs::remove_dir_all(&tmp);
}
