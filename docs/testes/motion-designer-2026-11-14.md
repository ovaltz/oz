# Teste de motion designer — OZ Vídeo (14/11/2026)

**Como foi testado:** executável já gerado (`target/release/oz-video.exe`), sem compilar. Abri com
`--exemplo`, `--abrir-motion`, `--abrir-motion --efeitos-demo`, `--abrir-motion --camada-demo` e
`--abrir-motion --ia-motion-demo --ia-motion-janela`, com print só da janela. **Não tive mouse e
teclado no app** nesta rodada: arrastar, caixa de seleção, Ctrl+A/D, setas e Delete foram
conferidos pela leitura do código, não na mão. Contagem de cliques abaixo é estimada pela tela.

Prints: `docs/testes/img/md-abrirmotion.png`, `md-abrirmotion_efeitosdemo.png`,
`md-abrirmotion_camadademo.png`, `md-abrirmotion_iamotiondemo_iamotionjanela.png`, `md-exemplo.png`.

## 1. Funciona bem

- **Hierarquia nova resolveu o "terminal com botões".** Trilho de ferramentas à esquerda, três
  painéis separados (Elementos/Efeitos · prévia · Propriedades/Efeitos/Camada) e timeline embaixo.
  Lê como After + CapCut. (`md-abrirmotion.png`)
- **Contexto do motion dentro do vídeo:** a timeline do motion mostra a faixa de vídeo e áudio
  embaixo com a janela do motion destacada. Isso o After não faz bem (pré-comp é cega ao vídeo).
- **Entradas prontas em botão** (Subir, Escala, Deslizar, Aparecer, Revelar, Glitch): fluxo CapCut,
  um clique. Ótimo para o usuário leigo.
- **Texto por palavra** (chips "Texto inteiro / Built / with / EffectCraft"): é o embrião de um
  animador de texto. Muito bom.
- **Catálogo de efeitos por categoria com contagem e busca**, e efeitos empilhados com liga/desliga
  e "…" por efeito, igual ao Effect Controls. (`md-abrirmotion_efeitosdemo.png`)
- **Painel Camada** cobre o essencial do After: mesclagem, pai, recorte por outro elemento (track
  matte), desfoque de movimento, camada de ajuste, solo, guia. Nomes em português claro.
  (`md-abrirmotion_camadademo.png`)
- **Criar com IA** devolve camadas com nomes certos ("Função", "Nome", "Tarja", "Grupo") e
  keyframes editáveis. Era exatamente o pedido: nada travado.
- **Alinhar** com "Seleção / Vídeo" (alinhar ao grupo ou ao quadro), como no Illustrator.

## 2. Trava o trabalho

> Sem mouse não consegui reproduzir bugs de interação; os itens abaixo são o que se vê nas telas.

### T1. Texto do inspetor estoura o painel da direita
- **Passos:** `--abrir-motion`, selecionar o texto.
- **Esperado:** campo Texto, Fonte e peso cabendo no painel.
- **Obtido:** a caixa de texto e o seletor "SemiBold" passam da borda direita do painel (cortados).
  Mesmo na janela de 1440 px. Print `md-abrirmotion.png`.

### T2. Rótulos dos controles de efeito cortados e em inglês
- **Passos:** `--abrir-motion --efeitos-demo`, aba Efeitos à direita.
- **Obtido:** "Blur Dimensi…", "Glow Based…", "Composite O…", "Glow Operati…", "Color Loopin…";
  nomes "Gaussian Blur (Legacy)", "Glow" em inglês, enquanto o catálogo à esquerda está em
  português ("Desfoque e nitidez"). Quem não sabe After não entende. Print
  `md-abrirmotion_efeitosdemo.png`.
- **Esperado:** nome traduzido (com o original no tooltip) e coluna de rótulo que quebra linha ou
  aumenta.

### T3. Alças de seleção cobrem o texto na prévia
- **Obtido:** em 33% as alças de canto ficam em cima das letras ("uilt with EffectCraf"); a caixa
  de seleção é do tamanho do texto, sem respiro. Não dá para ler o que se edita. Print
  `md-abrirmotion.png`.
- **Esperado:** caixa com alguns pixels de folga e alças pequenas, como no Illustrator.

### T4. Não há como ver nem editar a curva entre keyframes
- Na timeline os keyframes são só losangos iguais; não dá para saber qual tem ease. A suavização
  é escolhida em 4 botões (Ease out / Ease in / In-out / Linear) sem alça de influência.
- Sem editor de curva, nenhum preset fica com cara de pack profissional (o "chega macio" é o que
  separa um preset bom de um amador).

### T5. Barra da camada no motion não apara (in/out)
- Pelo código, aparar pela borda existe para clipes da timeline principal (`edicao::aparar`), não
  para elementos do motion: todas as barras ocupam 0–96 f. Sem in/out por camada não dá para
  escalonar nem fazer saídas em tempos diferentes.

### T6. Faixa de propriedade só mostra a que tem keyframe
- Abaixo do elemento aparece "Opacidade", mas não há como abrir as outras propriedades na
  timeline (o "U"/twirl do After). Para animar Escala é preciso ir ao inspetor.

### T7. Ferramentas desabilitadas sem explicação
- Navalha e Recorte aparecem apagadas no trilho dentro do motion, sem dica de por quê.

