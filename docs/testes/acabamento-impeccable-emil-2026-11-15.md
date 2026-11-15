# Acabamento visual: OZ Vídeo antes da 0.1.16 (15/11)

Como foi feito: build de debug (`cargo build -p oz-video`), prints só da janela, 1440x900, com `--exemplo`, `--abrir-motion --abrir-camada`, `--musica`, `--presets` e `"--espaco=Ferramentas em cima"`. Os critérios vêm das skills impeccable (modo "Operate": ferramenta de trabalho) e emil-design-eng, aplicados a um app desktop em egui. O código não foi alterado.

Legenda: **R** = correção rápida (uma constante ou poucas linhas), **G** = correção grande (mexe no layout ou em vários lugares).

## Impeccable (visual)

| # | Tela | O que está errado | Correção | Tam. |
|---|------|------|------|------|
| 1 | Espaço padrão (`--exemplo`) | O visor fica espremido numa coluna de 330 px à direita, centralizado na altura e com uns 300 px vazios em cima e embaixo. Ao mesmo tempo, o painel Propriedades (500 px) mostra só "Selecione um clipe.". A imagem, que é o que mais importa num editor, está menor que um painel vazio. | No espaço padrão, colocar o visor no centro (como em "Ferramentas em cima", que ficou bem melhor) e Propriedades à direita com cerca de 300 px. Se for manter esse arranjo, alinhar o visor ao topo da coluna e dar a ele pelo menos 45% da largura. | G |
| 2 | Transporte do visor (espaço padrão) | O tempo final e o botão de 1/4 passam da borda direita: aparece um caractere cortado em x≈1428. | Quando a coluna tiver menos de ~420 px, quebrar o transporte em 2 linhas (o mesmo recurso do "visor estreito em 2 linhas" da 0.1.14) ou esconder o tempo total. Testar em 1440 e em 1280 px. | R |
| 3 | Categorias da esquerda em coluna estreita ("Ferramentas em cima") | Os rótulos se sobrepõem: "Transições" encosta em "Legendas" e a fonte cai para ~9 px. | Abaixo de ~64 px por categoria, mostrar só o ícone e o nome na dica (tooltip). Se o rótulo continuar, usar no mínimo 11 px e cortar com "…". | R |
| 4 | Timeline do motion: linha da camada | O seletor "Nenhum" (Pai) fica cortado pela divisória da coluna (a seta encosta na borda) e "Normal"/"Nenhum" usam alturas e cantos diferentes dos outros controles. | Reservar 8 px de margem à direita na coluna dos nomes; os dois combos com a mesma altura de 20 px, raio de 3 px e largura fixa (Mesclagem 76 px, Pai 92 px). | R |
| 5 | Barra de ferramentas vertical | Faca, recorte, caneta e mais 3 ícones aparecem apagados (desativados) com quase o mesmo cinza dos ativos, e não dá para saber se estão bloqueados ou se é só estilo. O grupo de baixo (legendas, estrela...) mistura ferramentas com atalhos de painel. | Ativo = cinza 90%, normal = 65%, desativado = 30% e sem hover. Separar com uma divisória de 1 px e 8 px de espaço o grupo "ferramentas" do grupo "painéis". | R |
| 6 | Timeline: clipes de áudio | As alças de volume e fade, os triângulos da forma de onda e as hachuras das transições se sobrepõem ao nome do clipe ("Aurora_Timel…" fica coberto pela hachura). O texto disputa espaço com 4 desenhos diferentes. | Nome numa faixa própria de 14 px no topo do clipe, com fundo de 60% de opacidade. As alças só aparecem no hover do clipe ou no clipe selecionado. Hachura com 40% de opacidade. | G |
| 7 | Cartões de Presets de legenda (aba Camadas) | A segunda fileira ("Neon", "Uma_") aparece cortada pela borda do painel, o que parece erro. | Mostrar fileiras inteiras (2 ou 4 cartões) ou um degradê de 16 px na borda indicando rolagem. | R |
| 8 | Tipografia geral | Há 3 estilos de rótulo competindo: MAIÚSCULO mono (CAMADAS, PROPRIEDADES, TIMELINE), mono para valores (00:00:06:00) e sans. O mono maiúsculo aparece também nos tipos (MOTION, VÍDEO) dentro das listas, o que pesa. | Mono maiúsculo só para títulos de seção (10–11 px, cinza 50%). Tipos da lista em sans 11 px, cinza 45%. Valores numéricos continuam em mono. | R |
| 9 | Cor | Os valores do motion (Posição 440, 914 / 100%) estão em azul, a única cor fora de cinza na interface, e isso não está nas regras da marca (tons de cinza). | Valores editáveis em cinza 90% com sublinhado pontilhado no hover. A cor fica só para os marcadores e a mídia. | R |
| 10 | Topo | O chip "Exemplo • 1920×1080 · 23,976 FPS" centralizado não se alinha com nenhuma coluna abaixo. "IA" e "Analisar" têm alturas diferentes de "Exportar". | Todos os botões do topo com 28 px de altura e raio de 4 px. Chip alinhado à esquerda do visor ou com a mesma altura. | R |
| 11 | Espaçamentos | Os painéis usam padding de 12 px, a timeline 10 px e os cabeçalhos 8–14 px. A distância entre os painéis (8 px) e a margem da janela (10 px) também não batem. | Adotar uma escala única: 4/8/12/16. Painéis com 12 px, gap de 8 px e margem externa de 8 px. | R |
| 12 | Cantos | Os chips 16:9 / + 9:16 / + 1:1 e "Vídeo completo / Só motion" estão bem arredondados (≈6–8 px), destoando dos painéis (≈4 px). | Raio único de 3–4 px para chips, botões e combos. O botão Play redondo pode ser exceção. | R |

