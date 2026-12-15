//! BOM-free UTF-8 `--script` JSON builder matching Rune / `antd-gallery` `--script`.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::{Map, Value, json};

const UTF8_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// Fluent builder for Rune / `antd-gallery` `--script` JSON payloads (`{"events": [...]}`).
///
/// Guarantees deterministic timestamps and BOM-free UTF-8 output (`to_json_bytes` /
/// `write_utf8_no_bom`), preventing PowerShell UTF-8 BOM JSON parse failures.
#[derive(Clone, Debug)]
pub struct ScriptBuilder {
    t: f64,
    default_step: f64,
    events: Vec<Value>,
}

impl Default for ScriptBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl ScriptBuilder {
    /// Create a new builder starting at `t = 0.0` with a `0.05s` default inter-event step.
    pub fn new() -> Self {
        Self {
            t: 0.0,
            default_step: 0.05,
            events: Vec::new(),
        }
    }

    /// Create a builder with an explicit default inter-event timestamp increment.
    pub fn with_step(step_secs: f64) -> Self {
        Self {
            t: 0.0,
            default_step: step_secs.max(0.0),
            events: Vec::new(),
        }
    }

    /// Current script cursor time in seconds.
    pub fn time(&self) -> f64 {
        self.t
    }

    /// Advance the timeline cursor by `secs` seconds.
    pub fn wait(&mut self, secs: f64) -> &mut Self {
        if secs > 0.0 {
            self.t = round_ts(self.t + secs);
        }
        self
    }

    /// Jump the timeline cursor forward to `t_secs` (never moving backward).
    pub fn at(&mut self, t_secs: f64) -> &mut Self {
        if t_secs > self.t {
            self.t = round_ts(t_secs);
        }
        self
    }

    /// Click element `key`.
    pub fn click(&mut self, key: &str) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "click",
            "key": key,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Click explicit logical coordinates `(x, y)`.
    pub fn click_xy(&mut self, x: f32, y: f32) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "click",
            "x": x,
            "y": y,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Tap element `key`.
    pub fn tap(&mut self, key: &str) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "tap",
            "key": key,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Press and hold `key` for `hold_secs` before releasing.
    pub fn click_hold(&mut self, key: &str, hold_secs: f64) -> &mut Self {
        let hold = hold_secs.max(0.0);
        let ev = json!({
            "t": self.t,
            "type": "click",
            "key": key,
            "hold": hold,
        });
        self.push_and_advance(ev, hold + self.default_step)
    }

    /// Double-click element `key`.
    pub fn double_click(&mut self, key: &str) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "double-click",
            "key": key,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Triple-click element `key`.
    pub fn triple_click(&mut self, key: &str) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "triple-click",
            "key": key,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Move pointer to the center of `key`.
    pub fn move_to(&mut self, key: &str) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "move",
            "key": key,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Move pointer to explicit coordinates `(x, y)`.
    pub fn move_xy(&mut self, x: f32, y: f32) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "move",
            "x": x,
            "y": y,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Press pointer button down on `key`.
    pub fn down(&mut self, key: &str) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "down",
            "key": key,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Press pointer button down at `(x, y)`.
    pub fn down_xy(&mut self, x: f32, y: f32) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "down",
            "x": x,
            "y": y,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Release pointer button on `key`.
    pub fn up(&mut self, key: &str) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "up",
            "key": key,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Release pointer button at `(x, y)`.
    pub fn up_xy(&mut self, x: f32, y: f32) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "up",
            "x": x,
            "y": y,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Drag `key` by relative `(dx, dy)` over `dur_secs` seconds.
    pub fn drag(&mut self, key: &str, dx: f32, dy: f32, dur_secs: f64) -> &mut Self {
        let dur = dur_secs.max(0.0);
        let ev = json!({
            "t": self.t,
            "type": "drag",
            "key": key,
            "dx": dx,
            "dy": dy,
            "dur": dur,
        });
        self.push_and_advance(ev, dur + self.default_step)
    }

    /// Drag `key` to destination element `to_key` over `dur_secs` seconds.
    pub fn drag_to(&mut self, key: &str, to_key: &str, dur_secs: f64) -> &mut Self {
        let dur = dur_secs.max(0.0);
        let ev = json!({
            "t": self.t,
            "type": "drag",
            "key": key,
            "to": to_key,
            "dur": dur,
        });
        self.push_and_advance(ev, dur + self.default_step)
    }

