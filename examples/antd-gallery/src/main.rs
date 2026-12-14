#![forbid(unsafe_code)]

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn main() {
    if std::env::args().any(|a| a == "--list-demos") {
        let demos = antd_gallery::collect_all_demos();
        println!("[");
        for (i, (slug, id, title)) in demos.iter().enumerate() {
            let comma = if i + 1 < demos.len() { "," } else { "" };
            println!(
                "  {{\"slug\": {}, \"id\": {}, \"title\": {}}}{comma}",
                json_escape(slug),
                json_escape(id),
                json_escape(title)
            );
        }
        println!("]");
        return;
    }
    antd_gallery::build_app().run();
}
