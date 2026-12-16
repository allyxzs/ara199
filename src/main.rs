//! ARA 199 — Central Suprema de Fundamentos (CLI + servidor local)
use ara199::catalogo::CATALOGO;
use ara199::pagina::PAGINA;
use ara199::{buscar, contagem_por_faixa, demo_json, esc, grafico_svg, lista_json};
use std::io::{Read, Write};
use std::net::TcpListener;

const VERSAO: &str = "1.0.0";
const PORTA: u16 = 1990;

fn demo() {
    println!("ARA 199 — Central Suprema de Fundamentos (demo determinística, 2026-12-16)");
    println!("Catálogo da família ARA 1xx: {} agentes (100–198)", CATALOGO.len());
    for (faixa, q) in contagem_por_faixa() {
        println!("  {faixa}: {q} agentes");
    }
    println!("\nBusca de exemplo por 'logica':");
    for a in buscar("logica") {
        println!("  {} {} — {}", a.numero, a.nome, a.slogan);
    }
    println!("\nPrimeiro e último do catálogo:");
    for a in [CATALOGO.first().unwrap(), CATALOGO.last().unwrap()] {
        println!("  {} {} (porta {})", a.numero, a.nome, a.numero as u32 * 10);
    }
}

fn responder(stream: &mut std::net::TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resp.as_bytes());
}

/// Extrai o valor de "termo" de um JSON simples {"termo":"..."}.
fn extrair_termo(corpo: &str) -> String {
    if let Some(pos) = corpo.find("\"termo\"") {
        let resto = &corpo[pos + 7..];
        if let Some(ini) = resto.find('"') {
            let resto = &resto[ini + 1..];
            let mut out = String::new();
            let mut chars = resto.chars();
            while let Some(c) = chars.next() {
                match c {
                    '"' => break,
                    '\\' => {
                        if let Some(e) = chars.next() {
                            out.push(match e {
                                'n' => '\n',
                                't' => '\t',
                                outro => outro,
                            });
                        }
                    }
                    c => out.push(c),
                }
            }
            return out;
        }
    }
    String::new()
}

fn servir() {
    let listener = TcpListener::bind(("127.0.0.1", PORTA)).expect("porta 1990 livre");
    println!("ARA 199 em http://127.0.0.1:{PORTA} (só nesta máquina)");
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let mut buf = [0u8; 8192];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let primeira = req.lines().next().unwrap_or("").to_string();
        let mut partes = primeira.split_whitespace();
        let metodo = partes.next().unwrap_or("");
        let caminho = partes.next().unwrap_or("/");
        match (metodo, caminho) {
            ("GET", "/api/health") => responder(
                &mut stream,
                "200 OK",
                "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara199\",\"porta\":{PORTA}}}"),
            ),
            ("GET", "/api/demo") => {
                responder(&mut stream, "200 OK", "application/json", &demo_json())
            }
            ("GET", "/api/catalogo") => responder(
                &mut stream,
                "200 OK",
                "application/json",
                &format!(
                    "{{\"total\":{},\"catalogo\":{}}}",
                    CATALOGO.len(),
                    lista_json(&CATALOGO.iter().collect::<Vec<_>>())
                ),
            ),
            ("POST", "/api/buscar") => {
                let corpo = req.split("\r\n\r\n").nth(1).unwrap_or("");
                let termo = extrair_termo(corpo);
                let resultados = buscar(&termo);
                responder(
                    &mut stream,
                    "200 OK",
                    "application/json",
                    &format!(
                        "{{\"termo\":\"{}\",\"total\":{},\"resultados\":{}}}",
                        esc(&termo),
                        resultados.len(),
                        lista_json(&resultados)
                    ),
                );
            }
            ("GET", "/") | ("GET", "/index.html") => {
                responder(&mut stream, "200 OK", "text/html", PAGINA)
            }
            _ => responder(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"erro\":\"não encontrado\"}",
            ),
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara199 {VERSAO}"),
        "demo" => demo(),
        "buscar" => {
            let termo = args.get(1).cloned().unwrap_or_default();
            let resultados = buscar(&termo);
            println!("{} resultado(s) para '{termo}':", resultados.len());
            for a in resultados {
                println!("  {} {} — {}", a.numero, a.nome, a.slogan);
            }
        }
        "catalogo" => {
            // comando principal com arquivo de exemplo: {"termo":"..."}
            let arquivo = args.get(1).map(|s| s.as_str()).unwrap_or("exemplo/busca.json");
            let conteudo = std::fs::read_to_string(arquivo)
                .unwrap_or_else(|e| panic!("não consegui ler {arquivo}: {e}"));
            let termo = extrair_termo(&conteudo);
            let resultados = buscar(&termo);
            println!(
                "{{\"termo\":\"{}\",\"total\":{},\"resultados\":{}}}",
                esc(&termo),
                resultados.len(),
                lista_json(&resultados)
            );
        }
        "grafico" => {
            let dest = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(dest, grafico_svg()).expect("escrever grafico");
            println!("grafico escrito em {dest}");
        }
        "serve" => servir(),
        _ => {
            eprintln!("comandos: demo | buscar <termo> | catalogo [arquivo.json] | grafico [destino] | serve | --version");
            std::process::exit(2);
        }
    }
}
