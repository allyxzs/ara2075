
use crate::nucleo::{build, demo_anchors};
pub fn chart_svg() -> String {
    let s = build(&demo_anchors()).unwrap();
    let h = 80 + s.scenarios.len() * 46;
    let mut bars = String::new();
    for (i, (name, _c, m)) in s.scenarios.iter().enumerate() {
        let y = 56 + i * 46;
        bars.push_str(&format!(
            "<text x=\"24\" y=\"{}\" fill=\"#e8eef7\" font-family=\"monospace\" font-size=\"14\">{}</text>\
             <rect x=\"190\" y=\"{}\" width=\"430\" height=\"22\" rx=\"11\" fill=\"#ffffff\" opacity=\".08\"/>\
             <rect x=\"190\" y=\"{}\" width=\"{:.1}\" height=\"22\" rx=\"11\" fill=\"#22d3ee\"/>\
             <text x=\"634\" y=\"{}\" fill=\"#22d3ee\" font-family=\"monospace\" font-size=\"14\">{:.1}</text>",
            y + 17, name, y, y, m / 100.0 * 430.0, y + 17, m));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {h}\">\
        <rect width=\"760\" height=\"{h}\" rx=\"18\" fill=\"#0b0f17\"/>\
        <text x=\"24\" y=\"34\" fill=\"#f5f7fb\" font-family=\"monospace\" font-size=\"17\">ARA 2075 · anchor stability by scenario (0-100)</text>{bars}</svg>\n")
}
