# Repertório de motion do OZ Vídeo (14/11/2026)

Guia para criar os presets editáveis (títulos, tarjas, legendas, entradas/saídas, transições, vinhetas).
Só lógica e números. Nada de nome, preset ou marca de terceiros. Base: 30 fps (1 quadro = 33,3 ms).

## 1. Princípios essenciais
- **Entrada desacelera, saída acelera.** Entrada = ease-out; saída = ease-in; movimento na tela = ease-in-out; loop = senoide; rotação contínua = linear.
- **Saída = 65–75% da entrada.** O olho já sabe o que está vindo embora.
- **Nunca linear em posição/escala.** Linear só para progresso, rotação contínua e opacidade muito curta.
- **Uma ideia por preset.** No máximo 2–3 propriedades animadas por camada (ex.: posição + opacidade, ou escala + opacidade).
- **Herói primeiro.** O elemento principal tem o maior deslocamento e a curva mais marcada; os demais são mais sutis em tudo.
- **Origem única.** Todos os elementos de um preset entram do mesmo lado/ponto.
- **Distância pede tempo.** 50 px = 0,8×; 100 px = 1×; 200 px = 1,3×; 300 px = 1,5×; tela cheia = 1,8–2×.
- **Antecipação de 2–4 quadros** (recuo pequeno antes do movimento) só em personalidades enérgicas/divertidas.
- **Follow-through:** elementos secundários terminam 4–8 quadros depois do principal.
- **Respirar:** 3–6 quadros de imobilidade depois que tudo assenta, antes de qualquer novo movimento.
- **Leitura manda.** Texto precisa ficar parado pelo menos o tempo de leitura (≈ 0,3 s por palavra + 1 s).
- **Desfoque de movimento** ligado em deslocamentos rápidos (> 40 px por quadro).
- **Editável sem quebrar:** todo preset ancora nos tempos de entrada e saída do clipe (início/fim), e o miolo se estica.

- **Nada nasce do zero:** escala inicial 90–95% (elegante 95–98%), não 0%, salvo pop proposital (emil-design-eng).
- **Ambiente não compete:** amplitude de loop = 10–20% do movimento principal; pulso acima de ±5% vira chamada de atenção.
- **Ritmo:** alternar rápido-rápido-lento; uma pausa antes do ponto alto vale mais que mais movimento. Em vídeo com música, alinhar entradas às batidas (120 BPM = 15 q por batida a 30 fps).

### 1.1 Checklist de qualidade de preset
| Nível | Item |
|---|---|
| Crítico | nenhuma posição/escala com curva linear |
| Crítico | escalonamento total ≤ 15 q (0,5 s) |
| Crítico | nenhum deslocamento > 1/3 da tela sem keyframe intermediário |
| Crítico | herói claro (uma camada manda) |
| Crítico | informação importante não depende só de opacidade (tem também posição ou escala) |
| Importante | entrada ≥ saída; saída 65–75% da entrada |
| Importante | duração dentro da tabela 2 e proporcional à distância |
| Importante | elementos filhos 2–5 q atrás do pai (follow-through) |
| Importante | legível em velocidade normal, sem câmera lenta; texto ≥ 40 px de altura em 1080p |
| Importante | máximo ~20 camadas animadas por preset |
| Importante | mesmo tipo de preset = mesmo comportamento (consistência no pack) |
| Polimento | estrutura preparação → ação → resolução + 3–6 q parados |
| Polimento | contramovimento no fundo quando o herói se desloca muito |
| Polimento | aguenta ser visto pela 100ª vez (não cansa) |
| Polimento | versão "movimento reduzido": só fade de 6–9 q |

## 2. Durações por tipo (30 fps)

