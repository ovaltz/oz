# Ideia: app de cortes alimentado pelo OZ Live

> **Em debate, nada decidido** (conversa com o dono, 27/10/2026).
> Inspirado no estudo do SupoClip (`docs/estudos/supoclip.md`).

## O que o dono descreveu

- Um **produto próprio para cortes** (o dono ainda vai pensar onde encaixa).
- **Podcast e entrevista:** o app acha os momentos pela fala, como o SupoClip.
- **Live de jogo:** a fala não basta; o app usa os **relatórios do OZ Live**.
- **Edição simples** no app de cortes; **edição pesada** no OZ Vídeo, por um
  arquivo que o OZ Vídeo abre e edita (`.ozvideo`).

## O que o relatório do OZ Live marca (com a hora exata)

- Momentos de grande movimentação no chat.
- Doações, combos de doação e Live Pix.
- Marcação por comando `!clipe` ou quando alguém escreve "clipa" no chat.

## Como a análise funcionaria (proposta da IA)

As marcações são de momentos que já passaram: o app olha minutos antes e
depois de cada uma.

1. **Janela por tipo de marcação** (valores iniciais, a ajustar com lives reais):
   - `!clipe` / "clipa": o momento está **antes** (uns 10 s a 1 min).
   - Chat agitado: **antes** (uns 5 a 30 s).
   - Doação, combo, Live Pix: o bom costuma ser **depois** (a reação do streamer).
   - Somar o atraso da transmissão (5 a 15 s entre streamer e público).
2. **Juntar marcações próximas** num momento só; mais sinais = momento mais
   forte. Ordena por fato medido (quantas pessoas reagiram), sem "nota de
   viralidade" (decisão de 20/10).
3. **Achar começo e fim exatos** na janela: volume do streamer (grito, risada)
   e do jogo, o que o streamer fala (transcrição), a curva do chat. Começa num
   ponto calmo antes (contexto) e termina quando a reação acalma.
4. **Lista de momentos** para a pessoa aprovar/descartar, ajuste simples,
   exportar `.ozvideo` já em 9:16 com legenda.

## Caminhos

- **A (recomendado pela IA):** app OZ próprio, do zero, com as ideias do
  estudo. Código e marca nossos, sem internet, Windows, reaproveita o OZ Vídeo.
- **B:** partir do código do SupoClip. Mais rápido, mas o app inteiro precisa
  ser de código aberto (AGPL), depende de nuvem/servidor (custo fixo) e é
  Python + site. Não pode usar o nome "SupoClip" (marca de outra pessoa).

O arquivo `.ozvideo` ligando os dois apps não "contamina" o OZ Vídeo em
nenhum dos caminhos: são programas separados.

## Perguntas em aberto para o dono

- O app novo é o **OZ Clips** ou outro produto? Nome?
- O vídeo vem de onde: o **OZ Live grava** ou a pessoa usa o **VOD** da
  Twitch/YouTube? (No VOD, o horário precisa bater com o tempo do vídeo.)
- A hora no relatório é o **relógio do PC** ou o **tempo da live**?
- Caminho A ou B?
