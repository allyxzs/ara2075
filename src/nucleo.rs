
//! AR world builder core: layers, anchors and everyday scenarios.
//! Stability model (transparent): base by anchor type, plus light and
//! texture, plus occlusion bonus; face/body anchors without consent and
//! cluttered scenarios are flagged. Scores 0..100.
#[derive(Clone, Debug)]
pub struct Anchor {
    pub name: String, pub scenario: String, pub layer: String, pub anchor: String,
    pub light: f64, pub texture: f64, pub occlusion: bool,
    pub people: bool, pub consent: bool, pub persistent: bool,
}
#[derive(Clone, Debug)]
pub struct Row { pub a: Anchor, pub stability: f64, pub flags: Vec<String> }
#[derive(Clone, Debug)]
pub struct Summary {
    pub rows: Vec<Row>, pub mean_stability: f64, pub scenarios: Vec<(String, usize, f64)>,
    pub layers: usize, pub battery_min: f64, pub recommendations: Vec<(String, String)>,
}
pub fn anchor_base(kind: &str) -> f64 {
    match kind { "image" => 78.0, "object" => 72.0, "plane" => 66.0,
        "geo" => 58.0, "face" => 70.0, "body" => 64.0, _ => 55.0 }
}
pub fn stability(a: &Anchor) -> f64 {
    let mut s = anchor_base(&a.anchor) * 0.55 + a.light.clamp(0.0,100.0) * 0.22
        + a.texture.clamp(0.0,100.0) * 0.18;
    if a.occlusion { s += 6.0; }
    if a.persistent && a.anchor == "geo" { s -= 4.0; } // GPS drift on persistent geo anchors
    (s.clamp(0.0, 100.0) * 10.0).round() / 10.0
}
pub fn build(anchors: &[Anchor]) -> Result<Summary, String> {
    if anchors.is_empty() { return Err("anchors must be a non-empty list".into()); }
    let mut rows = Vec::new();
    for a in anchors {
        if a.name.is_empty() || a.scenario.is_empty() { return Err("each anchor needs name and scenario".into()); }
        let mut flags = Vec::new();
        if (a.anchor == "face" || a.anchor == "body") && !a.consent { flags.push("consent".into()); }
        if a.people && a.persistent && !a.consent { flags.push("people_persistent".into()); }
        if stability(a) < 55.0 { flags.push("unstable".into()); }
        if !a.occlusion && a.layer == "safety" { flags.push("occlusion_safety".into()); }
        rows.push(Row { a: a.clone(), stability: stability(a), flags });
    }
    let mean = (rows.iter().map(|r| r.stability).sum::<f64>() / rows.len() as f64 * 10.0).round() / 10.0;
    let mut names: Vec<String> = Vec::new();
    for r in &rows { if !names.contains(&r.a.scenario) { names.push(r.a.scenario.clone()); } }
    names.sort();
    let scenarios: Vec<(String, usize, f64)> = names.iter().map(|sc| {
        let v: Vec<&Row> = rows.iter().filter(|r| &r.a.scenario == sc).collect();
        let m = (v.iter().map(|r| r.stability).sum::<f64>() / v.len() as f64 * 10.0).round() / 10.0;
        (sc.clone(), v.len(), m)
    }).collect();
    let mut layer_names: Vec<String> = Vec::new();
    for r in &rows { if !layer_names.contains(&r.a.layer) { layer_names.push(r.a.layer.clone()); } }
    // Rough battery estimate: base 240 min, each active anchor/layer costs.
    let battery = (240.0 - rows.len() as f64 * 9.0 - layer_names.len() as f64 * 12.0).max(30.0);
    let mut recs: Vec<(String, String)> = Vec::new();
    for r in &rows {
        for f in &r.flags {
            let code = match f.as_str() {
                "consent" => "ask_consent", "people_persistent" => "no_persist_people",
                "unstable" => "improve_anchor", _ => "enable_occlusion",
            };
            recs.push((code.into(), r.a.name.clone()));
        }
    }
    for (sc, count, _) in &scenarios {
        if *count > 4 { recs.push(("reduce_clutter".into(), sc.clone())); }
    }
    if recs.is_empty() { recs.push(("all_clear".into(), "".into())); }
    Ok(Summary { rows, mean_stability: mean, scenarios, layers: layer_names.len(),
        battery_min: battery, recommendations: recs })
}
pub fn demo_anchors() -> Vec<Anchor> {
    let mk = |name:&str,sc:&str,layer:&str,anchor:&str,light:f64,texture:f64,occ:bool,people:bool,consent:bool,pers:bool| Anchor {
        name:name.into(), scenario:sc.into(), layer:layer.into(), anchor:anchor.into(),
        light, texture, occlusion:occ, people, consent, persistent:pers };
    vec![
        mk("Bus stop sign","Commute","transit","geo",70.0,60.0,true,true,true,true),
        mk("Cafe menu board","Commute","food","image",85.0,90.0,false,false,true,false),
        mk("Crossing warning","Commute","safety","plane",55.0,40.0,true,true,false,false),
        mk("Museum plaque","Culture","history","image",80.0,95.0,true,false,true,true),
        mk("Statue overlay","Culture","history","object",65.0,75.0,true,true,true,true),
        mk("Face filter ad","Shopping","ads","face",90.0,50.0,false,true,false,true),
        mk("Shop window price","Shopping","ads","plane",75.0,65.0,false,false,true,false),
        mk("Park tree label","Park","nature","geo",60.0,35.0,false,false,true,true),
    ]
}
pub fn summary_json(s: &Summary) -> String {
    let esc = crate::json::escape;
    let anchors: Vec<String> = s.rows.iter().map(|r| format!(
        "{{\"name\":\"{}\",\"scenario\":\"{}\",\"layer\":\"{}\",\"anchor\":\"{}\",\"light\":{},\"texture\":{},\"occlusion\":{},\"people\":{},\"consent\":{},\"persistent\":{},\"stability\":{},\"flags\":[{}]}}",
        esc(&r.a.name), esc(&r.a.scenario), esc(&r.a.layer), esc(&r.a.anchor),
        r.a.light, r.a.texture, r.a.occlusion, r.a.people, r.a.consent, r.a.persistent,
        r.stability, r.flags.iter().map(|f| format!("\"{}\"", f)).collect::<Vec<_>>().join(","))).collect();
    let scenarios: Vec<String> = s.scenarios.iter().map(|(n,c,m)| format!(
        "{{\"scenario\":\"{}\",\"anchors\":{},\"stability\":{}}}", esc(n), c, m)).collect();
    let recs: Vec<String> = s.recommendations.iter().map(|(c,t)| format!(
        "{{\"code\":\"{}\",\"target\":\"{}\"}}", c, esc(t))).collect();
    format!("{{\"reference_date\":\"2026-12-18\",\"anchors\":[{}],\"scenarios\":[{}],\"mean_stability\":{},\"layers\":{},\"battery_min\":{},\"recommendations\":[{}]}}",
        anchors.join(","), scenarios.join(","), s.mean_stability, s.layers, s.battery_min, recs.join(","))
}
