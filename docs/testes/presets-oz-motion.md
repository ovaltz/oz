# Pack OZ Motion — fichas dos presets (14/11/2026)

Pack embutido, gerado em código em `crates/oz-video/src/presets_motion.rs` e gravado por
`packs::garantir_embutido` em `%APPDATA%\oz-video\packs\OZ Motion\` (recriado se faltar; fica logo
depois do OZ Básico na lista). Full HD 1920×1080, 30 fps. Tempos em quadros (q); F = fim do motion.
Curvas pela seção 3 do repertório (Bézier gravada nos keyframes, editável no editor de curva).

Cores: branco, preto, cinza e um acento âmbar (#F5A623 aprox.); fonte Inter (troca no painel).
Recortes (track matte) são camadas escondidas com nome "Recorte…": continuam editáveis.

Imagens de conferência (meia resolução, sobre xadrez): `C:\jtmp\presets\<Nome> - entrada.png`
(quadro 3), `<Nome> - meio.png` e `<Nome> - q8.png`. Para refazer:
`cargo test -p oz-video presets_png -- --ignored` (variáveis opcionais `OZ_PRESET=Nome`,
`OZ_QUADROS=8,20`).

| # | Nome | Tipo | Duração | Camadas | Editável (rápido) | Observações |
|---|---|---|---|---|---|---|
| 1 | Linha Firme | Título | 4 s; in 15 q / out 10 q | Título | texto, fonte, cor, sombra | Y +40→0 Chegada; sai Y −20 + fade (Saída). Sombra suave para ler em qualquer vídeo. |
| 2 | Foco Lento | Título cinematográfico | 4 s; in 30 q / out 18 q | Título (+ Desfoque gaussiano) | texto, fonte, cor, intensidade do desfoque (efeito) | desfoque 30→0, escala 108→100, Suave; saída desfoque →15 + fade. Tracking 40 fixo (não anima: falta tracking animável). |
| 3b | Degraus | Título de 3 linhas | 4 s; in 18 q + 3 q por linha / out 12 q | Linha 1–3, Recorte 1–3 | texto de cada linha, fonte, cor | cada linha sobe 130% da altura de dentro do próprio recorte (Expo saída); sai para cima em ordem reversa, 2 q entre linhas. Mudar o nº de linhas = duplicar linha + recorte. |
| 3 | Corte de Luz | Título herói | 4 s; in 15 q + brilho 12→30 / out 10 q | Título, Recorte, Brilho, Letras do brilho | texto (trocar também em "Letras do brilho"), cor do título, cor do brilho | texto sobe de trás da linha (Chegada forte); faixa de luz desfocada em modo Adicionar atravessa só as letras. Título em cinza-claro de propósito: luz aditiva sobre branco puro não aparece. |
| 4 | Estalo | Título enérgico | 3 s; in 14 q / out 8 q | Título | texto, cor, contorno, mola (editor de curva) | escala 0→100 com **mola** (passa ~11% no q 5 e assenta no q 14); rotação −6°→0; desfoque de movimento ligado; sai encolhendo a 80%. Âncora no meio das letras. |
| 5 | Fita | Tarja | 5 s; in 16–19 q / out 11–15 q | Barra, Recorte da barra, Acento, Nome, Cargo | nome, cargo, cor da barra/acento | barra abre da esquerda (Gaveta, âncora na ponta); nome +4 q e cargo +7 q deslizam 30 px dentro da barra; saída reversa (cargo, nome +2, barra +4). Lado direito: falta espelhar (ver abaixo). |
| 6 | Bloco Duplo | Tarja | 5 s; in 18–19 q / out 12 q | Bloco A, Bloco B, Recorte A, Recorte B, Nome, Cargo | textos, 2 cores | bloco A 0→10, bloco B 3→13 (escala X, Gaveta); textos sobem de dentro dos blocos (Chegada forte); saída: textos descem, blocos recolhem. |
| 7 | Selo Redondo | Tarja com avatar | 5 s; in 20–23 q / out 8–16 q | Círculo, Foto, Iniciais, Barra, Nome, Cargo | iniciais, nome, cargo, cor do anel | círculo 0→100 com **mola** (14 q); Foto e Iniciais têm o Círculo como pai; barra pílula abre 6→16; textos sobem 10→20 e 13→23. Para foto real: pôr a imagem e usar "Foto" como recorte. |
| 10 | Marca-Texto | Ênfase | 3 s; in 10 q / out 6 q | Marca, Palavra | texto, cor e altura da marca | marca cresce da esquerda (Chegada) em modo Multiplicar; texto escuro. Largura da marca fixa (1040 px): ajustar se o texto mudar muito. |
| 11 | Batida | Ênfase | 2 s; 2 pulsos de 12 q | Destaque | texto, intensidade (108%) | 100→108→100 (Seno), pulsos em 0 e 30 q; para repetir, copiar os 3 keys. Âncora no meio das letras. |
| 14 | Cortina Viva | Transição de forma | 30 q (1 s) | Faixa 1–3 | cores das faixas | 3 faixas atravessam a tela escalonadas 2 q (Expo entra/sai), cobrem a tela inteira juntas entre q 13 e 17 — o corte A/B vai no q 15. Atravessar a tela sem key intermediário é proposital (é cortina). Desfoque de movimento ligado. |
| 15 | Assinatura | Vinheta de logo | 75 q (2,5 s) | Fundo, Linha, Logo, Palavra 1, Palavra 2, Brilho, Recorte do brilho, Grupo (nulo) | logo (trocar a forma pela arte), textos, 2 cores | fundo 105→100; linha 6→24; logo 80→100 + desfoque 20→0 (Suave); palavras +3 q; brilho 40→55 só no logo; saída 63→75 fade + Grupo 100→96. |
| 16 | Chamada | CTA | 4 s; in 14 q / batida 54–66 / out 9 q | Botão, Fundo do ícone, Ícone, Texto, Grupo (nulo) | texto, cores, ícone (desenho) | botão 0→100 com **mola** (14 q); ícone gira −20→0; texto sobe 6→14; batida 106% no meio pelo Grupo; sai encolhendo a 80%. |
| 17 | Cascata | Título por letra | 4 s; in ≈ 27 q / out 10 q | Título | texto, fonte, cor; atraso/ordem no cartão ANIMAR POR PARTE | animador "Animar por parte": cada letra sobe 55% da letra + desfoque leve + opacidade, 1,5 q entre letras, 14 q cada (Ease Low = Chegada); sai com fade. |
| 18 | Palavra a Palavra | Frase por palavra | 4 s; in ≈ 30 q / out 9 q | Frase | texto, fonte, cor; atraso/ordem | cada palavra cresce de 70% (em volta do meio da palavra) e aparece, 4 q entre palavras, 10 q cada; sai com fade. |

## Fora deste pack (e por quê)

- **Legenda Pulso / Legenda Caixa:** feitas (14/11) como presets da **galeria de legendas** (não são
  motions do pack): Pulso = entrada Pop 80→105→100 + palavra falada com cor e escala 100→112→108 por
  animador de texto, 1 q antes da fala; Caixa = retângulo arredondado ("Caixa") abaixo de cada bloco
  que desliza até a palavra falada em 3 q. Observação: com 112% a palavra falada encosta nas
  vizinhas em fonte larga (como no After); aumentar o espaçamento resolve.
- **Chicote / Mergulho:** são transições entre dois clipes da timeline (o clipe A sai, o B entra).
  Um motion não enxerga os clipes de vídeo. Como ficariam: transição da timeline com dois lados —
  Chicote: A 0→6 q posição X 0→−100% + desfoque direcional 0→60 (Expo entrada); B 6→12 q X 100%→0 +
  desfoque 60→0 (Expo saída). Mergulho: A 0→7 q escala 100→250% + opacidade →0; B 7→14 q escala
  250→100% (Expo entra/sai) + desfoque radial. Precisa do motor de transições da timeline aceitar
  keyframes por lado (A/B).

## O que faltou no motor (percebido montando)

1. **Tempo relativo à entrada/saída:** os keyframes de saída estão em tempo absoluto; esticar o
   clipe não estica o miolo.
2. ~~Mola / overshoot na curva~~ feito (14/11): keyframes por quadro com oscilador amortecido; a mola é refeita pela linha MOLA do editor de curva.
3. **Âncora pelo painel ("crescer da esquerda/direita"):** hoje a âncora da barra foi posta em
   código; mudar a largura no painel não move a âncora junto. Também falta "espelhar lado" das tarjas.
4. **Tracking animável** (Foco Lento ficaria melhor com tracking abrindo).
5. **Recorte por texto vivo:** o brilho do Corte de Luz usa uma cópia do texto como recorte; trocar o
   texto exige trocar nas duas camadas (ideal: recorte pela camada visível, ou "usar o alfa do de
   baixo" / Preserve Transparency no painel).
6. **Largura automática da forma pelo texto** (marca-texto e botões que acompanham o texto).

## Testes

- `presets_motion::tests::pack_oz_motion_vem_depois_do_basico_com_os_13` — o pack existe, vem depois
  do OZ Básico, tem os 13, é reservado (não recebe presets nem aceita o nome) e volta se apagar.
- `presets_motion::tests::cada_preset_abre_tem_as_camadas_e_anima` — cada `.ozmotion` abre, é Full
  HD, tem exatamente as camadas esperadas, o quadro do meio tem pixels visíveis e o quadro 3 da
  entrada é diferente do meio.
- `presets_motion::tests::presets_png` (ignorado) — grava as imagens de conferência.

## Pack OZ Looks (embutido, 14/11)

Gerado em `presets_motion::looks()`, gravado em `%APPDATA%\oz-video\packs\OZ Looks\` (recriado se
faltar, reservado, vem depois do OZ Motion). Cada look é **uma camada de ajuste "Look"** com efeitos
do motor, 5 s: pôr por cima do vídeo e esticar. Conferido sobre base colorida em
`C:\jtmp\presets2\Look - *.png`.

| Look | Efeitos |
|---|---|
| Brilho Estourado | Glow (limiar 55, raio 70, intensidade 1,4) + Exposure +0,25 |
| Filme Antigo | Lumetri (filme desbotado 45, saturação 65, temperatura +25, contraste −10) + Add Grain monocromático + CC Vignette 60 |
| Glitch Digital | VR Digital Glitch (amplitude 60, evolução animada 0→1440°) + VR Chromatic Aberrations ±14 |
| Sonho | Glow suave (limiar 35, raio 140, intensidade 0,7) + Lumetri (saturação 85, exposição +0,15, contraste −15) |
| Cor Quente | Lumetri (temperatura +35, saturação 110) + Photo Filter quente 25% |
| Cor Fria | Lumetri (temperatura −20, saturação 95) + Photo Filter "Cooling (80)" 22% |
| Preto e Branco Contrastado | Black & White + Brightness & Contrast (contraste 70) |
| Vinheta Cinema | CC Vignette 85 + Lumetri (contraste 15, saturação 90) |

Testes novos: `cada_look_e_uma_camada_de_ajuste_que_muda_a_imagem`,
`estalo_selo_e_chamada_passam_do_destino_com_mola`, `cascata_mostra_as_letras_em_momentos_diferentes`,
`presets2_png` (ignorado; grava as imagens).
