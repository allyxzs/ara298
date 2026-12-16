use ara298::grafico::grafico_svg;
use ara298::json;
use ara298::nucleo::{analisar, cartas_de_json, demo, mascarar_segredos, relatorio, urgencia};
use ara298::web::pagina;

#[test]
fn demo_conta_caixa() {
    let (caixa, cartas) = demo();
    let a = analisar(caixa, cartas);
    assert_eq!(a.total, 8);
    assert_eq!(a.rascunhos, 4);
    assert_eq!(a.prontas, 2);
    assert_eq!(a.enviadas, 2);
    assert_eq!(a.fila.len(), 6);
}
#[test]
fn fila_comeca_pela_pronta_parada() {
    let (caixa, cartas) = demo();
    let a = analisar(caixa, cartas);
    assert_eq!(a.fila[0].destinatario, "Vó fictícia Lúcia");
    let urgencias: Vec<i64> = a.fila.iter().map(urgencia).collect();
    let mut ordenado = urgencias.clone();
    ordenado.sort_by(|x, y| y.cmp(x));
    assert_eq!(urgencias, ordenado);
}
#[test]
fn mascara_segredo_e_email() {
    let s = mascarar_segredos("token=abc123 pessoa@exemplo.com");
    assert!(!s.contains("abc123") && !s.contains("pessoa@exemplo.com"));
    let (caixa, cartas) = demo();
    assert!(!relatorio(&analisar(caixa, cartas)).contains("exemplo-ficticio-789"));
}
#[test]
fn json_de_entrada_e_validacao() {
    let v = json::parse(r#"{"caixa":"x","cartas":[{"destinatario":"A fictícia","ocasiao":"natal","estado":"pronta","palavras":50,"diasParada":3}]}"#).unwrap();
    let (caixa, cartas) = cartas_de_json(&v).unwrap();
    assert_eq!(analisar(caixa, cartas).prontas, 1);
    let ruim = json::parse(r#"{"cartas":[{"destinatario":"A","ocasiao":"natal","estado":"voando"}]}"#).unwrap();
    assert!(cartas_de_json(&ruim).is_err());
}
#[test]
fn grafico_e_pagina() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("ARA 298"));
    assert!(pagina().contains("Cartas"));
}

#[test]
fn servidor_health_demo_post_pagina() {
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::process::{Child, Command};
    struct Guarda(Child);
    impl Drop for Guarda { fn drop(&mut self) { let _ = self.0.kill(); } }
    let bin = env!("CARGO_BIN_EXE_ara298");
    let _filho = Guarda(Command::new(bin).arg("serve").spawn().expect("subir servidor"));
    let pedir = |req: &str| -> String {
        for _ in 0..50 {
            if let Ok(mut s) = TcpStream::connect("127.0.0.1:2980") {
                s.write_all(req.as_bytes()).unwrap();
                let mut resp = String::new();
                s.read_to_string(&mut resp).unwrap();
                return resp;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("servidor não respondeu");
    };
    assert!(pedir("GET /api/health HTTP/1.1\r\nhost: x\r\n\r\n").contains("\"agente\":\"ara298\""));
    assert!(pedir("GET /api/demo HTTP/1.1\r\nhost: x\r\n\r\n").contains("\"total\":8"));
    let corpo = r#"{"cartas":[{"destinatario":"A fictícia","ocasiao":"natal","estado":"pronta","palavras":50,"diasParada":3}]}"#;
    let post = format!("POST /api/analisar HTTP/1.1\r\nhost: x\r\ncontent-length: {}\r\n\r\n{}", corpo.len(), corpo);
    assert!(pedir(&post).contains("\"prontas\":1"));
    assert!(pedir("GET / HTTP/1.1\r\nhost: x\r\n\r\n").contains("Cartas"));
}
