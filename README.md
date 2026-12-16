<p align="center"><img src="assets/demo.gif" alt="ARA 298 em ação" width="860"></p>
<p align="center"><img src="assets/logo.svg" alt="Logo ARA 298" width="120"></p>

# ARA 298 · Cartas & Correspondências

**Cartas, cartões e mensagens que ficam — e a fila para elas saírem da gaveta.**

Agente local e privado da família ARA 2xx (Comunicação & Comunidades): organiza sua caixa de cartas por ocasião, canal e estado (rascunho, pronta, enviada), calcula a urgência de cada pendente e sugere a próxima ação — do miolo do rascunho ao selo. Tudo roda só na sua máquina, sem rede externa e sem crates. Nomes da demonstração são fictícios.

<p align="center"><img src="assets/print.png" alt="Print da interface papel escuro e creme do ARA 298" width="860"></p>

## O que faz

- Caixa de cartas com ocasiões (aniversário, agradecimento, reconciliação…), canais e estados.
- Fila de envio ordenada por urgência (pronta parada pesa mais que rascunho novo), com próxima ação por carta.
- Observações com segredos e e-mails mascarados na saída.
- Interface em papel escuro/creme, serifada, com selos e cartões de carta, só em `127.0.0.1:2980`.

## Demonstração (saída real)

```text
$ ./bin/ara298 demo
ARA 298 · Cartas & Correspondências — Caixa de cartas fictícia da família
Cartas na caixa: 8 · rascunhos: 4 · prontas: 2 · enviadas: 2 · palavras escritas: 972
Fila de envio (mais urgente primeiro):
  1. Vó fictícia Lúcia — aniversário (papel, pronta, 210 palavras, 9 dias parada, urgência 67) — selar e enviar hoje — já esperou demais
  2. Vizinha fictícia Dona Cida — agradecimento (cartão, pronta, 95 palavras, 2 dias parada, urgência 52) — reler em voz alta, assinar e enviar
  3. Irmão fictício Tomás — reconciliação (papel, rascunho, 140 palavras, 21 dias parada, urgência 49) — fechar com um desejo específico e passar a limpo
  4. Prima fictícia Beatriz — mudança de cidade (papel, rascunho, 18 palavras, 12 dias parada, urgência 32) — escrever o miolo: uma lembrança concreta vale mais que frases prontas
  5. Colega fictícia Júlia — parabéns pelo bebê (cartão, rascunho, 45 palavras, 5 dias parada, urgência 25) — fechar com um desejo específico e passar a limpo
  6. Amigo fictício Rafael — agradecimento (cartão, rascunho, 64 palavras, 3 dias parada, urgência 23) — fechar com um desejo específico e passar a limpo
Observações (segredos mascarados):
  - Prima fictícia Beatriz: endereço novo no caderno token=•••
```

<p align="center"><img src="assets/grafico.svg" alt="Gráfico de urgência da fila de cartas" width="860"></p>

## Como rodar

Requer Rust (cargo), zero crates externas.

```sh
./bin/ara298 demo
./bin/ara298 analisar exemplo/cartas.json
./bin/ara298 grafico assets/grafico.svg
./bin/ara298 serve   # http://127.0.0.1:2980
make check
```

## API JSON

- `GET /api/health` → `{"ok":true,"agente":"ara298","porta":2980}`
- `GET /api/demo` → análise da caixa fictícia
- `POST /api/analisar` → corpo no formato de `exemplo/cartas.json`

## Testes

`cargo test` cobre núcleo, fila, mascaramento, JSON, gráfico/página e servidor (health/demo/POST/página).

## Privacidade

Nada sai da máquina: o agente não envia cartas nem mensagens — ele só organiza a sua caixa. Endereços e segredos nas observações são mascarados na saída.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
