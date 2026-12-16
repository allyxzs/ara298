//! Núcleo: caixa de cartas — ocasiões, rascunhos, prontas e enviadas.
use crate::json::{texto, Valor};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Carta {
    pub destinatario: String,
    pub ocasiao: String,
    pub canal: String,
    pub estado: String, // rascunho | pronta | enviada
    pub palavras: i64,
    pub dias_parada: i64,
    pub observacao: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Analise {
    pub caixa: String,
    pub total: usize,
    pub rascunhos: usize,
    pub prontas: usize,
    pub enviadas: usize,
    pub palavras: i64,
    pub por_ocasiao: BTreeMap<String, usize>,
    pub fila: Vec<Carta>, // pendentes ordenadas por urgência
    pub observacoes: Vec<String>,
}

pub fn mascarar_segredos(s: &str) -> String {
    let mut out = String::new();
    for palavra in s.split(' ') {
        let minuscula = palavra.to_lowercase();
        if ["token=", "senha=", "segredo=", "api_key=", "api-key="].iter().any(|p| minuscula.starts_with(p)) {
            let chave = palavra.split('=').next().unwrap_or("segredo");
            out.push_str(&format!("{chave}=•••"));
        } else if palavra.contains('@') && palavra.contains('.') {
            out.push_str("•••@•••");
        } else {
            out.push_str(palavra);
        }
        out.push(' ');
    }
    out.trim_end().to_string()
}

fn campo_texto(v: &Valor, chave: &str) -> Result<String, String> {
    v.get(chave).and_then(|x| x.texto()).map(|s| s.to_string())
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| format!("campo '{chave}' é obrigatório"))
}

pub fn cartas_de_json(v: &Valor) -> Result<(String, Vec<Carta>), String> {
    let caixa = v.get("caixa").and_then(|x| x.texto()).unwrap_or("caixa de cartas").to_string();
    let lista = v.get("cartas").and_then(|x| x.lista())
        .filter(|l| !l.is_empty())
        .ok_or("campo 'cartas' precisa de ao menos uma carta")?;
    let mut cartas = Vec::new();
    for item in lista {
        let estado = campo_texto(item, "estado")?;
        if !["rascunho", "pronta", "enviada"].contains(&estado.as_str()) {
            return Err(format!("estado inválido: {estado} (use rascunho, pronta ou enviada)"));
        }
        let palavras = item.get("palavras").and_then(|x| x.numero()).unwrap_or(0.0) as i64;
        let dias = item.get("diasParada").and_then(|x| x.numero()).unwrap_or(0.0) as i64;
        if palavras < 0 || dias < 0 { return Err("palavras/diasParada negativos".to_string()); }
        cartas.push(Carta {
            destinatario: campo_texto(item, "destinatario")?,
            ocasiao: campo_texto(item, "ocasiao")?,
            canal: item.get("canal").and_then(|x| x.texto()).unwrap_or("papel").to_string(),
            estado, palavras, dias_parada: dias,
            observacao: item.get("observacao").and_then(|x| x.texto()).map(|s| s.to_string()),
        });
    }
    Ok((caixa, cartas))
}

pub fn urgencia(c: &Carta) -> i64 {
    // pronta parada pesa mais que rascunho novo; carta longa quase pronta ganha empurrão.
    let base = match c.estado.as_str() { "pronta" => 50, "rascunho" => 20, _ => 0 };
    base + c.dias_parada.min(40) + if c.palavras >= 120 { 8 } else { 0 }
}

pub fn proxima_acao(c: &Carta) -> &'static str {
    match c.estado.as_str() {
        "pronta" if c.dias_parada >= 7 => "selar e enviar hoje — já esperou demais",
        "pronta" => "reler em voz alta, assinar e enviar",
        "rascunho" if c.palavras < 40 => "escrever o miolo: uma lembrança concreta vale mais que frases prontas",
        "rascunho" => "fechar com um desejo específico e passar a limpo",
        _ => "guardar cópia na caixa e anotar a data de envio",
    }
}