## 3. Comparação nos fluxos principais

| Fluxo | After / Illustrator / Photoshop / CapCut | OZ Vídeo hoje | Nota |
|---|---|---|---|
| **Tarja animada do zero** | After: forma + texto, 2 keyframes de posição, ease (F9), pré-comp. ~15 ações. CapCut: escolhe template de texto, troca texto. ~3 ações. | Forma (trilho) + desenho + Texto + digitar + "Deslizar" em cada um. ~8 cliques. Bom. Falta escalonar o texto 3 f depois da tarja (sem aparar/deslocar barra fácil) e máscara para "revelar de dentro da tarja". | Meio do caminho entre CapCut e After; trava no acabamento. |
| **Texto entrando** | After: animador de texto com seletor de intervalo (letra a letra). CapCut: animação "In" por letra. | "Subir/Aparecer" anima o texto inteiro; palavras podem ser escolhidas, mas não há escalonar automático letra/palavra. | Falta o animador. |
| **Aplicar e ajustar efeito** | After: arrasta do Effects & Presets, ajusta no Effect Controls, cronômetro por propriedade. | Dois cliques no catálogo aplica; controles com losango de keyframe por propriedade. Igual ao After. | Bom; problema é tradução/rótulos (T2). |
| **Vários elementos** | Illustrator: caixa de seleção, Shift, alinhar/distribuir. After: selecionar camadas, P/S/R, parent. | Seleção múltipla, caixa, grupo, alinhar, Ctrl+A/D, Delete (pelo código). Pai por menu. | Bom; falta pick whip e distribuir com espaçamento fixo. |
| **Preset + trocar cor** | Animation Composer: arrasta preset, painel com "cor principal / secundária". CapCut: toca no texto, aba cor. | Presets existem e o inspetor tem "CORES", mas a cor fica por elemento; não há "cor do preset" única. | Falta o controle mestre (nível rápido). |

## 4. Sugestões por prioridade

### Prioridade 1 — destrava o trabalho
1. **Aparar in/out das barras do motion e arrastar a barra inteira no tempo** (After: Alt+[ / ];
   CapCut: puxar a borda). Base para escalonar e saídas.
2. **Editor de curva simples** abaixo da timeline: gráfico de velocidade com alça de influência
   por keyframe e os 4 presets atuais como atalho (After: Graph Editor; Animation Composer: "Ease"
   com slider único de 0–100%). Ícone do keyframe muda conforme o ease (losango = linear, ampulheta
   = ease), como no After.
3. **Corrigir o inspetor** (T1/T2): campos com largura do painel, rótulo em português com o nome
   do After no tooltip.
4. **Folga e alças menores na caixa de seleção** (T3) — Illustrator.

### Prioridade 2 — economiza muitos cliques
5. **Escalonar**: com vários elementos selecionados, "Escalonar 2/3/4 quadros" (After:
   Sequence Layers; Animation Composer: offset automático).
6. **Animador de texto** por letra/palavra/linha com atraso e direção, reaproveitando os chips de
   palavra (After: Text Animator + Range Selector; CapCut: "In" por letra).
7. **Cores do preset**: 2–3 cores mestras no topo do inspetor quando um preset é aberto
   (Animation Composer: controles do preset; After: Essential Graphics).
8. **Pick whip no Pai e no Recorte** (arrastar até a camada na lista ou timeline) — After.
9. **Twirl de propriedades na timeline** (mostrar Posição/Escala/Rotação/Opacidade com
   cronômetro), mais atalhos P/S/R/T/U — After.
10. **Arrastar efeito do catálogo** para a prévia/elemento, além do duplo clique — After/CapCut.

### Prioridade 3 — acabamento
11. Barra da timeline e inspetor em cartões como no protótipo v2 (já planejado).
12. Dica no hover das ferramentas apagadas (T7).
13. Contorno/sombra de texto como botão rápido para legibilidade em celular — CapCut.
14. Snap visual (linhas magenta) ao mover na prévia — Illustrator/Photoshop Smart Guides.

## 5. O que falta de ferramenta para preset profissional

- **Máscaras** (retângulo, elipse, caneta) com contorno suave, expansão e animação do caminho;
  é o "revelar de dentro da tarja". (After: Masks; não achei nada no código.)
- **Editor de curvas** de velocidade/valor com alças (ver sugestão 2).
- **Animadores de texto** com seletor de intervalo (início/fim/deslocamento), por letra, palavra e
  linha.
- **Aparar camada** (in/out) e **deslizar** no tempo dentro do motion.
- **Escalonar** automático (sequence layers / offset).
- **Trim Paths** em formas e traço animado (linhas que se desenham) — After.
- **Repetidor** de forma e **arredondar cantos** animáveis — After Shape Layers.
- **Controle de cor mestre / Essential Graphics** para o nível rápido do preset.
- **Expressões leves**: wiggle, loopOut e "ligar propriedade a outra" (os Controles de expressão
  já aparecem no catálogo, falta o vínculo).
- **Movimento de câmera / 3D simples** (ao menos Z e perspectiva) para vinhetas.
- **Áreas seguras 9:16 e 1:1** visíveis na prévia com troca rápida de formato, para testar o mesmo
  preset nos três formatos.
- **Pré-visualização do preset em miniatura animada** na aba Presets (Animation Composer).