    /// Type text into the currently focused element, optionally spacing characters by `every_secs`.
    pub fn type_text(&mut self, text: &str, every_secs: Option<f64>) -> &mut Self {
        let mut obj = Map::new();
        obj.insert("t".into(), json!(self.t));
        obj.insert("type".into(), json!("type"));
        obj.insert("text".into(), json!(text));
        let advance = match every_secs {
            Some(every) if every > 0.0 => {
                obj.insert("every".into(), json!(every));
                let count = text.chars().count().saturating_sub(1) as f64;
                count * every + self.default_step
            }
            _ => self.default_step,
        };
        self.push_and_advance(Value::Object(obj), advance)
    }

    /// Press and release a named key (e.g. `"Enter"`, `"Tab"`, `"Escape"`, `"a"`).
    pub fn key(&mut self, name: &str) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "key",
            "name": name,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Press a named key with modifier flags.
    pub fn key_with_mods(
        &mut self,
        name: &str,
        shift: bool,
        ctrl: bool,
        alt: bool,
        cmd: bool,
    ) -> &mut Self {
        let mut obj = Map::new();
        obj.insert("t".into(), json!(self.t));
        obj.insert("type".into(), json!("key"));
        obj.insert("name".into(), json!(name));
        if shift {
            obj.insert("shift".into(), json!(true));
        }
        if ctrl {
            obj.insert("ctrl".into(), json!(true));
        }
        if alt {
            obj.insert("alt".into(), json!(true));
        }
        if cmd {
            obj.insert("cmd".into(), json!(true));
        }
        self.push_and_advance(Value::Object(obj), self.default_step)
    }

    /// Emit a `key-up` event for `name`.
    pub fn key_up(&mut self, name: &str) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "key-up",
            "name": name,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Emit a keyboard shortcut chord (e.g. `"Ctrl+C"`).
    pub fn shortcut(&mut self, chord: &str) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "shortcut",
            "chord": chord,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Emit a mouse wheel delta `(dx, dy)` at `(x, y)`.
    pub fn wheel(&mut self, x: f32, y: f32, dx: f32, dy: f32) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "wheel",
            "x": x,
            "y": y,
            "dx": dx,
            "dy": dy,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Smoothly scroll element `key` by `(dx, dy)` over `dur_secs`.
    pub fn scroll_key(&mut self, key: &str, dx: f32, dy: f32, dur_secs: f64) -> &mut Self {
        let dur = dur_secs.max(0.0);
        let ev = json!({
            "t": self.t,
            "type": "scroll",
            "key": key,
            "dx": dx,
            "dy": dy,
            "dur": dur,
        });
        self.push_and_advance(ev, dur + self.default_step)
    }

    /// Resize the viewport by `(dw, dh)` over `dur_secs`.
    pub fn resize(&mut self, dw: f32, dh: f32, dur_secs: f64) -> &mut Self {
        let dur = dur_secs.max(0.0);
        let ev = json!({
            "t": self.t,
            "type": "resize",
            "dw": dw,
            "dh": dh,
            "dur": dur,
        });
        self.push_and_advance(ev, dur + self.default_step)
    }

    /// Emit a timeline marker (`--snap` / screenshot capture checkpoint).
    pub fn mark(&mut self, name: &str) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "mark",
            "name": name,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Move Rune focus directly onto `key`, optionally showing the keyboard focus ring.
    pub fn focus_key(&mut self, key: &str, ring: bool) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "focus_key": key,
            "ring": ring,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Move pointer outside the window (`pointer-leave`).
    pub fn pointer_leave(&mut self) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "pointer-leave",
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Resolve a pending file dialog with `paths`.
    pub fn file_dialog(&mut self, paths: &[&str]) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "file-dialog",
            "paths": paths,
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Cancel a pending file dialog.
    pub fn file_dialog_cancel(&mut self) -> &mut Self {
        let ev = json!({
            "t": self.t,
            "type": "file-dialog-cancel",
        });
        self.push_and_advance(ev, self.default_step)
    }

    /// Append a custom JSON event object directly.
    pub fn raw_event(&mut self, ev: Value) -> &mut Self {
        self.events.push(ev);
        self
    }

    /// Inspect accumulated JSON events.
    pub fn events(&self) -> &[Value] {
        &self.events
    }