Não pude abrir sem o mouse: o OZ Encoder (precisa de arquivos reais) e a janela Script. Vale aplicar a eles os itens 8, 10, 11 e 12, que são regras gerais.

## Emil (interação)

| Antes | Depois | Por quê |
| --- | --- | --- |
| A alça de volume/fade aparece sempre e compete com o arraste do clipe | Aparece no hover do clipe (sem animação) e o cursor muda para ↕ / ↔ em cima dela | A pessoa precisa saber o que vai arrastar antes de clicar |
| Ao arrastar o volume, não dá para ler o valor | Uma etiqueta "-6,0 dB" ou "0,8 s" segue o cursor durante o arraste e some ao soltar | Retorno imediato em cada ajuste fino |
| Arrastar o painel: o encaixe aparece de repente | Destaque do encaixe com opacidade 0→1 em ~120 ms (só a opacidade, sem mexer no tamanho) | A mudança fica perceptível sem atrasar |
| A setinha do motion (Transformar/Camada/Efeitos) abre na hora | Continua instantânea, só girando a seta em ~120 ms | É usada dezenas de vezes por hora: abrir não pode ter animação |
| Botões das trilhas (olho, cadeado, alto-falante) mudam só o ícone | Desligado = ícone riscado + nome da trilha em 40% + clipes da trilha em 50% | O estado precisa aparecer na trilha, não só no botão |
| Botões sem estado de pressionado | Escurecer o fundo em 6% enquanto o botão está pressionado (egui não escala, então a cor faz o papel do `scale(0.97)`) | Confirma que o clique foi registrado |
| O nome do clipe de vídeo só aparece ao parar o mouse (0.1.15) | Dica com ~400 ms no primeiro clipe e instantânea nos seguintes enquanto o mouse continua na timeline | É a regra dos tooltips: atraso só na primeira vez |
| O menu do botão direito sai sem indicar o item sob o mouse | Hover com fundo cinza 12% em toda a linha, ícone à esquerda e atalho (Ctrl+B) alinhado à direita em cinza 50% | Leitura rápida e ensina o atalho |
| Foco do teclado invisível nos campos e combos | Contorno de 1 px em cinza 80% nos campos e combos com foco | Fluxo por teclado (Tab) num app de criação |
| Os atalhos de teclado (Ctrl+B, Ctrl+W) | Sem nenhuma animação (manter) | Ações de teclado nunca animam |
| Zoom da timeline pelo slider pula | Manter o ponto sob o cursor/agulha fixo ao dar zoom | Sem isso, a pessoa perde o lugar onde estava |

## Prioridade sugerida para a 0.1.16
1. Visor maior / reorganizar o espaço padrão (#1)
2. Transporte cortado (#2) e rótulos sobrepostos (#3)
3. Clipe de áudio menos poluído + alças no hover com valor no arraste (#6 + Emil)
4. Combos do motion cortados (#4)
5. Estados de ativo, desativado e pressionado consistentes na barra de ferramentas e nos botões (#5 + Emil)
