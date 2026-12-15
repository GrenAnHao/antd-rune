//! Shared `Upload` state, `UploadPart` / `UploadShowListConfig` / `UploadProgressConfig`
//! types, filename helpers, gradient progress bar, and interactive preview/crop `Modal` (`Data Entry`).

use std::path::Path;
use std::rc::Rc;

use rune::{Color, El, TxHandler, col, el, row, text};

use crate::context::UiCtx;
use crate::feedback::Modal;
use crate::general::Button;
use crate::icons::AntIcon;
use crate::primitives::IconSource;
use crate::store::WidgetStore;
use crate::types::{ComponentSize, rgba};

/// Semantic sub-parts of [`super::upload::Upload`] customizable via `PartModifiers`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UploadPart {
    Root,
    Trigger,
    Dragger,
    FileList,
    FileItem,
}

/// Semantic sub-parts inside an uploaded file row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UploadFilePart {
    Row,
    Icon,
    Name,
    Extra,
    Progress,
    Actions,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadStatus {
    Uploading(u8),
    Done,
    Error,
}

/// Built-in upload list presentation matching Ant Design `listType`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum UploadListType {
    #[default]
    Text,
    Picture,
    PictureCard,
    PictureCircle,
}

/// One uploaded file item rendered under `Upload`.
#[derive(Clone, Debug)]
pub struct UploadFile {
    pub uid: String,
    pub name: String,
    pub status: UploadStatus,
}

/// Fine-grained customization for upload file list icons and extra content (`showUploadList`).
#[derive(Clone)]
pub struct UploadShowListConfig {
    pub show_preview_icon: bool,
    pub show_remove_icon: bool,
    pub show_download_icon: bool,
    pub preview_icon: Option<IconSource>,
    pub remove_icon: Option<IconSource>,
    pub download_icon: Option<IconSource>,
    pub extra: Option<Rc<dyn Fn(&UploadFile) -> String>>,
}

impl Default for UploadShowListConfig {
    fn default() -> Self {
        Self {
            show_preview_icon: true,
            show_remove_icon: true,
            show_download_icon: false,
            preview_icon: None,
            remove_icon: None,
            download_icon: None,
            extra: None,
        }
    }
}

impl UploadShowListConfig {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn show_preview_icon(mut self, show: bool) -> Self {
        self.show_preview_icon = show;
        self
    }
    pub fn show_remove_icon(mut self, show: bool) -> Self {
        self.show_remove_icon = show;
        self
    }
    pub fn show_download_icon(mut self, show: bool) -> Self {
        self.show_download_icon = show;
        self
    }
    pub fn preview_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.preview_icon = Some(icon.into());
        self
    }
    pub fn remove_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.remove_icon = Some(icon.into());
        self
    }
    pub fn download_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.download_icon = Some(icon.into());
        self
    }
    pub fn extra(mut self, f: impl Fn(&UploadFile) -> String + 'static) -> Self {
        self.extra = Some(Rc::new(f));
        self
    }
}

/// Custom upload progress bar appearance (`upload/demo/customize-progress-bar.tsx`).
#[derive(Clone)]
pub struct UploadProgressConfig {
    pub stroke_color: Option<(Color, Color)>,
    pub stroke_width: f32,
    pub format: Option<Rc<dyn Fn(u8) -> String>>,
}

impl Default for UploadProgressConfig {
    fn default() -> Self {
        Self {
            stroke_color: None,
            stroke_width: 2.0,
            format: None,
        }
    }
}