| Tipo | Entrada | Permanência típica | Saída | Observação |
|---|---|---|---|---|
| Título principal | 0,5–0,8 s (15–24 q) | 2–4 s (60–120 q) | 0,33–0,5 s (10–15 q) | revelação dramática até 1,2 s (36 q) |
| Subtítulo/linha 2 | 0,4–0,6 s (12–18 q), atraso 3–6 q | segue o título | 0,3 s (9 q) | |
| Tarja (lower third) | 0,4–0,6 s (12–18 q) | 3–6 s (90–180 q); nome curto ≈ 4–5 s; regra: dar para ler 2× | 0,27–0,4 s (8–12 q) | barra entra antes do texto |
| Legenda animada (por palavra) | pop 0,1–0,17 s (3–5 q) | duração da fala | corte seco ou 0,1 s (3 q) | página de 1–1,2 s ou 3–5 palavras |
| Destaque de palavra | 0,07–0,13 s (2–4 q) | enquanto falada | 0,07 s (2 q) | |
| Transição curta (corte com efeito) | 0,33–0,67 s (10–20 q) | — | — | metade em cada lado do corte |
| Transição dramática (whip, zoom) | 0,5–0,8 s (15–24 q) | — | — | |
| Vinheta/abertura de logo | 1–2 s (30–60 q) | 0,5–1 s (15–30 q) | 0,3–0,5 s (9–15 q) | total 2–4 s |
| CTA (inscreva-se, link) | 0,4–0,6 s (12–18 q) | 2–3 s (60–90 q) | 0,3 s (9 q) | 1 pulso de ênfase no meio |
| Ênfase pontual (pulso, tremida) | 0,2–0,4 s (6–12 q) | — | — | |
| Loop ambiente (flutuar, brilho) | ciclo 2–6 s (60–180 q) | — | — | senoide, amplitude pequena |

## 3. Biblioteca de curvas do OZ

Padrão do OZ marcado com ★. "Bézier" = dá hoje com as curvas do motor (influência/velocidade). Curvas com y < 0 ou y > 1 são **overshoot**: a cubic-bezier só faz **um** passe além do alvo; oscilação real pede **mola**.

| Nome OZ | cubic-bezier | Família | Quando usar | Hoje? |
|---|---|---|---|---|
| ★ Suave | (0.4, 0, 0.2, 1) | Material padrão clássico | movimento na tela, loops lentos, elegante | Bézier |
| ★ Chegada | (0.2, 0, 0, 1) | Material 3 padrão | padrão geral de entrada | Bézier |
| ★ Chegada forte | (0.05, 0.7, 0.1, 1) | Material 3 enfático | título herói, entrada marcante | Bézier |
| ★ Saída | (0.3, 0, 1, 1) | Material 3 acelerar | saídas | Bézier |
| Freio | (0, 0, 0, 1) | Material 3 desacelerar | algo que já vem em movimento e para | Bézier |
| Padrão iOS | (0.25, 0.1, 0.25, 1) | CSS "ease" | neutro, corporativo | Bézier |
| Seno entra/sai | (0.37, 0, 0.63, 1) | Penner sine | loops, flutuar, respirar | Bézier |
| Quad saída | (0.5, 1, 0.89, 1) | Penner quad | entrada leve | Bézier |
| Cúbica saída | (0.33, 1, 0.68, 1) | Penner cubic | entrada média | Bézier |
| Quint saída | (0.22, 1, 0.36, 1) | Penner quint | entrada rápida que assenta longo | Bézier |
| ★ Expo saída | (0.16, 1, 0.3, 1) | Penner expo | enérgico, whip, zoom | Bézier |
| Expo entrada | (0.7, 0, 0.84, 0) | Penner expo | saída explosiva, metade A de transição | Bézier |
| Expo entra/sai | (0.87, 0, 0.13, 1) | Penner expo | transição whip/zoom completa | Bézier |
| Circ saída | (0, 0.55, 0.45, 1) | Penner circ | máscara/revelar | Bézier |
| ★ Passa e volta | (0.34, 1.56, 0.64, 1) | Penner back-out (~10%) | pop, divertido | precisa overshoot (valor > 1) |
| Passa e volta suave | (0.175, 0.885, 0.32, 1.275) | back-out (~5%) | tarja, CTA | precisa overshoot |
| Recua e vai | (0.36, 0, 0.66, -0.56) | back-in | saída com antecipação | precisa overshoot (valor < 0) |
| Elástico curto | (0.68, -0.6, 0.32, 1.6) | Penner back-in-out (easings.net; a versão antiga (0.68, -0.55, 0.265, 1.55) é praticamente igual) | dramático, ênfase | precisa overshoot |
| Gaveta | (0.32, 0.72, 0, 1) | curva de painel (emil-design-eng) | barra de tarja abrindo, painel lateral | Bézier |
| Saída firme | (0.23, 1, 0.32, 1) | ease-out forte (emil-design-eng) | entrada curta e responsiva (≤ 9 q) | Bézier |
| Quart saída | (0.25, 1, 0.5, 1) | Penner quart | meio-termo entre Cúbica e Quint | Bézier |
| Elástico (oscila) | sem cubic-bezier | Penner elastic: 2^(−10x)·sen((10x−0,75)·2π/3)+1 | ênfase cômica | precisa mola/expressão |
| ★ Mola firme | stiffness 400, damping 28 | mola | UI/tarja assentando, 0–3% | precisa mola |
| ★ Mola padrão | stiffness 300, damping 20 | mola | pop de palavra, ícone | precisa mola |
| Mola saltitante | stiffness 200, damping 12 | mola | divertido, 15–20% | precisa mola |
| Mola gelatina | stiffness 150, damping 7 | mola | ênfase cômica, várias oscilações | precisa mola |
| Quique (bounce) | — (forma por partes) | Penner bounce | queda e quique | precisa mola/expressão ou keyframes manuais |
| Mola estilo iOS | resposta 0,55 s, amortecimento 0,825 | mola por período (SwiftUI) | padrão de mola "sem exagero" | precisa mola |

