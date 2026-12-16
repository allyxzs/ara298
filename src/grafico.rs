use crate::nucleo::{analisar, demo, urgencia};

pub fn grafico_svg() -> String {
    let (caixa, cartas) = demo();
    let a = analisar(caixa, cartas);
    let mut linhas = String::new();
    for (i, c) in a.fila.iter().enumerate() {
        let y = 92 + i * 48;
        let w = urgencia(c) * 5;
        let nome = c.destinatario.replace('&', "&amp;").replace('<', "&lt;");
        linhas.push_str(&format!(
            "<text x=\"28\" y=\"{}\" fill=\"#f5ecd7\" font-size=\"16\" font-family=\"Georgia,serif\">{}</text><rect x=\"340\" y=\"{}\" width=\"{}\" height=\"22\" rx=\"11\" fill=\"#d9a441\"/><text x=\"{}\" y=\"{}\" fill=\"#e8c87a\" font-size=\"15\" font-family=\"monospace\">{}</text>\n",
            y + 16, nome, y, w, 352 + w, y + 16, urgencia(c)));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"920\" height=\"430\" viewBox=\"0 0 920 430\">\n<rect width=\"920\" height=\"430\" rx=\"28\" fill=\"#1c1710\"/>\n<text x=\"28\" y=\"48\" fill=\"#e8c87a\" font-size=\"28\" font-family=\"Georgia,serif\" font-weight=\"bold\">ARA 298 · Urgência da fila de cartas</text>\n<text x=\"28\" y=\"74\" fill=\"#c9b896\" font-size=\"15\" font-family=\"sans-serif\">{} — dados fictícios</text>\n{}</svg>\n",
        a.caixa, linhas)
}