impl UploadProgressConfig {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn stroke_gradient(mut self, start: Color, end: Color) -> Self {
        self.stroke_color = Some((start, end));
        self
    }
    pub fn stroke_width(mut self, px: f32) -> Self {
        self.stroke_width = px.max(1.0);
        self
    }
    pub fn format(mut self, f: impl Fn(u8) -> String + 'static) -> Self {
        self.format = Some(Rc::new(f));
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct UploadPreviewState {
    pub(crate) uid: String,
    pub(crate) name: String,
    pub(crate) trigger_key: String,
    pub(crate) zoom: f32,
    pub(crate) rotation_deg: f32,
    pub(crate) aspect: String,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct UploadUiState {
    pub(crate) files: Option<Vec<UploadFile>>,
    pub(crate) next_seq: usize,
    pub(crate) notice: Option<String>,
    pub(crate) drag_over: bool,
    pub(crate) preview: Option<UploadPreviewState>,
}

pub(crate) fn path_display_name(path: &Path) -> String {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| path.display().to_string())
}

pub(crate) fn next_unique_uid(next_seq: &mut usize, existing: &[UploadFile]) -> String {
    loop {
        *next_seq += 1;
        let candidate = format!("u-{}", *next_seq);
        if !existing.iter().any(|f| f.uid == candidate) {
            return candidate;
        }
    }
}

pub(crate) fn matches_accept(name: &str, accept: &str) -> bool {
    let trimmed = accept.trim();
    if trimmed.is_empty() {
        return true;
    }
    let lower = name.to_ascii_lowercase();
    trimmed.split(',').any(|token| {
        let tok = token.trim().to_ascii_lowercase();
        if tok.is_empty() || tok == "*/*" {
            return true;
        }
        if tok == "image/*" {
            return lower.ends_with(".png")
                || lower.ends_with(".jpg")
                || lower.ends_with(".jpeg")
                || lower.ends_with(".gif")
                || lower.ends_with(".webp");
        }
        if tok == "image/png" {
            return lower.ends_with(".png");
        }
        if let Some(ext) = tok.strip_prefix('.') {
            return lower.ends_with(&format!(".{ext}"));
        }
        lower.ends_with(&tok)
    })
}

pub(crate) fn build_progress_track(
    pct: u8,
    cfg: Option<&UploadProgressConfig>,
    theme: &crate::theme::AntTheme,
) -> El {
    let frac = (pct.min(100) as f32) / 100.0;
    let h = cfg.map_or(2.0, |c| c.stroke_width);
    let r = (h * 0.5).max(1.0);
    let mut bar = el().w(0.0).grow(frac).h(h).radius(r);
    if let Some((start, end)) = cfg.and_then(|c| c.stroke_color) {
        bar = bar.linear_gradient(90.0, [(0.0, start), (1.0, end)]);
    } else {
        bar = bar.fill(theme.primary.base);
    }
    row()
        .w_full()
        .h(h)
        .radius(r)
        .fill(theme.color_fill_secondary)
        .child(bar)
        .child(el().w(0.0).grow(1.0 - frac).h(h))
}

pub(crate) fn push_preview_modal(
    cx: &UiCtx,
    upload_key: &str,
    crop_mode: bool,
    preview: &UploadPreviewState,
) {
    let theme = cx.theme();
    let store: WidgetStore = cx.store().clone();
    let scope = cx.scope().to_owned();
    let uk = upload_key.to_owned();
    let modal_key = format!("{upload_key}/preview-modal");
    let aspect_w = match preview.aspect.as_str() {
        "4:3" => 240.0,
        "16:9" => 272.0,
        _ => 180.0,
    };
    let aspect_h = match preview.aspect.as_str() {
        "4:3" => 180.0,
        "16:9" => 153.0,
        _ => 180.0,
    };
    let canvas_w = (aspect_w * preview.zoom).clamp(96.0, 340.0);
    let canvas_h = (aspect_h * preview.zoom).clamp(96.0, 260.0);

    let (st1, sc1, uk1) = (store.clone(), scope.clone(), uk.clone());
    let (st2, sc2, uk2) = (store.clone(), scope.clone(), uk.clone());
    let (st3, sc3, uk3) = (store.clone(), scope.clone(), uk.clone());
    let (st4, sc4, uk4) = (store.clone(), scope.clone(), uk.clone());
    let (st5, sc5, uk5) = (store.clone(), scope.clone(), uk.clone());
    let (st_ok, sc_ok, uk_ok) = (store.clone(), scope.clone(), uk.clone());
    let (st_ca, sc_ca, uk_ca) = (store, scope, uk);

    let toolbar = row()
        .gap(8.0)
        .center()
        .child(
            Button::icon_only(&crate::icons::ZOOM_OUT)
                .key(format!("{modal_key}/zoom-out"))
                .size(ComponentSize::Small)
                .on_press_handler(TxHandler::from_erased(move |_, tx| {
                    let _ = st1.update::<UploadUiState>(&sc1, &uk1, UploadUiState::default, |s| {
                        if let Some(p) = &mut s.preview {
                            p.zoom = (p.zoom - 0.15).max(0.5);
                        }
                    });
                    tx.instant();
                }))
                .build(cx),
        )
        .child(
            Button::icon_only(&crate::icons::ZOOM_IN)
                .key(format!("{modal_key}/zoom-in"))
                .size(ComponentSize::Small)
                .on_press_handler(TxHandler::from_erased(move |_, tx| {
                    let _ = st2.update::<UploadUiState>(&sc2, &uk2, UploadUiState::default, |s| {
                        if let Some(p) = &mut s.preview {
                            p.zoom = (p.zoom + 0.15).min(2.0);
                        }
                    });
                    tx.instant();
                }))
                .build(cx),
        )
        .child(
            Button::icon_only(&crate::icons::ROTATE_LEFT)
                .key(format!("{modal_key}/rot-l"))
                .size(ComponentSize::Small)
                .on_press_handler(TxHandler::from_erased(move |_, tx| {
                    let _ = st3.update::<UploadUiState>(&sc3, &uk3, UploadUiState::default, |s| {
                        if let Some(p) = &mut s.preview {
                            p.rotation_deg = (p.rotation_deg - 90.0).rem_euclid(360.0);
                        }
                    });
                    tx.instant();
                }))
                .build(cx),
        )
        .child(
            Button::icon_only(&crate::icons::ROTATE_RIGHT)
                .key(format!("{modal_key}/rot-r"))
                .size(ComponentSize::Small)
                .on_press_handler(TxHandler::from_erased(move |_, tx| {
                    let _ = st4.update::<UploadUiState>(&sc4, &uk4, UploadUiState::default, |s| {
                        if let Some(p) = &mut s.preview {
                            p.rotation_deg = (p.rotation_deg + 90.0).rem_euclid(360.0);
                        }
                    });
                    tx.instant();
                }))
                .build(cx),
        );

    let stage = col()
        .w_full()
        .h(268.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_fill_alter)
        .border(1.0, theme.color_border_secondary)
        .center()
        .child(
            col()
                .w(canvas_w)
                .h(canvas_h)
                .radius(theme.border_radius)
                .fill(theme.primary.bg)
                .border(1.5, theme.primary.base)
                .center()
                .gap(6.0)
                .child(
                    AntIcon::new(&crate::icons::PICTURE)
                        .size(36.0)
                        .color(theme.primary.base)
                        .build(cx),
                )
                .child(
                    text(preview.name.clone())
                        .font(theme.font_strong())
                        .color(theme.color_text)
                        .truncate(),
                )
                .child(
                    text(format!(
                        "{:.0}% · {:.0}°{}",
                        preview.zoom * 100.0,
                        preview.rotation_deg,
                        if crop_mode {
                            format!(" · {}", preview.aspect)
                        } else {
                            String::new()
                        }
                    ))
                    .font(theme.font_sm())
                    .color(theme.color_text_secondary),
                ),
        );

    let mut body = col().w_full().gap(12.0).center().child(stage).child(toolbar);
    if crop_mode {
        let mut aspect_row = row().gap(6.0).center_y();
        for aspect in ["1:1", "4:3", "16:9"] {
            let active = preview.aspect == aspect;
            let (st_a, sc_a, uk_a) = (st5.clone(), sc5.clone(), uk5.clone());
            let mut b = Button::new(aspect)
                .key(format!("{modal_key}/aspect-{aspect}"))
                .size(ComponentSize::Small)
                .on_press_handler(TxHandler::from_erased(move |_, tx| {
                    let _ = st_a.update::<UploadUiState>(&sc_a, &uk_a, UploadUiState::default, |s| {
                        if let Some(p) = &mut s.preview {
                            p.aspect = aspect.to_owned();
                        }
                    });
                    tx.instant();
                }));
            if active {
                b = b.primary();
            }
            aspect_row = aspect_row.child(b.build(cx));
        }
        body = body.child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    text("Crop aspect")
                        .font(theme.font_sm())
                        .color(theme.color_text_secondary),
                )
                .child(aspect_row),
        );
    }

    let title_str = if crop_mode {
        format!("Edit image — {}", preview.name)
    } else {
        preview.name.clone()
    };
    let modal = Modal::new(modal_key, true, title_str, body)
        .width(460.0)
        .keyboard(true)
        .focus_return(preview.trigger_key.clone())
        .hide_footer(!crop_mode)
        .ok_text("Apply Crop")
        .on_ok_handler(TxHandler::from_erased(move |_, tx| {
            let _ = st_ok.update::<UploadUiState>(&sc_ok, &uk_ok, UploadUiState::default, |s| {
                s.preview = None;
            });
            tx.instant();
        }))
        .on_cancel_handler(TxHandler::from_erased(move |_, tx| {
            let _ = st_ca.update::<UploadUiState>(&sc_ca, &uk_ca, UploadUiState::default, |s| {
                s.preview = None;
            });
            tx.instant();
        }))
        .build(cx);
    let _ = rgba(0, 0, 0, 0.0);
    cx.push_modal(modal);
}