Notas:
- **Conferido em easings.net (fonte no GitHub):** todos os valores Penner da tabela batem. As famílias elastic e bounce **não têm** cubic-bezier, só função. Back-out usa c1 = 1,70158 (≈ 10% de overshoot).
- **Material 3:** (0.05, 0.7, 0.1, 1) aparece como "emphasized decelerate" em várias listas de tokens, com duração "medium2" = 300 ms (9 q). Algumas listas chamam (0.2, 0, 0, 1) do mesmo nome; no OZ usamos os nomes próprios (Chegada / Chegada forte) para não depender da versão da especificação.
- **Mola em dois formatos:** física (stiffness/damping/mass) ou por período (resposta em s + fração de amortecimento; 1 = sem quique, < 1 = quica). Para o usuário, o formato por período é mais fácil: "duração" + "quique 0–100%".
- **Nunca ease-in em entrada** (emil-design-eng): começa devagar e parece atrasado. Ease-in só em saída.
- O motor tem Bézier com influência/velocidade: as curvas sem overshoot dão hoje convertendo x1/x2 em influência (x1·100% na saída do 1º key, (1−x2)·100% na chegada do 2º).
- **Overshoot sem motor novo:** dá para simular com 3 keyframes (alvo +8%, depois alvo) — funciona hoje, mas deixa o preset menos editável.
- Mola no motor: guardar `{stiffness, damping, mass}` e amostrar por quadro; mapear para "Firme / Padrão / Saltitante / Gelatina".

## 4. Personalidades de motion

| Personalidade | Entrada (s / q) | Saída | Curva | Overshoot | Escala típica | Escalonar | Uso |
|---|---|---|---|---|---|---|---|
| **Elegante** | 0,7–1,0 / 21–30 | 0,5 / 15 | Suave, Quint saída | 0% | 96→100% | 4–6 q | moda, casamento, institucional premium |
| **Corporativo** | 0,4–0,6 / 12–18 | 0,3 / 9 | Chegada, Padrão iOS | 0–3% | 100% (só posição) | 2–3 q uniforme | empresa, aula, notícia |
| **Enérgico** | 0,25–0,4 / 8–12 | 0,2 / 6 | Expo saída, Expo entra/sai | 15–30% | 50–150% | 1–2 q acelerando | games, esporte, música, cortes |
| **Divertido** | 0,3–0,5 / 9–15 | 0,25 / 8 | Passa e volta, Mola saltitante | 10–20% | 0→110→100% + rotação ±5° | 2–4 q variado | infantil, social, comemoração |
| **Cinematográfico** | 1,0–2,0 / 30–60 | 0,7–1 / 21–30 | Suave, Seno | 0% | 110→100% lento + desfoque 20→0 | 6–10 q | trailer, abertura, documentário |
| **Urbano/Glitch** | 0,2–0,3 / 6–9 | 0,15 / 5 | cortes secos + Expo | — | deslocamentos em degrau | 1 q aleatório | gamer, tech, hype |

## 5. Catálogo de padrões

Legenda da coluna "OZ": **dá hoje** / **precisa de X**. Tempos para personalidade Corporativo; escalar pela tabela 4.