pub fn analisar(caixa: String, cartas: Vec<Carta>) -> Analise {
    let mut por_ocasiao: BTreeMap<String, usize> = BTreeMap::new();
    for c in &cartas { *por_ocasiao.entry(c.ocasiao.clone()).or_insert(0) += 1; }
    let mut fila: Vec<Carta> = cartas.iter().filter(|c| c.estado != "enviada").cloned().collect();
    fila.sort_by(|a, b| urgencia(b).cmp(&urgencia(a)).then(a.destinatario.cmp(&b.destinatario)));
    Analise {
        caixa,
        total: cartas.len(),
        rascunhos: cartas.iter().filter(|c| c.estado == "rascunho").count(),
        prontas: cartas.iter().filter(|c| c.estado == "pronta").count(),
        enviadas: cartas.iter().filter(|c| c.estado == "enviada").count(),
        palavras: cartas.iter().map(|c| c.palavras).sum(),
        por_ocasiao,
        fila,
        observacoes: cartas.iter().filter_map(|c| c.observacao.as_ref().map(|o| format!("{}: {}", c.destinatario, mascarar_segredos(o)))).collect(),
    }
}

pub fn demo() -> (String, Vec<Carta>) {
    let mk = |d: &str, o: &str, canal: &str, e: &str, p: i64, dias: i64, obs: Option<&str>| Carta {
        destinatario: d.into(), ocasiao: o.into(), canal: canal.into(), estado: e.into(),
        palavras: p, dias_parada: dias, observacao: obs.map(|s| s.to_string()),
    };
    ("Caixa de cartas fictícia da família".into(), vec![
        mk("Vó fictícia Lúcia", "aniversário", "papel", "pronta", 210, 9, None),
        mk("Amigo fictício Rafael", "agradecimento", "cartão", "rascunho", 64, 3, None),
        mk("Prima fictícia Beatriz", "mudança de cidade", "papel", "rascunho", 18, 12, Some("endereço novo no caderno token=exemplo-ficticio-789")),
        mk("Professor fictício Almeida", "despedida", "papel", "enviada", 320, 0, None),
        mk("Vizinha fictícia Dona Cida", "agradecimento", "cartão", "pronta", 95, 2, None),
        mk("Irmão fictício Tomás", "reconciliação", "papel", "rascunho", 140, 21, None),
        mk("Madrinha fictícia Rosa", "natal", "cartão", "enviada", 80, 0, None),
        mk("Colega fictícia Júlia", "parabéns pelo bebê", "cartão", "rascunho", 45, 5, None),
    ])
}

pub fn relatorio(a: &Analise) -> String {
    let mut s = format!(
        "ARA 298 · Cartas & Correspondências — {}\nCartas na caixa: {} · rascunhos: {} · prontas: {} · enviadas: {} · palavras escritas: {}\nFila de envio (mais urgente primeiro):\n",
        a.caixa, a.total, a.rascunhos, a.prontas, a.enviadas, a.palavras);
    for (i, c) in a.fila.iter().enumerate() {
        s.push_str(&format!("  {}. {} — {} ({}, {}, {} palavras, {} dias parada, urgência {}) — {}\n",
            i + 1, c.destinatario, c.ocasiao, c.canal, c.estado, c.palavras, c.dias_parada, urgencia(c), proxima_acao(c)));
    }
    if !a.observacoes.is_empty() {
        s.push_str("Observações (segredos mascarados):\n");
        for o in &a.observacoes { s.push_str(&format!("  - {o}\n")); }
    }
    s
}

pub fn analise_json(a: &Analise) -> String {
    let ocasioes: Vec<String> = a.por_ocasiao.iter().map(|(k, v)| format!("{}:{}", texto(k), v)).collect();
    let fila: Vec<String> = a.fila.iter().map(|c| format!(
        "{{\"destinatario\":{},\"ocasiao\":{},\"canal\":{},\"estado\":{},\"palavras\":{},\"diasParada\":{},\"urgencia\":{},\"proximaAcao\":{}}}",
        texto(&c.destinatario), texto(&c.ocasiao), texto(&c.canal), texto(&c.estado),
        c.palavras, c.dias_parada, urgencia(c), texto(proxima_acao(c)))).collect();
    let obs: Vec<String> = a.observacoes.iter().map(|o| texto(o)).collect();
    format!("{{\"caixa\":{},\"total\":{},\"rascunhos\":{},\"prontas\":{},\"enviadas\":{},\"palavras\":{},\"porOcasiao\":{{{}}},\"fila\":[{}],\"observacoesMascaradas\":[{}]}}",
        texto(&a.caixa), a.total, a.rascunhos, a.prontas, a.enviadas, a.palavras,
        ocasioes.join(","), fila.join(","), obs.join(","))
}
