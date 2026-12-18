
use ara2075::grafico::chart_svg;
use ara2075::json::parse_anchors;
use ara2075::nucleo::{build, demo_anchors, stability, summary_json, Anchor};
use ara2075::web::PAGE;
fn anchor(kind: &str, consent: bool) -> Anchor {
    Anchor { name: "X".into(), scenario: "S".into(), layer: "info".into(), anchor: kind.into(),
        light: 80.0, texture: 80.0, occlusion: true, people: kind == "face",
        consent, persistent: false }
}
#[test] fn demo_shape() {
    let s = build(&demo_anchors()).unwrap();
    assert_eq!(s.rows.len(), 8); assert_eq!(s.scenarios.len(), 4); assert!(s.layers >= 4);
}
#[test] fn image_beats_geo() { assert!(stability(&anchor("image", true)) > stability(&anchor("geo", true))); }
#[test] fn light_helps() {
    let mut dark = anchor("plane", true); dark.light = 5.0;
    assert!(stability(&anchor("plane", true)) > stability(&dark));
}
#[test] fn face_without_consent_flagged() {
    let s = build(&[anchor("face", false)]).unwrap();
    assert!(s.recommendations.iter().any(|(c, _)| c == "ask_consent"));
}
#[test] fn face_with_consent_clear() {
    let s = build(&[anchor("face", true)]).unwrap();
    assert_eq!(s.recommendations[0].0, "all_clear");
}
#[test] fn empty_rejected() { assert!(build(&[]).is_err()); }
#[test] fn parse_example() {
    let raw = std::fs::read_to_string("exemplo/cenas.json").unwrap();
    let a = parse_anchors(&raw).unwrap();
    assert_eq!(a.len(), 8);
    assert_eq!(build(&a).unwrap().mean_stability, build(&demo_anchors()).unwrap().mean_stability);
}
#[test] fn json_and_chart() {
    let s = build(&demo_anchors()).unwrap();
    let j = summary_json(&s);
    assert!(j.contains("\"mean_stability\"")); assert!(j.contains("Face filter ad"));
    assert_eq!(chart_svg(), chart_svg()); assert!(chart_svg().contains("#22d3ee"));
}
#[test] fn i18n_parity() {
    let start = PAGE.find("<script id=\"i18n\"").unwrap();
    let json = &PAGE[start..PAGE[start..].find("</script>").unwrap() + start];
    // each language block must carry the same number of keys
    let count = |lang: &str| {
        let i = json.find(&format!("\"{}\":", lang)).unwrap();
        let rest = &json[i..];
        let end = rest.find("},").unwrap_or(rest.len());
        rest[..end].matches("\":").count()
    };
    assert_eq!(count("en"), count("pt")); assert_eq!(count("en"), count("es"));
    for l in ["en", "pt", "es"] { assert!(PAGE.contains(&format!("data-l=\"{}\"", l))); }
    assert!(PAGE.contains("localStorage"));
}
#[test] fn readmes_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] { assert!(txt.contains(other), "{f} missing {other}"); }
    }
}