### 5.1 Entradas de texto e elementos
| Nome | Descrição | Propriedades e timing | OZ |
|---|---|---|---|
| Subir | sobe 30–60 px aparecendo | Y +40→0, opac 0→100, 15 q, Chegada | dá hoje |
| Descer | igual, vindo de cima | Y −40→0, opac, 15 q | dá hoje |
| Deslizar lateral | entra pela lateral | X ±200→0, opac, 15–18 q, Chegada forte | dá hoje |
| Surgir (fade) | só opacidade | opac 0→100, 10–15 q, Suave | dá hoje |
| Escala suave | cresce de 90% | escala 90→100, opac, 15 q | dá hoje |
| Pop | estoura com overshoot | escala 0→110→100, 9+5 q | dá hoje com 3 keys / precisa mola p/ preset limpo |
| Zoom de longe | vem de grande | escala 150→100, opac, desfoque 15→0, 18 q, Expo saída | dá hoje |
| Desfocar para foco | nitidez chega | desfoque 30→0, opac, escala 104→100, 18–24 q | dá hoje |
| Revelar por cortina | wipe linear | linear wipe 100→0%, borda 20 px, 15 q, Circ saída | dá hoje |
| Revelar por máscara (sobe de trás de uma linha) | texto sobe de dentro de um retângulo | Y +100%→0 dentro de track matte, 15 q, Chegada forte | dá hoje (track matte com forma) |
| Barra abre | retângulo cresce e texto aparece | barra escala X 0→100 (12 q) + texto Subir atraso 4 q | dá hoje |
| Por palavra (escalonado) | cada palavra entra em sequência | Subir por palavra, atraso 2–3 q | dá hoje se cada palavra for camada; precisa animador por palavra |
| Por letra (cascata) | letras sobem/aparecem uma a uma | Y +20→0, opac, 6 q cada, atraso 1 q | precisa animador por letra |
| Máquina de escrever | letras surgem secas | opac 0→100 em degrau, 1–2 q por letra, cursor piscando 15 q | precisa animador por letra (ou trim de caracteres) |
| Tracking abre | letras se afastam até o normal | tracking −50→0 (ou 200→0), opac, 24 q, Suave | precisa propriedade tracking animável |
| Onda | letras sobem em onda | Y senoidal com fase por letra | precisa animador por letra + expressão |
| Glitch de entrada | aparece com saltos RGB | deslocamento em degrau 3–6 q, separar canais, opac | dá hoje (entrada Glitch) |
| Embaralhar caracteres | letras aleatórias até assentar | troca de caracteres 12–18 q | precisa animador por letra |
| Desenhar contorno | linha se desenha | trim path 0→100%, 18–24 q | precisa trim paths |
| Girar e assentar | entra com rotação | rotação −8°→0, Y, opac, 15 q | dá hoje |
| Rasgo 3D (virar carta) | gira em Y | rotação Y 90→0 | precisa 3D/rotação Y |

| Linhas por máscara | cada linha sobe 100% da altura de dentro do próprio recorte | Y +100%→0, 18 q, Expo saída, escalonar 3 q por linha | dá hoje se cada linha for camada com track matte; precisa animador por linha |
| Palavras espalhadas | palavras chegam de alturas e rotações aleatórias | Y −100→0, rot aleatória ±80°→0, 21 q, Passa e volta, escalonar 4–5 q | precisa animador por palavra + aleatório |
| Virar linhas | linha gira no eixo X de −100° a 0 | rot X, 24 q, Cúbica saída, escalonar 7–8 q | precisa rotação 3D |
| Montagem | partes de um logo/ícone chegam de pontos diferentes e se juntam | posição + opac por parte, 9–15 q cada, escalonar 2–3 q, total ≤ 18 q | dá hoje |
| Pingo | entra de cima, quica e assenta | Y −200→0 com quique, 18 q | precisa mola (3–4 keys simulam) |
| Revelação em camadas | 2–3 retângulos de cores diferentes passam e deixam o texto | formas X, escalonar 2 q, texto no último | dá hoje |

Granularidade (pesquisa): **por letra** só para palavras curtas e logos (30–50 ms = 1–1,5 q entre letras parece fluido; ≥ 100 ms = 3 q parece dramático); **por palavra** para títulos de 3–8 palavras (2–5 q); **por linha** para frases e parágrafos (3–8 q). Direções de escalonar: frente, trás, centro, aleatório. Atraso também pode ser expresso como "a próxima começa quando a atual fez X%" (ex.: 25%).

### 5.2 Saídas (≈ 70% da entrada, curva Saída)
| Nome | Descrição | Propriedades e timing | OZ |
|---|---|---|---|
| Sumir | fade | opac 100→0, 8 q | dá hoje |
| Sair subindo | sobe e some | Y 0→−30, opac, 10 q | dá hoje |
| Sair deslizando | sai pela lateral | X 0→−200, 10–12 q, Expo entrada | dá hoje |
| Encolher | vai a 80% e some | escala 100→80, opac, 9 q | dá hoje |
| Fechar cortina | wipe inverso | linear wipe 0→100%, 10 q | dá hoje |
| Recolher na barra | texto desce para trás do matte, barra fecha | texto 8 q + barra escala X 100→0 atraso 3 q | dá hoje |
| Por palavra reverso | palavras saem do fim para o começo | atraso 1–2 q | dá hoje (camadas) |
| Desfocar e sumir | desfoque 0→20, opac, 10 q | dá hoje |

