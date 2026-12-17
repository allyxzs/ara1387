use ara1387::json::parse;
use ara1387::nucleo::{assess, demo_json, demo_records, from_json, to_json};
use std::io::{Read, Write};
use std::net::TcpListener;
const PORT: u16 = 13870;
fn title(lang: &str) -> &'static str {
    match lang { "pt" => "Arquivo de Cidades Históricas", "es" => "Archivo de Ciudades Históricas", _ => "Historic Cities Archive" }
}
fn print_items(items: &[ara1387::nucleo::Assessed]) {
    for a in items {
        println!("- {:<26} risk {:>5.1} {:<7} {} {} condition {:.0} copies {} metadata {:.0}",
            a.record.name, a.risk, a.level, a.record.city, a.record.year, a.record.condition, a.record.copies, a.record.metadata);
    }
    let urgent = items.iter().filter(|a| a.level == "urgent").count();
    println!("{} records · {} urgent · most at risk {}", items.len(), urgent, items[0].record.name);
}
fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {code}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1:13870");
    println!("ARA 1387 at http://127.0.0.1:{PORT}");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
        let mut data: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            match stream.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    data.extend_from_slice(&buf[..n]);
                    let text = String::from_utf8_lossy(&data);
                    if let Some(pos) = text.find("\r\n\r\n") {
                        let head = &text[..pos];
                        let len: usize = head.lines()
                            .find_map(|l| l.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0)))
                            .unwrap_or(0);
                        if text.len() >= pos + 4 + len { break; }
                    }
                    if data.len() > 1_000_000 { break; }
                }
            }
        }
        let req = String::from_utf8_lossy(&data).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("").to_string();
        let body = parts.next().unwrap_or("").to_string();
        let line = head.lines().next().unwrap_or("");
        let mut it = line.split_whitespace();
        let (method, path) = (it.next().unwrap_or(""), it.next().unwrap_or(""));
        match (method, path) {
            ("GET", "/") => respond(&mut stream, "200 OK", "text/html; charset=utf-8", ara1387::web::PAGE),
            ("GET", "/api/health") => respond(&mut stream, "200 OK", "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara1387\",\"porta\":{PORT}}}")),
            ("GET", "/api/demo") => respond(&mut stream, "200 OK", "application/json", &demo_json().dump()),
            ("POST", "/api/archive") => {
                let out = parse(&body).and_then(|v| from_json(&v)).and_then(|r| assess(&r)).map(|items| to_json(&items).dump());
                match out {
                    Ok(j) => respond(&mut stream, "200 OK", "application/json", &j),
                    Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                        &format!("{{\"error\":\"{}\"}}", ara1387::json::escape(&e))),
                }
            }
            _ => respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}"),
        }
    }
}
fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" && i + 1 < raw.len() { lang = raw[i + 1].clone(); i += 2; }
        else { args.push(raw[i].clone()); i += 1; }
    }
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => println!("ara1387 1.0.0"),
        Some("demo") => {
            println!("ARA 1387 — {} (demo, 2026-12-17)", title(&lang));
            print_items(&assess(&demo_records()).unwrap());
        }
        Some("archive") => {
            let path = args.get(1).expect("usage: ara1387 archive <file.json>");
            let text = std::fs::read_to_string(path).expect("read input");
            let records = parse(&text).and_then(|v| from_json(&v)).unwrap_or_else(|e| { eprintln!("error: {e}"); std::process::exit(2) });
            let items = assess(&records).unwrap_or_else(|e| { eprintln!("error: {e}"); std::process::exit(2) });
            println!("ARA 1387 — {}", title(&lang));
            print_items(&items);
        }
        Some("grafico") => {
            let svg = ara1387::grafico::svg();
            match args.get(1) {
                Some(p) => { std::fs::write(p, svg).expect("write grafico"); println!("grafico written to {p}"); }
                None => print!("{svg}"),
            }
        }
        Some("serve") => serve(),
        _ => { eprintln!("usage: ara1387 [--lang en|pt|es] demo|archive <file.json>|grafico [path]|serve|--version"); std::process::exit(2); }
    }
}
