use ara1223::json::{self, Value};
use ara1223::nucleo::{assist, DEMO_JSON};
use ara1223::{grafico, web, PORTA};
use std::io::{Read, Write};
use std::net::TcpListener;
fn lang_of(args: &[String]) -> String {
    args.iter().find_map(|a| a.strip_prefix("--lang=").map(|s| s.to_string()))
        .or_else(|| args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].clone()))
        .unwrap_or_else(|| "en".into())
}
fn show(input: &Value, lang: &str, title: &str) -> Result<(), String> {
    let (actions, notes) = assist(input, lang)?;
    let urgent = actions.iter().filter(|a| a.priority == 1).count();
    println!("{}", title);
    println!("Deliveries: {} · Urgent: {} · Messages drafted: {} · Tasks: {}",
        actions.len(), urgent,
        actions.iter().filter(|a| a.action != "prepare_label").count(),
        actions.iter().filter(|a| a.action == "prepare_label").count());
    for a in &actions { println!("  [P{}] {} {} — {}", a.priority, a.id, a.action, a.message); }
    println!("Recommendations: {}", notes.join(", "));
    Ok(())
}
fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 1223 at http://127.0.0.1:{}", PORTA);
    for stream in listener.incoming() {
        let mut s = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = Vec::new(); let mut chunk = [0u8; 4096];
        let mut header_end = None; let mut content_len = 0usize;
        loop {
            match s.read(&mut chunk) { Ok(0) => break, Ok(n) => buf.extend_from_slice(&chunk[..n]), Err(_) => break }
            if header_end.is_none() {
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    header_end = Some(pos + 4);
                    let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                    for line in head.lines() {
                        if let Some(v) = line.strip_prefix("content-length:") {
                            content_len = v.trim().parse().unwrap_or(0);
                        }
                    }
                }
            }
            if let Some(he) = header_end { if buf.len() >= he + content_len { break; } }
        }
        let text = String::from_utf8_lossy(&buf).to_string();
        let mut parts = text.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or(""); let body = parts.next().unwrap_or("");
        let first = head.lines().next().unwrap_or("");
        let mut it = first.split_whitespace();
        let method = it.next().unwrap_or(""); let path = it.next().unwrap_or("/");
        let (route, query) = path.split_once('?').unwrap_or((path, ""));
        let lang = query.split('&').find_map(|p| p.strip_prefix("lang=")).unwrap_or("en");
        let (code, ctype, payload) = match (method, route) {
            ("GET", "/") => (200, "text/html", web::PAGINA.to_string()),
            ("GET", "/api/health") => (200, "application/json",
                format!("{{\"ok\":true,\"agente\":\"ara1223\",\"porta\":{}}}", PORTA)),
            ("GET", "/api/demo") => {
                let demo = json::parse(DEMO_JSON).unwrap();
                (200, "application/json", json::stringify(&ara1223::nucleo::result_json(&demo, lang).unwrap()))
            }
            ("POST", "/api/assist") => match json::parse(body)
                .and_then(|v| ara1223::nucleo::result_json(&v, lang)) {
                Ok(v) => (200, "application/json", json::stringify(&v)),
                Err(e) => (400, "application/json",
                    format!("{{\"ok\":false,\"error\":{}}}", json::escape(&e))),
            },
            _ => (404, "application/json", "{\"ok\":false,\"error\":\"not found\"}".into()),
        };
        let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            code, ctype, payload.len(), payload);
        let _ = s.write_all(resp.as_bytes());
    }
    Ok(())
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = lang_of(&args);
    let clean: Vec<String> = args.iter().filter(|a| !a.starts_with("--lang"))
        .filter(|a| !["en", "pt", "es"].contains(&a.as_str()) || args.first() == Some(a))
        .cloned().collect();
    let cmd = clean.first().map(|s| s.as_str()).unwrap_or("demo");
    let run = |r: Result<(), String>| if let Err(e) = r { eprintln!("error: {}", e); std::process::exit(1); };
    match cmd {
        "--version" | "version" => println!("ara1223 1.0.0"),
        "demo" => run(show(&json::parse(DEMO_JSON).unwrap(), &lang,
            "ARA 1223 Delivery Assistant — demo (fictional deliveries) (2026-12-17)")),
        "assist" => {
            let Some(file) = clean.get(1) else { eprintln!("usage: ara1223 assist <file.json> [--lang en|pt|es]"); std::process::exit(2); };
            let text = std::fs::read_to_string(file).unwrap_or_else(|e| { eprintln!("{}", e); std::process::exit(1); });
            run(json::parse(&text).and_then(|v| show(&v, &lang, "ARA 1223 Delivery Assistant — queue")));
        }
        "grafico" => {
            let svg = grafico::grafico();
            if let Some(file) = clean.get(1) { std::fs::write(file, svg).unwrap(); } else { print!("{}", svg); }
        }
        "serve" => if let Err(e) = serve() { eprintln!("{}", e); std::process::exit(1); },
        other => { eprintln!("unknown command: {}", other); std::process::exit(2); }
    }
}
