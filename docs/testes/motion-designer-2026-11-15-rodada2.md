# Motion designer: rodada 2 (depois da 0.1.16), 15/11/2026

Escopo: só `48408cb..HEAD` (commits 87edf20 e 901372b). Testado com `target\debug\oz-video.exe`
(`--abrir-motion --abrir-camada "--espaco=Edição"`, `--musica "--espaco=Edição"`, `--exemplo`), print
só da janela, fechado pelo Id. Atalhos e menu de botão direito foram avaliados pelo código e pelos
testes (não dava para apertar teclas sem mexer no mouse/teclado do usuário).

## O que ficou bom

- **Visor maior**: com 18% à esquerda e 77% na divisão do lado direito, a prévia ganhou respiro e os painéis
  laterais continuam legíveis em 1440x900.
- **Valores em cinza** (TEXTO_2) na lista de propriedades: a leitura ficou mais calma, parecida com o After.
  O azul antigo brigava com os keyframes.
- **Curva na linha da propriedade**: na Opacidade dá para ver o S da curva entre os dois keyframes. É um
  "graph editor de bolso" muito bom para conferir easing sem abrir nada. O clique no trecho leva o cursor
  para o primeiro keyframe e abre Aparência, fluxo certo.
- **F9 / Shift+F9 / Ctrl+Shift+F9**: mesma memória muscular do After. Bom o fallback (sem keyframe escolhido,
  suaviza o que está no cursor da camada escolhida). Não dispara com texto sendo digitado.
- **Áudio**: com o clipe escolhido as alças aparecem; nos outros clipes a linha de volume fica fraca (alfa 70)
  e as bolinhas somem. A timeline ficou bem mais limpa. Nome no alto do clipe deixa a onda livre.
- **Botões que afundam** (1,5 px): retorno discreto e correto, sem animação exagerada.
- **Tremor e Traço que se desenha** com valores padrão sensatos (2x/s, 25 px; 0 a 100% em 1 s). O Traço avisa
  quando a camada não é forma.

## Problemas por gravidade

### Alta

1. **Curva de Posição mede a distância até o canto (0,0), não o progresso do movimento.** Em
   `camadas_timeline.rs` o valor XY vira `sqrt(x²+y²)`. Um movimento de (1600,100) para (100,1600), ou uma
   ida e volta, desenha uma curva que não tem nada a ver com o easing (pode até aparecer "vale" no meio).
   Sugestão: para XY, desenhar o **progresso** (distância percorrida desde o keyframe A dividida pela distância
   total A→B), igual ao gráfico de velocidade/valor do After. Fica sempre de 0 a 1 e mostra o easing de verdade.
2. **Tremor apaga qualquer expressão que já existir na Posição.** `tremor()` só reconhece `wiggle(a, b)` puro;
   se a posição tiver outra expressão (ou `wiggle(2,25)+[0,10]`), o liga/desliga entende "não tem" e grava
   por cima, sem aviso. Sugestão: se houver expressão que não é tremor, avisar ("a posição já tem expressão")
   e não mexer; e no menu mostrar "Tirar tremor" quando estiver ligado.

### Média

3. **Traço que se desenha empilha.** Cada clique soma mais um Trim Paths no conteúdo; dois cliques = dois trims
   multiplicando o efeito. Sugestão: se já existir um trim criado por ele, trocar os keyframes em vez de
   adicionar; e começar no **cursor** (não no início da camada), que é como o motion designer trabalha.
4. **Tremor e traço sem ajuste depois.** 2x/s e 25 px e 1 s são bons padrões, mas não há onde mudar (nem
   aparece na lista de propriedades). Sugestão: mostrar "Tremor: 2 /s · 25 px" e "Traço: 1 s" como linhas
   editáveis na camada, com scrub nos números.
5. **U fecha tudo se algo estiver aberto.** No After, U mostra as animadas da(s) camada(s) escolhida(s); aqui é
   global e, se o usuário abriu uma camada à mão, o primeiro U fecha em vez de abrir. Sugestão: com camada
   escolhida, U age só nela; sem escolha, todas; e alternar comparando com o conjunto "animadas", não com
   "vazio/não vazio".
6. **Pré-compor sempre chama "Grupo".** Com várias pré-composições fica Grupo, Grupo, Grupo. Sugestão: pedir
   nome (campo já focado, Enter confirma) ou numerar "Grupo 2", "Grupo 3".

### Baixa

7. **Curva normalizada por trecho**: cada trecho usa a própria escala, então uma subida de 1% parece igual a uma
   de 100%. Para conferir easing está ok; vale um traço mais fraco quando a variação for mínima.
8. **Trecho curto (< 8 px) não tem curva nem clique**: em zoom aberto keyframes próximos ficam sem atalho para o
   editor. Aceitável; só documentar no tooltip.
9. **Faixa A2 no layout padrão** ficou cortada embaixo no print com música (nome "Ambient_Score.wav" sobre a
   borda). Visor maior roubou altura útil da timeline em telas de 900 px; conferir altura mínima da trilha.
10. **Tooltip "F9 suaviza"** não fala de Shift/Ctrl. Sugestão: "F9 suaviza · Shift+F9 entrada · Ctrl+Shift+F9 saída".

## Prioridades antes de publicar a 0.1.17

1. Corrigir a curva de Posição para mostrar progresso (item 1).
2. Tremor não pode sobrescrever expressão existente (item 2).
3. Traço que se desenha sem empilhar e começando no cursor (item 3).
4. U agindo na camada escolhida, como no After (item 5).
5. Conferir a altura da timeline no layout padrão em 1440x900 (item 9).
