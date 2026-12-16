use crate::nucleo::{analisar, demo, proxima_acao, urgencia};

pub fn pagina() -> String {
    let (caixa, cartas) = demo();
    let a = analisar(caixa, cartas);
    let mut cards = String::new();
    for c in &a.fila {
        cards.push_str(&format!(
            "<article class=\"carta\"><span class=\"selo\">{}</span><h3>Para {}</h3><p class=\"oc\">{}</p><div class=\"big\">{}</div><p>{} palavras · {} dias parada · {}</p><p class=\"acao\">{}</p></article>",
            c.estado, c.destinatario, c.ocasiao, urgencia(c), c.palavras, c.dias_parada, c.canal, proxima_acao(c)));
    }
    format!(r#"<!doctype html><html lang="pt-BR"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 298 · Cartas &amp; Correspondências</title><style>
*{{box-sizing:border-box}}body{{margin:0;font-family:Georgia,'Times New Roman',serif;background:radial-gradient(900px 500px at 10% -10%,#4a3820,transparent),#16110b;color:#f5ecd7}}
main{{max-width:1120px;margin:auto;padding:36px 22px}}h1{{font-size:clamp(34px,6vw,60px);margin:8px 0;color:#e8c87a;font-style:italic}}
.sub{{color:#c9b896}}.nums,.grid{{display:grid;gap:14px}}.nums{{grid-template-columns:repeat(auto-fit,minmax(170px,1fr));margin:24px 0}}
.grid{{grid-template-columns:repeat(auto-fit,minmax(250px,1fr))}}
.num,.carta{{background:linear-gradient(160deg,rgba(245,236,215,.10),rgba(245,236,215,.03));border:1px solid rgba(217,164,65,.35);border-radius:8px 26px 8px 26px;padding:18px}}
.num b{{display:block;font-size:46px;color:#e8c87a}}.big{{font-size:42px;color:#d9a441}}
.selo{{display:inline-block;padding:4px 12px;border-radius:999px;border:1px dashed #d9a441;color:#e8c87a;font-size:12px;letter-spacing:.08em;text-transform:uppercase}}
.oc{{font-style:italic;color:#e8dcc0}}.acao{{color:#c9b896;font-size:14px}}
textarea{{width:100%;min-height:130px;border-radius:14px;background:#20180f;color:#f5ecd7;border:1px solid #6b5326;padding:12px;font-family:monospace}}
button{{background:#d9a441;border:0;border-radius:999px;padding:12px 22px;font-weight:700;cursor:pointer;font-family:Georgia,serif}}
pre{{white-space:pre-wrap;color:#e8c87a}}</style></head><body><main>
<span class="selo">ARA 298 · local e privado · 127.0.0.1:2980</span>
<h1>Cartas &amp; Correspondências</h1><p class="sub">Cartas, cartões e mensagens que ficam — {caixa} (dados fictícios). A fila abaixo ordena rascunhos e prontas pela urgência de envio.</p>
<section class="nums"><div class="num"><b>{total}</b>cartas na caixa</div><div class="num"><b>{rascunhos}</b>rascunhos</div><div class="num"><b>{prontas}</b>prontas</div><div class="num"><b>{palavras}</b>palavras escritas</div></section>
<section class="grid">{cards}</section>
<h2>Analisar sua caixa</h2><p class="sub">Cole um JSON no formato do exemplo. Nada sai desta máquina; segredos são mascarados.</p>
<textarea id="entrada">{{"caixa":"minha caixa","cartas":[{{"destinatario":"Pessoa fictícia","ocasiao":"agradecimento","canal":"papel","estado":"rascunho","palavras":80,"diasParada":4}}]}}</textarea>
<p><button id="btn">Analisar</button></p><pre id="saida"></pre>
<script>document.getElementById('btn').onclick=async()=>{{const r=await fetch('/api/analisar',{{method:'POST',headers:{{'content-type':'application/json'}},body:document.getElementById('entrada').value}});document.getElementById('saida').textContent=JSON.stringify(await r.json(),null,2)}};</script>
</main></body></html>"#,
        caixa = a.caixa, total = a.total, rascunhos = a.rascunhos, prontas = a.prontas, palavras = a.palavras, cards = cards)
}