### 5.3 Ênfase e loop
| Nome | Descrição | Propriedades e timing | OZ |
|---|---|---|---|
| Pulso | cresce e volta | escala 100→108→100, 6+6 q | dá hoje |
| Chacoalhar | tremida lateral | X ±8 px, 4 ciclos em 12 q, amortecendo | dá hoje com keys / precisa expressão (wiggle) |
| Flutuar | sobe e desce leve | Y ±6 px, ciclo 90 q, Seno | dá hoje (keys em loop) / precisa expressão para loop infinito |
| Brilho que passa | faixa de luz atravessa | gradiente em track matte, X −100→100%, 18 q | dá hoje |
| Marca-texto | retângulo cresce atrás da palavra | escala X 0→100, âncora esquerda, 6–8 q | dá hoje |
| Sublinhado | linha cresce sob a palavra | escala X 0→100, 8 q | dá hoje (trim paths deixa melhor) |
| Cor da palavra | palavra troca de cor | preencher cor A→B, 2–4 q | dá hoje (estilo por palavra) |
| Respirar | escala 100↔102 | ciclo 60–90 q | dá hoje |
| Girar contínuo | ícone girando | rotação linear 360°/30–60 q; giro de fundo 10–30 s por volta | dá hoje |
| Flutuar em grupo | vários elementos flutuando sem sincronizar | ciclos diferentes (120/165/105 q), amplitudes ±10/±8/±12 px, fases 0/30/60% | dá hoje (keys) / ideal com expressão loop |
| Degradê vivo | fundo com degradê que gira/desliza devagar | ângulo ±15° ou posição ±10–20%, ciclo 8–20 s, Seno | dá hoje |
| Respirar CTA | chama atenção sem gritar | escala 97↔103%, opac 70↔100%, ciclo 75 q | dá hoje |
| Paralaxe | camadas a velocidades diferentes | frente 1×, meio 0,5×, fundo 0,2×, fundo distante 0,1×; nunca em texto | dá hoje (pai/nulo) |

### 5.4 Transições (entre clipes)
| Nome | Descrição | Propriedades e timing | OZ |
|---|---|---|---|
| Dissolver | cross-fade | opac 12–18 q, Suave | dá hoje |
| Mergulho no preto/branco | via cor | 8 q para cor + 8 q de volta | dá hoje (sólido) |
| Chicote (whip) | panorâmica rápida | X 0→−100% clipe A + B −→0, desfoque direcional, 10–14 q, Expo entra/sai | dá hoje |
| Zoom passagem | A amplia até estourar, B vem de grande | escala 100→300 / 300→100, desfoque, 12–16 q | dá hoje |
| Empurrar | B empurra A | X lado a lado, 15 q, Chegada | dá hoje |
| Cortina de forma | retângulo cobre e descobre | forma X −100→0→100%, 15 q, Expo entra/sai | dá hoje |
| Wipe por máscara circular | círculo cresce revelando B | elipse escala 0→150% como matte, 15 q | dá hoje |
| Girar passagem | rotação 0→90° com zoom | 12 q + desfoque | dá hoje |
| Glitch de corte | quadros deslocados no corte | 6–9 q | dá hoje |
| Vazamento de luz | brilho alaranjado cruzando | sólido com degradê + modo Tela, 20–30 q | dá hoje |
| Distorção líquida | ondula e troca | turbulent displace 0→80→0, 15 q | dá hoje |

## 6. Coreografia
- **Hierarquia:** Herói (título) → Secundário (subtítulo, barra) → Ambiente (fundo, partículas). O herói tem maior deslocamento e a curva mais forte; secundário 50–70% do deslocamento; ambiente 20–30% e mais lento (paralaxe).
- **Ordem típica de tarja:** barra/forma (0 q) → nome (+3–4 q) → cargo (+3–4 q) → detalhe/ícone (+2 q).
- **Atraso por camada (escalonar):** micro 1 q; padrão 2–3 q; dramático 3–6 q. Escalonamento total **≤ 15 q (0,5 s)** — se tiver muitos itens, reduza o atraso, não estique.
- **Por palavra:** 2–3 q entre palavras; **por letra:** 1 q (ou 0,5 q, alternando).
- **Direção do escalonar:** leitura (esq→dir, cima→baixo) para entrada; reverso para saída; centro para fora em logos; aleatório para glitch.
- **Regra de 1/3 (distância):** nada percorre mais de 1/3 da tela sem keyframe intermediário ou mudança de velocidade.
- **Regra de 1/3 (elementos):** com 3+ elementos, no máximo 1/3 se move ao mesmo tempo; o 1º assenta quando o 3º começa.
- **Estrutura de uma peça:** preparação 20–30% / ação 30–40% / resolução 30–40%; depois 3–6 q parados.
- **Contramovimento:** se o herói entra pela esquerda, o fundo desliza 20–30% para a direita.
- **Overlap:** o secundário começa antes do herói terminar (sobreposição de 30–50%).

