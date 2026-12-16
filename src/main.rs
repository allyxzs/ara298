use ara298::grafico::grafico_svg;
use ara298::json;
use ara298::nucleo::{analisar, analise_json, cartas_de_json, demo, relatorio};
use ara298::web::pagina;
use std::io::{Read, Write};
use std::net::TcpListener;

fn responder(stream: &mut std::net::TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resp = format!("HTTP/1.1 {status}\r\ncontent-type: {tipo}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{corpo}", corpo.len());
    let _ = stream.write_all(resp.as_bytes());
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:2980").expect("não foi possível abrir 127.0.0.1:2980");
    println!("ARA 298 em http://127.0.0.1:2980 (só nesta máquina)");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = vec![0u8; 65536];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let primeira = req.lines().next().unwrap_or("").to_string();
        let corpo = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
        if primeira.starts_with("GET /api/health") {
            responder(&mut stream, "200 OK", "application/json", "{\"ok\":true,\"agente\":\"ara298\",\"porta\":2980}");
        } else if primeira.starts_with("GET /api/demo") {
            let (caixa, cartas) = demo();
            responder(&mut stream, "200 OK", "application/json; charset=utf-8", &analise_json(&analisar(caixa, cartas)));
        } else if primeira.starts_with("POST /api/analisar") {
            match json::parse(&corpo).and_then(|v| cartas_de_json(&v)) {
                Ok((caixa, cartas)) => responder(&mut stream, "200 OK", "application/json; charset=utf-8", &analise_json(&analisar(caixa, cartas))),
                Err(e) => responder(&mut stream, "400 Bad Request", "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", json::texto(&e))),
            }
        } else if primeira.starts_with("GET / ") || primeira.starts_with("GET /index.html") {
            responder(&mut stream, "200 OK", "text/html; charset=utf-8", &pagina());
        } else {
            responder(&mut stream, "404 Not Found", "application/json", "{\"erro\":\"rota não encontrada\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "--version" | "version" => println!("ara298 1.0.0"),
        "demo" => { let (caixa, cartas) = demo(); print!("{}", relatorio(&analisar(caixa, cartas))); }
        "analisar" => {
            let Some(caminho) = args.get(1) else { eprintln!("uso: ara298 analisar <cartas.json>"); std::process::exit(2); };
            let conteudo = std::fs::read_to_string(caminho).unwrap_or_else(|e| { eprintln!("erro ao ler {caminho}: {e}"); std::process::exit(1); });
            match json::parse(&conteudo).and_then(|v| cartas_de_json(&v)) {
                Ok((caixa, cartas)) => print!("{}", relatorio(&analisar(caixa, cartas))),
                Err(e) => { eprintln!("erro: {e}"); std::process::exit(1); }
            }
        }
        "grafico" => {
            let svg = grafico_svg();
            if let Some(caminho) = args.get(1) {
                std::fs::write(caminho, svg).expect("erro ao escrever gráfico");
            } else { print!("{svg}"); }
        }
        "serve" => serve(),
        _ => {
            println!("ARA 298 · Cartas & Correspondências\nuso: ara298 demo | analisar <arquivo.json> | grafico [saida.svg] | serve | --version");
            if !cmd.is_empty() { std::process::exit(2); }
        }
    }
}
