//! CLI + local server for ARA 2087 (127.0.0.1 only, std only).
use ara2087::grafico::chart_svg;
use ara2087::json;
use ara2087::nucleo::{analyze, demo, from_json, report, to_json};
use ara2087::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;
const PORT: u16 = 20870;

fn load(path: &str) -> Result<Vec<ara2087::nucleo::Scenario>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    from_json(&json::parse(&text)?)
}
fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = if code == 200 { "200 OK" } else if code == 400 { "400 Bad Request" } else { "404 Not Found" };
    let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}
fn serve() -> Result<(), String> {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).map_err(|e| e.to_string())?;
    println!("ARA 2087 at http://127.0.0.1:{PORT}");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = Vec::new(); let mut chunk = [0u8; 4096];
        let mut header_end = None; let mut content_length = 0usize;
        loop {
            match stream.read(&mut chunk) { Ok(0) => break, Ok(m) => buf.extend_from_slice(&chunk[..m]), Err(_) => break }
            if header_end.is_none() {
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    header_end = Some(pos + 4);
                    let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                    for line in head.lines() {
                        if let Some(v) = line.strip_prefix("content-length:") {
                            content_length = v.trim().parse().unwrap_or(0);
                        }
                    }
                }
            }
            if let Some(he) = header_end { if buf.len() >= he + content_length { break; } }
            if buf.len() > 1_000_000 { break; }
        }
        let text = String::from_utf8_lossy(&buf).to_string();
        let mut parts = text.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or(""); let body = parts.next().unwrap_or("");
        let mut it = head.split_whitespace();
        let method = it.next().unwrap_or(""); let path = it.next().unwrap_or("");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
            ("GET", "/api/health") => respond(&mut stream, 200, "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara2087\",\"porta\":{PORT}}}")),
            ("GET", "/api/demo") => {
                let sum = analyze(&demo()).unwrap();
                respond(&mut stream, 200, "application/json", &to_json(&sum));
            }
            ("POST", "/api/scenarios") => {
                match json::parse(body).and_then(|v| from_json(&v)).and_then(|s| analyze(&s)) {
                    Ok(sum) => respond(&mut stream, 200, "application/json", &to_json(&sum)),
                    Err(e) => respond(&mut stream, 400, "application/json",
                        &format!("{{\"error\":\"{}\"}}", json::escape(&e))),
                }
            }
            _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
        }
    }
    Ok(())
}
fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    if let Some(i) = args.iter().position(|x| x == "--lang") {
        if i + 1 >= args.len() || !["en", "pt", "es"].contains(&args[i + 1].as_str()) {
            eprintln!("usage: --lang en|pt|es"); std::process::exit(2);
        }
        lang = args[i + 1].clone(); args.drain(i..=i + 1);
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" => println!("ara2087 1.0.0"),
            "--help" | "-h" => println!("usage: ara2087 demo|scenarios <file.json>|grafico [out.svg]|serve [--lang en|pt|es]"),
            "demo" => println!("{}", report(&analyze(&demo())?, &lang, true)),
            "scenarios" => {
                let path = args.get(1).ok_or("missing file")?;
                println!("{}", report(&analyze(&load(path)?)?, &lang, false));
            }
            "grafico" => {
                let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
                std::fs::write(out, chart_svg(&demo())).map_err(|e| e.to_string())?;
                println!("{out}");
            }
            "serve" => serve()?,
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    if let Err(e) = result { eprintln!("error: {e}"); std::process::exit(1); }
}