    /// Build the root `{"events": [...]}` `serde_json::Value`.
    pub fn to_json_value(&self) -> Value {
        json!({ "events": self.events })
    }

    /// Serialize to a formatted UTF-8 JSON string guaranteed free of leading BOM.
    pub fn to_json_string(&self) -> String {
        let raw = serde_json::to_string_pretty(&self.to_json_value())
            .expect("ScriptBuilder JSON serialization cannot fail");
        raw.trim_start_matches('\u{FEFF}').to_owned()
    }

    /// Serialize to raw UTF-8 bytes guaranteed free of the UTF-8 BOM (`0xEF 0xBB 0xBF`).
    pub fn to_json_bytes(&self) -> Vec<u8> {
        let bytes = self.to_json_string().into_bytes();
        let trimmed = bytes.strip_prefix(&UTF8_BOM).unwrap_or(&bytes);
        debug_assert!(!trimmed.starts_with(&UTF8_BOM));
        trimmed.to_vec()
    }

    /// Write the script JSON as BOM-free UTF-8 to `path`, creating parent directories if needed.
    #[must_use = "script file write errors must be checked"]
    pub fn write_utf8_no_bom(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(path, self.to_json_bytes())
    }

    fn push_and_advance(&mut self, ev: Value, advance_secs: f64) -> &mut Self {
        self.events.push(ev);
        if advance_secs > 0.0 {
            self.t = round_ts(self.t + advance_secs);
        }
        self
    }
}

fn round_ts(t: f64) -> f64 {
    (t * 1_000_000.0).round() / 1_000_000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_builder_emits_valid_bom_free_json_matching_rune_schema() {
        let mut sb = ScriptBuilder::new();
        sb.click("auto-complete/input")
            .type_text("antd", Some(0.02))
            .wait(0.1)
            .move_to("auto-complete/opt-0")
            .click("auto-complete/opt-0")
            .key("Enter")
            .key_with_mods("Escape", false, true, false, false)
            .focus_key("auto-complete/input", true)
            .drag("splitter/bar", 60.0, 0.0, 0.25)
            .mark("settled");

        let bytes = sb.to_json_bytes();
        assert!(
            !bytes.starts_with(&[0xEF, 0xBB, 0xBF]),
            "Script JSON bytes must never start with UTF-8 BOM"
        );

        let text = std::str::from_utf8(&bytes).expect("valid UTF-8");
        let parsed: Value = serde_json::from_str(text).expect("valid JSON");
        let events = parsed["events"].as_array().expect("root events array");
        assert_eq!(events.len(), 9);

        assert_eq!(events[0]["type"], "click");
        assert_eq!(events[0]["key"], "auto-complete/input");
        assert_eq!(events[1]["type"], "type");
        assert_eq!(events[1]["text"], "antd");
        assert_eq!(events[2]["type"], "move");
        assert_eq!(events[4]["type"], "key");
        assert_eq!(events[4]["name"], "Enter");
        assert_eq!(events[5]["ctrl"], true);
        assert!(events[6].get("type").is_none());
        assert_eq!(events[6]["focus_key"], "auto-complete/input");
        assert_eq!(events[6]["ring"], true);
        assert_eq!(events[7]["type"], "drag");
        assert_eq!(events[7]["dx"], 60.0);
        assert_eq!(events[8]["type"], "mark");
        assert_eq!(events[8]["name"], "settled");

        // Monotonic timestamps across all generated events.
        let mut prev_t = -1.0f64;
        for ev in events {
            let t = ev["t"].as_f64().expect("numeric timestamp t");
            assert!(t >= prev_t, "Timestamps must be monotonic: {prev_t} -> {t}");
            prev_t = t;
        }
    }

    #[test]
    fn write_utf8_no_bom_persists_clean_bytes() {
        let mut sb = ScriptBuilder::new();
        sb.click("btn/ok").wait(0.2).mark("done");

        let dir = std::env::temp_dir().join("antd_rune_script_builder_test");
        let path = dir.join("nested").join("demo.json");
        let _ = fs::remove_dir_all(&dir);

        sb.write_utf8_no_bom(&path).expect("write script json");
        let read_back = fs::read(&path).expect("read back written script");
        assert!(!read_back.starts_with(&[0xEF, 0xBB, 0xBF]));
        assert_eq!(read_back, sb.to_json_bytes());

        let _ = fs::remove_dir_all(&dir);
    }
}
