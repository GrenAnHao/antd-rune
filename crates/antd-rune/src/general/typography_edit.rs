//! Shared inline-edit, placement, semantic parts, and GPU sweep `shimmer` shader helpers for `Typography` (`General`).

use std::rc::Rc;
use std::sync::OnceLock;

use rune::{
    Color, Cursor, El, ElementShader, Key, KeyEvent, KeyHandler, ShaderSpec, ShaderUniforms,
    TextEdit, TextStyle, Tx, el, row, text_input,
};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers};
use crate::theme::AntTheme;
use crate::types::{linear_to_srgb, rgba};

/// Semantic sub-part keys for customizing `Title`, `Text`, `Paragraph`, and `Link`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TypographyPart {
    Root,
    Text,
    EditField,
    EditButton,
    CopyButton,
    ExpandButton,
}

/// Trigger mechanism for inline editable `Typography` (`typography/demo/editable.tsx`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EditTrigger {
    #[default]
    Icon,
    Text,
    Both,
}

/// Placement of inline action icons (`copyable`, `editable`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ActionPlacement {
    #[default]
    End,
    Start,
}

/// Configuration for inline editable `Title` / `Text` / `Paragraph` (`typography/demo/editable.tsx`).
#[derive(Clone)]
pub struct TypographyEditable {
    pub editing: Option<bool>,
    pub trigger_type: EditTrigger,
    pub icon: Option<IconSource>,
    pub enter_icon: Option<Option<IconSource>>,
    pub tooltip: Option<Option<String>>,
    pub max_length: Option<usize>,
    pub text_override: Option<String>,
    pub on_start: Option<rune::TxHandler>,
    pub on_cancel: Option<rune::TxHandler>,
    pub on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, String, &mut Tx)>>,
}

impl Default for TypographyEditable {
    fn default() -> Self {
        Self {
            editing: None,
            trigger_type: EditTrigger::Icon,
            icon: None,
            enter_icon: None,
            tooltip: None,
            max_length: None,
            text_override: None,
            on_start: None,
            on_cancel: None,
            on_change: None,
        }
    }
}

impl TypographyEditable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn editing(mut self, editing: bool) -> Self {
        self.editing = Some(editing);
        self
    }

    pub fn trigger_type(mut self, trigger: EditTrigger) -> Self {
        self.trigger_type = trigger;
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Customizes or suppresses (`None`) the Enter hint icon inside the inline edit field.
    pub fn enter_icon(mut self, icon: Option<IconSource>) -> Self {
        self.enter_icon = Some(icon);
        self
    }

    /// Customizes or hides (`None`) the edit button tooltip.
    pub fn tooltip(mut self, tip: Option<String>) -> Self {
        self.tooltip = Some(tip);
        self
    }

    pub fn max_length(mut self, max: usize) -> Self {
        self.max_length = Some(max);
        self
    }

    /// Overrides the initial editable string (useful when displayed text omits a suffix).
    pub fn text_override(mut self, txt: impl Into<String>) -> Self {
        self.text_override = Some(txt.into());
        self
    }

    pub fn on_start<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_start = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_cancel<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_cancel = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, val, tx| {
            f(s.downcast::<S>(), val, tx)
        }));
        self
    }
}

#[derive(Clone, Default)]
pub(crate) struct TypographyEditState {
    pub(crate) editing: bool,
    pub(crate) draft: TextEdit,
    pub(crate) backup: String,
    pub(crate) committed: Option<String>,
}

const SHIMMER_WGSL: &str = r#"
@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let base = rune_sample_srgb(in.uv);
    if (base.a <= 0.001) {
        return vec4<f32>(0.0);
    }
    let hi = u_rune.params[0u].rgb;
    let spd = max(u_rune.params[0u].w, 0.25);
    let motion_on = u_rune.params[1u].x;
    let phase = select(0.5, fract(u_rune.time / spd), motion_on > 0.5);
    let band_center = mix(-0.35, 1.35, phase);
    let diag = in.uv.x - in.uv.y * 0.14;
    let dist = abs(diag - band_center) / 0.16;
    let sheen = exp(-dist * dist * 2.8);
    let out_rgb = mix(base.rgb, hi, sheen * 0.88 * motion_on);
    return rune_from_srgb(vec4<f32>(out_rgb, base.a));
}
"#;

static SHIMMER_SHADER: OnceLock<ShaderSpec> = OnceLock::new();