## 7. Legenda animada estilo viral
| Item | Valor |
|---|---|
| Palavras por página | 1–3 (ritmo rápido) ou 3–5 (leitura); trocar página quando ela passa de ~1,2 s (36 q), só no início de uma palavra nova, ou em pausa > 0,3 s. Janela menor = palavra por palavra |
| Posição | terço inferior em 16:9; centro-baixo (~65–70% da altura) em 9:16, fora da área de UI |
| Entrada da página | pop: escala 80→105→100 em 3+2 q, ou Subir 12 px em 4 q |
| Palavra falada (destaque) | cor de destaque + escala 100→112→108 em 2+2 q, volta a 100 ao sair (2 q) |
| Caixa de destaque | retângulo arredondado atrás da palavra ativa; desliza de uma palavra à próxima em 3–4 q (Chegada) |
| Palavras futuras | 40–60% de opacidade ou ocultas (modo "uma por vez") |
| Palavras-chave | 1 a cada 6–10 palavras com cor 2 / emoji / escala 120% |
| Contorno e sombra | contorno 6–10 px escuro + sombra; sem caixa de fundo quando há contorno |
| Antecipação | destaque entra 1–2 q **antes** do início da palavra no áudio (parece sincronizado) |
| Saída | corte seco na troca de página; fade 3 q só no fim da fala |
| Maiúsculas | caixa alta para enérgico; caixa normal para corporativo/elegante |
- Hoje o OZ já gera legenda por palavra com destaque; falta: escala/pop por palavra (animador por palavra), caixa que desliza e regra de página por tempo/pausa.

## 8. Primeiro pack de presets do OZ (17 presets)

Tempos em quadros (30 fps) a partir do início do clipe; "F" = fim do clipe. Curvas pela tabela 3.

