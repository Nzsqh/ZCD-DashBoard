//! Development server: serves the built interface (ui/dist) and the engine API (POST /api/<command>)
//! on http://127.0.0.1:8787, so the interface can be worked on in a browser. Not shipped.
//!
//! Usage: zcd-devserver [database path, default in memory] [dist folder, default ui/dist]
use std::path::PathBuf;
use tiny_http::{Header, Method, Response, Server};
use zcd_core::store::Store;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let db = args.get(1).cloned().unwrap_or_else(|| ":memory:".into());
    let dist = PathBuf::from(args.get(2).cloned().unwrap_or_else(|| "ui/dist".into()));
    let mut store = Store::open(std::path::Path::new(&db)).expect("open database");
    let server = Server::http("127.0.0.1:8787").expect("port 8787");
    eprintln!("ZCD dev server on http://127.0.0.1:8787");
    for mut req in server.incoming_requests() {
        let url = req.url().to_string();
        if let Some(cmd) = url.strip_prefix("/api/") {
            let mut body = String::new();
            let _ = req.as_reader().read_to_string(&mut body);
            let args: serde_json::Value = serde_json::from_str(&body).unwrap_or(serde_json::json!({}));
            let (code, out) = match store.call(cmd, &args) {
                Ok(v) => (200, v.to_string()),
                Err(e) => (400, serde_json::json!({ "error": e }).to_string()),
            };
            let _ = req.respond(Response::from_string(out).with_status_code(code)
                .with_header(Header::from_bytes("Content-Type", "application/json").unwrap()));
            continue;
        }
        if *req.method() != Method::Get { let _ = req.respond(Response::empty(405)); continue; }
        let rel = url.split('?').next().unwrap_or("/").trim_start_matches('/');
        let mut p = dist.join(if rel.is_empty() { "index.html" } else { rel });
        if !p.exists() { p = dist.join("index.html"); }
        let ct = match p.extension().and_then(|x| x.to_str()) {
            Some("js") => "text/javascript", Some("css") => "text/css", Some("svg") => "image/svg+xml",
            Some("png") => "image/png", Some("woff2") => "font/woff2", _ => "text/html; charset=utf-8" };
        match std::fs::read(&p) {
            Ok(b) => { let _ = req.respond(Response::from_data(b).with_header(Header::from_bytes("Content-Type", ct).unwrap())); }
            Err(_) => { let _ = req.respond(Response::empty(404)); }
        }
    }
}