pub(crate) fn apply_shimmer_shader(el_node: El, theme: &AntTheme) -> El {
    let hi = if theme.dark {
        rgba(255, 255, 255, 1.0)
    } else {
        rgba(215, 232, 255, 1.0)
    };
    let spec = SHIMMER_SHADER
        .get_or_init(|| ShaderSpec::new(SHIMMER_WGSL))
        .clone();
    let uniforms = ShaderUniforms::new()
        .vec4([
            linear_to_srgb(hi.r),
            linear_to_srgb(hi.g),
            linear_to_srgb(hi.b),
            1.8,
        ])
        .vec4([if theme.motion { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0]);
    el_node.shader(ElementShader::new(spec).uniforms(uniforms).clock(theme.motion))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_editable_display(
    cx: &UiCtx,
    key: &str,
    base_content: &str,
    editable: TypographyEditable,
    style: TextStyle,
    fg: Color,
    parts: &PartModifiers<TypographyPart>,
    wrap_text: impl FnOnce(String) -> El,
) -> (El, Option<El>) {
    let theme = cx.theme();
    let locale = &cx.locale().typography;
    let store = cx.store();
    let scope = cx.scope();

    let st_snap = store
        .get::<TypographyEditState>(scope, key)
        .unwrap_or_default();
    let effective_text = editable
        .text_override
        .clone()
        .or_else(|| {
            if editable.on_change.is_none() {
                st_snap.committed.clone()
            } else {
                None
            }
        })
        .unwrap_or_else(|| base_content.to_owned());
    let is_editing = editable.editing.unwrap_or(st_snap.editing);
    let ctrl_editing = editable.editing.is_some();

    if is_editing {
        let input_key = format!("{key}-edit-input");
        let max_len = editable.max_length;
        let on_change_cb = editable.on_change.clone();
        let on_cancel_cb = editable.on_cancel.clone();
        let st_k = store.clone();
        let sc_k = scope.to_owned();
        let key_k = key.to_owned();
        let controlled_cb = on_change_cb.is_some();
        let return_focus_key = format!("{key}-edit-btn");

        let mut field = text_input(&st_snap.draft, style)
            .key(input_key.clone())
            .label("Edit text")
            .single_line()
            .grow(1.0)
            .min_w(0.0)
            .color(fg)
            .caret(theme.color_text, theme.primary.base.alpha(0.22))
            .focusable(true)
            .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                match &ev.key {
                    Key::Enter => {
                        let mut committed_txt = String::new();
                        st_k.update(&sc_k, &key_k, TypographyEditState::default, |u| {
                            committed_txt = u.draft.text.clone();
                            if !ctrl_editing {
                                u.editing = false;
                            }
                            if !controlled_cb {
                                u.committed = Some(committed_txt.clone());
                            }
                        });
                        if let Some(cb) = &on_change_cb {
                            cb(s.reborrow(), committed_txt, tx);
                        }
                        tx.focus(&return_focus_key, false);
                        true
                    }
                    Key::Escape => {
                        st_k.update(&sc_k, &key_k, TypographyEditState::default, |u| {
                            u.draft = TextEdit::new(u.backup.clone());
                            if !ctrl_editing {
                                u.editing = false;
                            }
                        });
                        if let Some(cb) = &on_cancel_cb {
                            cb.call(s, tx);
                        }
                        tx.focus(&return_focus_key, false);
                        true
                    }
                    Key::Text(ch) => {
                        let mut changed = false;
                        st_k.update(&sc_k, &key_k, TypographyEditState::default, |u| {
                            let cur_len = u.draft.text.chars().count();
                            let add_len = ch.chars().count();
                            if max_len.is_none_or(|m| cur_len + add_len <= m) {
                                u.draft.text.push_str(ch);
                                changed = true;
                            }
                        });
                        changed
                    }
                    Key::Backspace => {
                        let mut changed = false;
                        st_k.update(&sc_k, &key_k, TypographyEditState::default, |u| {
                            changed = u.draft.text.pop().is_some();
                        });
                        changed
                    }
                    _ => false,
                }
            }));
        if let Some(m) = max_len {
            field = field.max_len(m);
        }

        let enter_icon = match editable.enter_icon {
            Some(None) => None,
            Some(Some(ic)) => Some(ic),
            None => Some((&crate::icons::CHECK).into()),
        };
        let mut box_row = row()
            .key(format!("{key}-edit-box"))
            .w_full()
            .min_h(theme.control_height)
            .px(11.0)
            .py(4.0)
            .gap(6.0)
            .center_y()
            .radius(theme.border_radius)
            .fill(theme.color_bg_container)
            .border(1.0, theme.primary.base)
            .focus_ring(2.0, 1.0, theme.primary.bg)
            .child(field);
        if let Some(ei) = enter_icon {
            box_row = box_row.child(
                AntIcon::new(ei)
                    .size(13.0)
                    .color(theme.color_text_tertiary)
                    .build(cx),
            );
        }
        return (parts.apply_part(TypographyPart::EditField, box_row, theme), None);
    }

    let start_st = store.clone();
    let start_sc = scope.to_owned();
    let start_k = key.to_owned();
    let seed_text = effective_text.clone();
    let on_start_cb = editable.on_start.clone();
    let input_focus_key = format!("{key}-edit-input");
    let start_edit_h = rune::TxHandler::from_erased(move |s, tx| {
        start_st.update(&start_sc, &start_k, TypographyEditState::default, |u| {
            u.backup = seed_text.clone();
            u.draft = TextEdit::new(seed_text.clone());
            if !ctrl_editing {
                u.editing = true;
            }
        });
        tx.focus(&input_focus_key, false);
        if let Some(cb) = &on_start_cb {
            cb.call(s, tx);
        }
    });

    let mut content_el = wrap_text(effective_text);
    if matches!(editable.trigger_type, EditTrigger::Text | EditTrigger::Both) {
        content_el = content_el
            .cursor(Cursor::Pointer)
            .on_press(start_edit_h.clone());
    }

    let edit_btn = if matches!(editable.trigger_type, EditTrigger::Icon | EditTrigger::Both) {
        let tip = match editable.tooltip {
            Some(None) => None,
            Some(Some(t)) => Some(t),
            None => Some(locale.edit.clone()),
        };
        let ic = editable
            .icon
            .unwrap_or_else(|| (&crate::icons::EDIT).into());
        let mut btn = el()
            .key(format!("{key}-edit-btn"))
            .role("button")
            .label(tip.clone().unwrap_or_else(|| "Edit".into()))
            .padding(3.0)
            .radius(theme.border_radius_sm)
            .hover_fill(theme.color_fill_secondary)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .on_press(start_edit_h)
            .child(AntIcon::new(ic).size(13.0).color(theme.primary.base).build(cx));
        if let Some(tip_s) = tip {
            btn = btn.help(tip_s);
        }
        Some(parts.apply_part(TypographyPart::EditButton, btn, theme))
    } else {
        None
    };

    (content_el, edit_btn)
}
