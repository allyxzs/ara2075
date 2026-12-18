
use ara2075::grafico::chart_svg;
use ara2075::json::parse_anchors;
use ara2075::nucleo::{build, demo_anchors, summary_json, Summary};
use ara2075::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary) {
    println!("ARA 2075 — Augmented Reality World Builder (demo, 2026-12-18)");
    for r in &s.rows {
        println!("- {:<18} {:<9} {:<8} {:<7} stability {:>5.1} {}",
            r.a.name, r.a.scenario, r.a.layer, r.a.anchor, r.stability,
            if r.flags.is_empty() { "".into() } else { format!("[{}]", r.flags.join(",")) });
    }
    println!("{} anchors · {} layers · mean stability {:.1} · est. battery {:.0} min",
        s.rows.len(), s.layers, s.mean_stability, s.battery_min);
    for (code, target) in &s.recommendations { println!("  ! {}: {}", code, target); }
}
fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind("127.0.0.1:20750").expect("bind 127.0.0.1:20750");
    println!("ARA 2075 Augmented Reality World Builder at http://127.0.0.1:20750");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara2075\",\"porta\":20750}");
        } else if first.starts_with("GET /api/demo") {
            let s = build(&demo_anchors()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/build") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_anchors(body).and_then(|a| build(&a)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara2075 1.0.0"),
        "demo" => show(&build(&demo_anchors()).unwrap()),
        "build" => {
            let path = args.get(1).expect("usage: ara2075 build exemplo/cenas.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let anchors = parse_anchors(&raw).expect("parse anchors");
            show(&build(&anchors).expect("build"));
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | build <file.json> | grafico [out.svg] | serve | --version");
            std::process::exit(2);
        }
    }
}