| # | Nome | Tipo | Duração | Camadas | Keyframes resumidos | Editável (rápido) | Hoje? |
|---|---|---|---|---|---|---|---|
| 1 | **Linha Firme** | Título | in 15 q / out 10 q | texto | 0→15: Y +40→0, opac 0→100 (Chegada); F−10→F: Y 0→−20, opac→0 (Saída) | texto, fonte, cor, distância | sim |
| 2 | **Foco Lento** | Título cinematográfico | in 30 q / out 18 q | texto | 0→30: desfoque 30→0, escala 108→100, opac (Suave); saída: opac→0, desfoque→15 | texto, fonte, intensidade do desfoque | sim |
| 3b | **Degraus** | Título de 2–4 linhas | in 18 q + 3 q por linha / out 12 q | 1 texto por linha, cada um com matte | linha n: Y +100%→0 em 18 q (Expo saída), início 3·n q; saída igual em reverso com Saída | texto, nº de linhas, atraso | sim (camada por linha); vira 1 camada quando houver animador por linha |
| 3 | **Corte de Luz** | Título herói | in 18 q | texto + forma (matte) + faixa de brilho | 0→15: texto Y +100%→0 dentro do matte (Chegada forte); 12→30: brilho X −100→100% (modo Adicionar) | texto, cor do brilho | sim |
| 4 | **Estalo** | Título enérgico | in 12 q / out 8 q | texto | 0→8: escala 0→112 (Expo saída); 8→12: 112→100; rot −6°→0 em 0→10 | texto, cor, força do pop | sim (3 keys); ideal com mola |
| 5 | **Fita** | Tarja | in 16 q / out 11 q | barra, nome, cargo | barra 0→12: escala X 0→100 (Chegada, âncora esq.); nome 4→16: X −30→0 + opac em matte da barra; cargo 7→19: idem; saída reversa (cargo 0, nome +2, barra +4) | nome, cargo, cor da barra, lado | sim |
| 6 | **Bloco Duplo** | Tarja | in 18 q / out 12 q | 2 retângulos, nome, cargo | ret A 0→10 escala X; ret B 3→13; textos sobem de dentro dos retângulos (matte) +4 q | textos, 2 cores | sim |
| 7 | **Selo Redondo** | Tarja com ícone/avatar | in 18 q | círculo, foto, barra, texto | círculo 0→9 escala 0→110→100; barra 6→16 escala X; texto 10→20 Subir | foto, nome, cor | sim (3 keys) |
| 8 | **Legenda Pulso** | Legenda viral | por palavra | página + palavra ativa | página: escala 80→105→100 (3+2 q); ativa: cor destaque + 100→112→108 (2+2 q), 1 q antes do áudio | cor destaque, fonte, palavras/página, posição | parcial: precisa animador por palavra |
| 9 | **Legenda Caixa** | Legenda viral | por palavra | página + caixa | caixa arredondada desliza até a palavra ativa em 3 q (Chegada) | cor da caixa, raio, fonte | precisa caixa que segue palavra |
| 10 | **Marca-Texto** | Ênfase | 8 q | retângulo atrás + texto | 0→8: ret escala X 0→100 (Chegada), modo Multiplicar | cor, altura | sim |
| 11 | **Batida** | Ênfase/loop | 12 q | qualquer camada | 0→6: escala 100→108; 6→12: 108→100 (Seno) | intensidade, repetir N | sim |
| 12 | **Chicote** | Transição | 12 q | clipe A e B | A 0→6: X 0→−100%, desfoque direcional 0→60 (Expo entrada); B 6→12: X 100→0, desfoque 60→0 (Expo saída) | direção, desfoque | sim |
| 13 | **Mergulho** | Transição zoom | 14 q | A e B | A 0→7: escala 100→250, opac→0; B 7→14: escala 250→100 (Expo entra/sai), desfoque radial | intensidade | sim |
| 14 | **Cortina Viva** | Transição de forma | 18 q | forma cheia | 0→9: forma X −100→0 (Expo entra/sai); corte A/B no q 9; 9→18: X 0→100 | cor, direção, 1 ou 3 faixas escalonadas (2 q) | sim |
| 15 | **Assinatura** | Vinheta de logo | 75 q (2,5 s) | logo, wordmark, linha, fundo | fundo 0→20 escala 105→100; linha 6→24 escala X; logo 12→30 escala 80→100 + desfoque 20→0 (Suave); wordmark 24→39 por palavra (+3 q); brilho 40→55; saída 63→75 opac + escala 100→96 | logo, texto, 2 cores | sim |
| 16 | **Chamada** | CTA | in 14 q / pulso / out 9 q | botão (forma), ícone, texto | botão 0→10 escala 0→110→100; ícone 4→14 rot −20→0; texto 6→14 Subir; meio: Batida 1×; saída Encolher | texto, cor, ícone | sim |

Todos: guardar só "tempo relativo à entrada/saída" para que o miolo estique com o clipe.

**Status (14/11/2026):** feitos no pack embutido **OZ Motion** (`crates/oz-video/src/presets_motion.rs`, ficha em `docs/testes/presets-oz-motion.md`): 1 Linha Firme, 2 Foco Lento, 3b Degraus, 3 Corte de Luz, 4 Estalo (overshoot com 3 keys), 5 Fita, 6 Bloco Duplo, 7 Selo Redondo (3 keys), 10 Marca-Texto, 11 Batida, 14 Cortina Viva, 15 Assinatura, 16 Chamada (3 keys).
Fora por enquanto: 8 Legenda Pulso e 9 Legenda Caixa (precisam de animador por palavra / caixa que segue a palavra); 12 Chicote e 13 Mergulho (são transições entre dois clipes da timeline, não cabem num motion único — ver a ficha).
Limite atual: os keyframes ficam em tempo absoluto; o miolo **não** estica com o clipe (precisa de "tempo relativo à entrada/saída" no motor).

## 9. O que falta no motor (por prioridade)
1. ✅ **Overshoot/mola nas curvas** — FEITO 14/11 (`oz_ponte::mola`: oscilador amortecido amostrado por quadro; Mola suave/elástica/Quique no editor de curva; Estalo, Selo, Chamada usam). Bézier com y fora de 0–1 continua sem suporte (a mola cobre o caso).
2. ✅ **Animador de texto por palavra e por letra** — FEITO 14/11 (`oz_ponte::animador_texto` + cartão ANIMAR POR PARTE; presets Cascata e Palavra a Palavra). Falta: onda e embaralhar (dá com Wiggly Selector / Character Offset do motor, não exposto ainda).
3. ✅ (parcial) **Legenda: caixa que segue a palavra + antecipação de 1 q** — FEITO 14/11 (Legenda Pulso e Caixa). Falta: páginas por tempo (~1,2 s).
4. **Âncora/ponto de ancoragem editável por preset** (barras crescendo de um lado).
5. **Trim paths** (desenhar contorno, sublinhado, ícones de linha).
6. **Tracking/entrelinha animável.**
7. **Expressões mínimas**: loop (ciclo infinito), wiggle (frequência/amplitude), atraso por índice.
8. **Máscaras desenhadas** com feather e expansão animáveis.
9. **Rotação 3D (X/Y) com perspectiva** (virar carta, títulos 3D).
10. **Controles do preset** ("nível rápido": texto, cor, fonte, intensidade, direção) expostos como parâmetros nomeados.

