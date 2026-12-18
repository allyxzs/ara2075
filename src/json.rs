
//! Minimal JSON helpers (no external crates).
use crate::nucleo::Anchor;
pub fn escape(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}
fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' { end = j + c.len_utf8(); } else { break; }
    }
    rest[..end].parse().ok()
}
fn field_bool(obj: &str, key: &str) -> bool {
    let pat = format!("\"{}\"", key);
    if let Some(i) = obj.find(&pat) {
        let rest = obj[i + pat.len()..].trim_start().strip_prefix(':').unwrap_or("").trim_start();
        return rest.starts_with("true");
    }
    false
}
/// Parse {"anchors":[{...}, ...]} (also accepts a bare array).
pub fn parse_anchors(input: &str) -> Result<Vec<Anchor>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => { if depth == 1 { start = Some(i); } depth += 1; }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name") {
                            out.push(Anchor {
                                name,
                                scenario: field_str(obj, "scenario").unwrap_or_else(|| "Scenario".into()),
                                layer: field_str(obj, "layer").unwrap_or_else(|| "info".into()),
                                anchor: field_str(obj, "anchor").unwrap_or_else(|| "plane".into()),
                                light: field_num(obj, "light").unwrap_or(60.0),
                                texture: field_num(obj, "texture").unwrap_or(60.0),
                                occlusion: field_bool(obj, "occlusion"),
                                people: field_bool(obj, "people"),
                                consent: field_bool(obj, "consent"),
                                persistent: field_bool(obj, "persistent"),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() { return Err("no anchors found".into()); }
    Ok(out)
}
