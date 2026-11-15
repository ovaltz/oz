# Acabamento rodada 2 — OZ Vídeo (o que mudou depois da 0.1.16)

Escopo: `git diff 48408cb..HEAD`. Telas tiradas só da janela (1440x900):
- **A** = `--abrir-motion --abrir-camada --espaco=Edição` (timeline do motion)
- **B** = `--musica --espaco=Edição` (timeline de edição com áudio)
- **C** = `--exemplo`

Nenhum código foi alterado.

## Impeccable (visual)

| # | Problema | Tela | Correção concreta | Tamanho |
|---|---|---|---|---|
| I1 | A curva do valor na linha da propriedade fica achatada e quase invisível (linha com ~18 px de altura, branco a 35%). Em Posição/Escala, que são as que mais animam, mal dá para ver. | A | Aumentar o alfa para ~140 e a espessura para 1.3; deixar 2 px de folga em cima e embaixo; desenhar um fundo bem leve (branco 4%) só no trecho entre os keys, para o olho achar a curva. | Rápido |
| I2 | A curva é normalizada trecho a trecho (mín–máx de cada par de keys). Dois trechos com tamanhos de mudança diferentes ficam com a mesma altura, e um trecho parado (valor igual) vira linha no fundo, parecendo "caiu a zero". | A | Normalizar pela faixa da propriedade inteira (todos os keys); trecho constante desenhar no meio da linha, tracejado. | Rápido |
| I3 | Em Posição (X,Y) a curva usa a distância até a origem (`sqrt(x²+y²)`): um movimento só na horizontal pode aparecer como subida, descida ou nada. Engana. | A | Para XY desenhar a velocidade (como o After faz no gráfico de velocidade) ou duas linhas finas X e Y em tons de cinza diferentes. | Grande |
| I4 | Valores em cinza ficaram bons, mas agora valor e nome da propriedade têm quase o mesmo peso; a coluna perde o "nome à esquerda, número à direita". | A | Nome em `TEXTO_2`, valor em `TEXTO` com fonte mono (já é mono) — ou inverter: valor um degrau mais claro que o nome. Só número animado em branco cheio. | Rápido |
| I5 | Nome do clipe no alto: a faixa do nome encosta no canto arredondado e corta na trilha A2 (o nome "Ambient_Score.wav" sai pela borda de baixo da área visível). Nos clipes de áudio curtos, a etiqueta cobre a linha de volume quando o volume está alto (perto do topo). | B | Posição `top + 3`, `left + 6` respeitando o raio; quando a linha de volume estiver a menos de 14 px do topo, deixar a etiqueta com fundo mais opaco e a linha passar por baixo dela (desenhar o nome por último). | Rápido |
| I6 | Cantos: clipes com raio 6 e botões da barra de ferramentas com raio 8 fogem da regra "cantos pouco arredondados" (o resto do app usa ~3–4). | B, A | Raio 4 nos clipes, 5 nos quadros da barra de ferramentas; etiqueta do nome com 2. | Rápido |
| I7 | Visor maior: o painel da esquerda a 18% corta o nome da camada ("Built with EffectCraft" encosta na borda) e as entradas prontas ficam apertadas. O visor ganhou pouco, porque a prévia continua com margem grande em volta. | A, C | Voltar o painel esquerdo para ~19–20% e tirar o espaço do lado direito (Propriedades a ~20%); reduzir a margem interna do visor (a imagem pode ir a ~95% do espaço). Cortar nomes longos com "…" no painel. | Rápido |
| I8 | Menu do botão direito: rótulos longos e técnicos ("Tremor (wiggle) liga/desliga", "Pré-compor (juntar as escolhidas)") e sem mostrar se o tremor está ligado. | A | Rótulos curtos: "Pré-compor", "Tremor" com marca ✓ desenhada quando ligado, "Traço que se desenha". Explicação vai no tooltip. "Traço" desabilitado (cinza) em camada que não é forma, em vez de avisar depois do clique. | Rápido |
| I9 | F9 e U não aparecem em nenhum lugar (menu, tooltip da curva só cita F9). | A | Mostrar "F9" no item de suavizar do menu e "U" num item "Mostrar animadas" do menu da timeline; colocar na Ajuda > Atalhos. | Rápido |

## Emil (micro-interações)

| Antes | Depois | Por quê | Tamanho |
| --- | --- | --- | --- |
| Botão da barra afunda 1,5 px na hora e volta na hora | Encolher ~3% (0.97) com `ctx.animate_bool_with_time(id, apertado, 0.10)` e soltar em ~0.16 s | Retorno de clique precisa existir, mas um "salto" de 1,5 px sem curva parece tremido; o encolher suave é o padrão | Rápido |
| Alças/linha de volume aparecem e somem de uma vez (alfa 70 → 220) ao passar o mouse | Fade de ~120 ms com `animate_bool_with_time`, só na opacidade | Hover acontece dezenas de vezes por minuto: animar só a cor, curto, sem mover | Rápido |
| Área de "perto" é o clipe +4 px; passar a timeline em diagonal faz as alças piscarem clipe a clipe | Manter o clipe "quente" por ~150 ms depois que o mouse sai (ou só no clipe selecionado + o do cursor) | Evita pisca-pisca ao varrer a timeline | Rápido |
| F9 suaviza sem nenhum sinal visível | Losango do key muda de forma (losango → ampulheta, como no After) e aviso curto "Suavizado (3 keys)" sem animação | Ação de teclado não anima, mas precisa confirmar que funcionou | Rápido |
| U fecha tudo se houver qualquer camada aberta (inclusive aberta à mão) | U alterna entre "só animadas" e "fechadas"; se o aberto atual ≠ animadas, U primeiro mostra só as animadas | Comportamento do After; hoje o primeiro U pode parecer que não fez nada | Rápido |
| Clique na curva pula cursor e troca a aba à direita sem destaque | Destacar o trecho clicado (linha branca cheia) enquanto o editor de curva estiver aberto | Liga o clique ao painel que mudou longe dali | Rápido |
| Pré-compor cria sempre "Grupo" | Abrir o nome já selecionado para editar logo depois de criar | Evita vários "Grupo" iguais; padrão do After | Grande (precisa campo de renomear na hora) |
| Tremor liga com valores fixos (2/s, 25 px) sem onde mexer | Mostrar "Tremor: 2×/s · 25 px" no painel Aparência com dois campos | Ferramenta sem controle vira surpresa | Grande |

## Prioridade

1. I2/I3 — curva que engana (normalização e XY).
2. I1 + Emil "destacar trecho" — curva legível.
3. I8/I9 — menu curto, estado do tremor, atalhos à mostra.
4. Emil botão que afunda e fade das alças (animação curta).
5. I5/I6/I7 — etiqueta do clipe, raios menores, proporção do visor.