## 10. Fontes

### Skills lidas (locais)
- `C:\Users\Valter Kobayashi\.agents\skills\motion-design\` — reference/timing-easing-tables.md, director/motion-personality.md, director/choreography.md (e listagem de patterns/).
- `...\skills\video-motion-graphics\SKILL.md` (frames por tipo: texto 15–25 q, tarja 12–18/8–12 q, transição 10–20 q; antecipação 2–4 q; follow-through 4–8 q).
- `...\skills\remotion-markup\timing.md` (interpolate por quadro, Easing.bezier, Easing.spring) e `remotion-captions\display-captions.md` (páginas de legenda por janela de ~1200 ms, destaque de palavra).
- Estudo interno: `docs\estudos\mister-horse.md` (só lógica: IN/OUT separados, presets não destrutivos, escalonar/alinhar).
- (1ª rodada) As demais skills foram lidas na 2ª rodada, abaixo.

### Páginas da web (status em 14/11/2026)
- Curvas de Penner: https://easings.net/ — **lido via fonte** (a página carrega por JS): https://github.com/ai/easings.net (`src/easings.yml` e `easingsFunctions.ts`); valores conferidos.
- Material Design 3 — easing e duração: https://m3.material.io/styles/motion/easing-and-duration/tokens-specs — **não abriu** (página só em JS); valores conferidos por listas de tokens em busca (ex.: https://docs.rs/crate/bevy_material_ui/latest/source/src/motion.rs), com a divergência de nome anotada na seção 3.
- Apple — mola SwiftUI: https://developer.apple.com/documentation/swiftui/animation/spring(response:dampingfraction:blendduration:) — **abriu só o título**; padrões 0,55 / 0,825 / 0 vêm da assinatura conhecida, não confirmados na página.
- cubic-bezier.com: https://cubic-bezier.com/ — **lido** (ferramenta; sem tabela de valores).
- Remotion — legendas TikTok: https://www.remotion.dev/docs/captions/create-tiktok-style-captions — **lido** (janela de 1200 ms; menor = palavra por palavra).
- GSAP SplitText: https://gsap.com/docs/v3/Plugins/SplitText/ — **lido** (letra/palavra/linha, máscara por linha; exemplos de escalonar 0,04–0,25 s).
- anime.js: https://animejs.com/documentation/ — **lido** (só o índice: splitText por linha/palavra/letra, stagger com início/origem/aleatório, easing de mola; sem valores).
- Tipografia cinética (busca): https://www.framer.com/academy/lessons/framer-animations-text-effects , https://support.google.com/webdesigner/answer/12414715 , https://cursa.app/en/page/text-animation-for-readability-kinetic-type-without-overcomplication , https://cdn.jsdelivr.net/npm/animtext@1.1.4/README.md — **trechos lidos na busca**.
- Tarjas (busca): https://www.schoolofmotion.com/blog/sports-lower-thirds , https://keepthescore.com/blog/posts/lower-thirds/ , https://riverside.com/blog/lower-thirds , https://blog.frame.io/?p=3992 — **trechos lidos na busca** (3–6 s na tela; ler 2×).

### Skills lidas na 2ª rodada
- motion-design: patterns/entrance-exit.md, patterns/multi-element.md, patterns/ambient-continuous.md, reference/quality-checklist.md.
- `C:\Users\Valter Kobayashi\.claude\skills\emil-design-eng\SKILL.md` (curvas de saída/gaveta, nunca ease-in em entrada, nada nasce de escala 0).
- motion-designer, timing-mastery (pausas de 2–4 q em poses-chave; impacto: 2 q de contato + 12 q para assentar), rhythm-pacing (rápido-rápido-lento, pausa antes do acento), brand-marketing (luxo 500–800 ms, tech 200–400 ms, divertido 300–500 ms com overshoot; antecipação 200–400 / revelação 400–800 / assentar 200–400 ms), anticipation-payoff.
