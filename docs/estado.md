# Estado do projeto

> Atualizado em: 2026-10-23 · por: Claude Code (começo do OZ Design)

## OZ Design (começou em 23/10)

- **Plano escrito:** `docs/plano-design.md`. Cria-se no Vetor; Páginas (InDesign, com Apresentação/PowerPoint dentro) e Telas (Figma) recebem as peças como Smart Object. Um arquivo `.ozdesign`. Decisões do dono em `docs/decisoes.md` (23/10).
- **Motores achados:** VectorCraft, DesignCraft, DeckCraft e FigCraft (ArtCraft, MIT/Apache, mesma base do OZ Vídeo). DeckCraft salva `.pptx` com animações, então a parte de PowerPoint fica.
- **Fase 0 (teste de junção): PASSOU.** Crate `crates/oz-design-ponte`: os quatro motores compilam juntos (sem conflito, depois de alinhar a biblioteca de PDF); uma peça do Vetor entra numa página (SVG vinculado), num slide (EMF) e numa tela (vetor editável); mudar a cor no Vetor e atualizar troca nas três; exporta PDF, `.pptx` e PNG, e a peça continua vetor nas três. 4 testes (`cargo test -p oz-design-ponte`) e o comando `oz-design-juncao` (gera os arquivos antes/depois com tempos). Tudo em 0,8 s e 110 MB (nuvem, build de desenvolvimento). Detalhes em `docs/arquitetura-design.md`.
- **Para o dono:** `docs/testes/roteiro-design-fase-0.md` (principal: abrir o `.pptx` no PowerPoint de verdade).
- **Fase 1 (aba Vetor), primeira versão PRONTA:** app `oz-design` (`cargo run --release -p oz-design -- --exemplo`). Topo (marca, Arquivo/Editar/Objeto/Exibir, documento no centro, Exportar PNG/JPG/SVG/PDF/EPS/.ai), abas Vetor | Páginas | Telas (as duas últimas "em breve"), camadas (nome em português, olho, renomear, Shift+clique), faixa de ferramentas (Seleção V, Seleção direta A, Caneta P, Texto T, Retângulo M, Elipse L, Estrela, Linha \, Mão H), roda de ferramentas (Q), visor (desenho numa thread própria, zoom no ponteiro, Espaço/botão do meio/Mão), seleção desenhada como no Illustrator (contorno, pontos, alças, caixa de 8 alças), propriedades (X/Y/L/A, preenchimento e contorno com NENHUM, espessura, opacidade, organizar; arraste = um passo do desfazer), novo documento com formatos (post, story, paisagem, A4, carta, personalizado), `.ozdesign` (zip), "Salvar as mudanças?" ao fechar/abrir/novo, exemplo (cartaz). Núcleo comum `oz-nucleo` (tema, ícones, roda). 20 testes no app (11 de tela), 3 no núcleo. Conferido com prints numa tela virtual (Xvfb + Mesa).
- **Para o dono:** `docs/testes/roteiro-design-fase-1.md` (21 passos).
- **Fase 1, continuação (23/10):** FEITO painel de texto (fonte com busca, estilo, tamanho, espaçamento, alinhamento), gradiente (Cor | Gradiente, linear/radial, ângulo, cores, + cor, botão direito tira), alinhar (na seleção, ou na prancheta com um objeto só) e distribuir, Combinar formas (os 10 do Pathfinder, também no menu Combinar). 24 testes no app.
- **Fase 1, continuação (23/10):** FEITO também a janela de tamanho ao clicar com uma forma, réguas e guias (arrastar da régua; Ctrl+R) e várias pranchetas (lista com +, renomear, apagar; ferramenta Prancheta Shift+O; nomes no visor). 28 testes no app, 3 no núcleo. Roteiro com 28 passos.
- Fundo da mesa branco por padrão e editável (Exibir › Cor do fundo), pedido do dono em 23/10; pranchetas com contorno e sombra. 30 testes no app.
- **Aba Vetor praticamente fechada (23/10, "tenta finalizar ela"):** colocar imagem (menu, Ctrl+Shift+P, arrastar arquivo), janela Exportar (prancheta ativa / todas / seleção, 0,5× a 4×, fundo branco), máscara de recorte (Ctrl+7), modos de mesclagem, contorno completo (pontas, cantos, posição, tracejado), amostras e conta-gotas, efeitos ao vivo (catálogo inteiro do VectorCraft, editor de parâmetros), faixa com 17 grupos de ferramentas como no Illustrator (Curvatura, Texto em caminho, Pincel, Lápis, Borracha, Tesoura, Girar, Refletir, Escala, Largura, Construtor de formas, Gradiente, Malha, Mistura…), símbolos (aba ao lado de Camadas; dois cliques numa cópia editam; Concluir/Esc atualiza todas). BUG-0006 corrigido. 43 testes no app. Roteiro com 39 passos.
- **Estimativa:** aba Vetor ~90% (falta biblioteca de pincéis, estilos gráficos, variáveis, perspectiva, gráficos: o motor tem, só a interface). OZ Design inteiro ~27%.
- **Publicação (23/10):** instalador `oz-design.iss` + ícone; `ozdesign_setup.exe` 0.1.0 gerado na nuvem e testado no Wine (instala em silêncio, abre). Release `ozdesign-v0.1.0` **publicado pelo dono** (https://github.com/ovaltz/oz-suite/releases/tag/ozdesign-v0.1.0). **Falta marcar Dark** no catálogo do launcher, que fica no Supabase: ligar o conector do Supabase e, numa sessão nova, copiar a linha do OZ Vídeo. Passo a passo: `docs/testes/publicar-oz-design.md`.
- **Pedidos do dono depois do primeiro teste (23/10):** FEITO abrir `.ai`/SVG/PDF/EPS editáveis; Ctrl+A no texto seleciona tudo (copiar/colar); dois cliques na bolinha do texto alternam linha ↔ caixa; **cantos das formas** (seção Cantos: raio e tipo Redondo/Invertido/Chanfrado; bolinhas nos cantos no visor); **editor de cor** (clicar na amostra de Preenchimento/Contorno abre seletor próprio, HEX, RGB e CMYK; CMYK fica guardado como tinta de verdade). **Novo documento** refeito (formatos de tela em px e de gráfica em mm; RGB ou CMYK; sangria, que aparece como linha vermelha e entra no PDF com marcas de corte; margens viram guias da prancheta; o topo mostra RGB/CMYK). **Respiro**: janela Exportar refeita (formatos em cartões com o uso de cada um, seções separadas, botão principal); painéis com linha fina entre as seções, margens maiores e itens mais altos (tema do OZ Design). **Painéis móveis** (mesmo sistema do OZ Vídeo: arrastar, juntar em abas, layout salvo, restaurar padrão). 55 testes no app; roteiro com 46 passos. **Todos os pedidos dessa rodada estão feitos.** **Prioridade definida pelo dono (23/10):** outras abas (Páginas, Apresentação, Telas, Guia da marca) PAUSADAS; foco em **arrumar e finalizar a aba Vetor e o app em si** (painéis e tudo o que falta, o app ainda está cru). Pendente: gerar de novo o instalador 0.2.0 (`oz-design.iss` já está em 0.2.0; o da nuvem não foi testado nem publicado) e o dono testar (roteiro passos 40–46). Próximo passo: levantar com o dono o que falta/está cru no Vetor e no app.
- **Próximo passo:** o dono testar a aba Vetor no PC (`docs/testes/roteiro-design-fase-1.md`). Depois, Fase 2 (Páginas + Smart Objects + Guia da marca). Pendências menores da aba Vetor: amostras de cor, efeitos (sombra, desfoque), símbolos, exportar só a prancheta escolhida.
- **Respostas do dono (23/10):** abas com nomes provisórios; Vetor primeiro; no lugar de modelos prontos, **desdobramento da peça-chave pelo Guia da marca** (Fase 2); `.ozdesign` abre no OZ Vídeo como `.ai` no After (Fase 5); dono tem arquivos reais de todos os formatos (lista em `docs/testes/arquivos-design.md`, arquivos fora do repositório).
- Guia da marca: no app e pelo PDF do brandbook; desdobramento em Páginas e no Vetor (dono, 23/10).
- **Dúvidas para o dono:** pasta local dos arquivos de teste do design.

# OZ Vídeo

## Onde estamos

Planejamento do **OZ Vídeo** concluído na primeira versão. Nenhum código escrito ainda.
Repositório privado criado e enviado: `https://github.com/ovaltz/oz`.

## Pronto

- Plano do OZ Vídeo (`docs/plano.md`), também como documento editável (link em `docs/referencias.md`).
- Protótipo visual da interface com 4 telas (link em `docs/referencias.md`).
- Decisões de produto registradas (`docs/decisoes.md`), incluindo a monetização (lançar só com packs gratuitos).
- Estrutura de documentação e regras (`AGENTS.md`).
- Código do FilmCraft e do EffectCraft analisado (resumo em `docs/plano.md`, seção Base técnica).
- Git iniciado e primeiro push feito.
- Ambiente do PC conferido: Rust 1.97, Visual Studio Build Tools 2026, Windows SDK 10.0.26100, GPU RTX 3060. Nada precisou ser instalado.
- FilmCraft e EffectCraft clonados em `Downloads\oz-studio\referencias\` e compilados (release, sem erros nem avisos): FilmCraft em 7 min, EffectCraft em 9 min 35 s.
- Teste sem interface (linha de comando), os dois funcionando:
  - EffectCraft renderizou a demo (10 s, 1080p, H.264) em 13,9 s.
  - FilmCraft exportou a demo (26,8 s, 1080p, H.264 + AAC) em 56 s, a 11,4 quadros/s, mais lento que o tempo real. Exportação por encoder de software; vale medir com o encoder da placa (NVENC) na Fase 1.
- **Fase 1, teste de junção: passou.** Um motion do EffectCraft entra como clipe na timeline do FilmCraft, aparece por cima do vídeo com transparência e é exportado junto. Arquitetura em `docs/arquitetura.md`.
- Exportação medida: vídeo real de 26,8 s + motion em 7,6 s com NVENC (placa de vídeo); 26,8 s com o encoder próprio.
- **Primeira interface do OZ Vídeo** (`crates/oz-video`), com a identidade do protótipo:
  - timeline de edição com as trilhas reais do FilmCraft, motion em roxo, zoom (Ctrl + roda), rolagem, cursor;
  - visor com play manual (Espaço), quadro a quadro (setas);
  - **timeline de motion** (dois cliques no clipe ou "Abrir motion"): camadas e keyframes alinhados ao tempo do vídeo, vídeo completo embaixo como faixa de miniaturas e faixa de áudio com a onda do som, área fora do clipe escurecida, "Vídeo completo / Só motion";
  - arrastar vídeos ou `.ozmotion` para a janela importa no cursor.
- **Edição básica** (pelos comandos do FilmCraft, entra no desfazer):
  - arrastar o meio do clipe move (também para outra trilha do mesmo tipo); arrastar a borda apara;
  - navalha (tecla C) corta onde clica; Ctrl+K corta no cursor; Delete apaga, Shift+Delete apaga e fecha o buraco;
  - Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y; clipes ligados (vídeo + áudio) andam juntos;
  - ímã: gruda no cursor e nas bordas, com guia amarela; o ponteiro do mouse muda conforme a ação;
  - **no motion:** arrastar o losango move o keyframe (em todas as propriedades daquele instante), grava o `.ozmotion` e atualiza o visor; Ctrl+Z desfaz.
- **Painel de propriedades do motion:** escolher o elemento (lista ou timeline) e editar Posição, Escala, Rotação e Opacidade no instante do cursor; botão ANIMAR (cronômetro), losango para criar/apagar keyframe, suavização (Linear, Ease in, Ease out, Ease in-out). Arrastar um número é um passo só no Ctrl+Z.
- **Exportar:** botão no topo (ou Ctrl+M), janela com arquivo (Vídeos, "oz video N.mp4"), opção da placa de vídeo, barra de progresso em segundo plano, cancelar, "Mostrar na pasta".
- **Projeto:** tela de entrada (novo projeto Horizontal 16:9 / Vertical 9:16 / Quadrado 1:1, 30 ou 60 FPS; abrir; recentes; exemplo). Arquivo `.ozvideo`; ao salvar, os motions vão para a pasta "<nome> motions" ao lado. Ctrl+S, Ctrl+Shift+S, Ctrl+O, Ctrl+I (importar), Ctrl+N (início). Título da janela com "•" quando há mudanças; pergunta "Salvar as mudanças?" antes de sair, abrir outro ou fechar a janela.
- **Texto do zero:** botão "+ Texto" (tecla T) cria no cursor um motion de texto centralizado, com entrada (aparece e sobe) e saída (some), tamanho proporcional ao formato, e já abre para editar com a caixa focada e tudo selecionado. Seção TEXTO no painel: conteúdo, tamanho e cor. A camada ganha o nome do texto.
- **Transformação de clipes comuns** (vídeo, imagem, motion inteiro): Posição, Escala, Rotação e Opacidade no painel, com ANIMAR, keyframe e arraste como um passo só no Ctrl+Z (pelos efeitos fixos "Motion" e "Opacity" do FilmCraft).
- **Legendas automáticas (Fase 2, primeira versão):** botão "Legendas" na timeline. Escolhe precisão (Rápido 152 MB / Equilibrado 291 MB / Preciso 967 MB), idioma (Português, Inglês, Espanhol, detectar) e estilo rápido (palavras por vez, cor do texto, cor da palavra falada, tamanho, altura, MAIÚSCULAS, contorno). Baixa o modelo uma vez (só ao clicar, mostrando o tamanho), transcreve no PC numa thread com progresso e cancelar, e cria um motion "Legendas" na timeline: um bloco de palavras por camada, a palavra falada muda de cor no tempo exato. Tudo editável no motion.
- **Alças no visor (feeling do Illustrator):** clicar na imagem seleciona o clipe que está por cima naquele ponto; arrastar move; puxar um canto muda a escala (proporcional, a partir do centro); passar o mouse mostra o contorno; o ponteiro muda conforme a ação. Cada arraste é um passo só no Ctrl+Z.
- **Som no play:** a sequência é mixada (a mesma mixagem da exportação, com volumes, mudo e solo) numa thread, ~0,3 s à frente, e tocada na saída padrão do Windows; converte a frequência se a placa usar outra. Clicar em outro ponto durante o play recomeça dali. Testado na placa de verdade: abrir, parar e reabrir 3 vezes seguidas sem travar.
- **Alças dentro do motion:** com o motion aberto, clicar num texto/legenda/forma na imagem escolhe a camada; arrastar move a camada inteira com a animação junto; puxar o canto muda a escala. Funciona em "Vídeo completo" e em "Só motion".
- Clicar no visor ou na timeline tira o foco das caixas de texto (os atalhos voltam a valer).
- **Presets de legenda** (pack "Essenciais", grátis): Clássico, Pop (palavra falada maior), Neon, Uma palavra, Karaokê, Minimalista. Galeria com amostra na janela de legendas e no painel do motion de legenda: trocar o preset refaz a legenda na hora (Ctrl+Z volta). O `.ozmotion` de legenda guarda as palavras e o estilo.
- **Entradas prontas do texto:** Subir, Escala, Deslizar, Aparecer (refazem só o começo; a saída fica).
- Corrigir o texto de um bloco de legenda mantém o destaque certo (BUG-0002). Painel da direita com rolagem (BUG-0003).
- **Análise de qualidade (primeira versão):** botão "Análise" no topo. Destino (Shorts/Reels/TikTok ou vídeo longo; o padrão segue o formato do projeto). Notas por categoria: Áudio (LUFS integrado contra -14 e pico acima de -1 dBTP), Falas vazias (silêncios acima de 0,7 s / 1,5 s, pela transcrição ou pelo próprio áudio), Ritmo (demora até a primeira fala), Legendas (quanto da fala tem legenda). Cada problema tem "Ir" e, quando dá, "Corrigir": cortar o silêncio (fechando o buraco, com respiro de 0,15 s), subir/baixar volume (sem passar de -1 dBTP), gerar legendas. "Cortar os N silêncios" de uma vez. Mede de novo depois de cada correção.
- **Roda de ferramentas:** segurar **Q** (provisório) abre a roda em volta do ponteiro; apontar e soltar escolhe. 8 posições fixas que mudam com o contexto: na timeline (Seleção, Navalha, Texto, Legendas, Cortar aqui, Apagar, Desfazer, Análise); no motion (entradas Subir/Escala/Deslizar/Aparecer, Keyframe aqui, Voltar, Desfazer, Vista); com keyframe no cursor, as curvas (Linear, Ease in, Ease out, Ease in-out, Hold). Esc cancela.
- BUG-0004 (painel criava keyframe sozinho) encontrado pelo teste da roda e corrigido.
- **Formato duplo (primeira versão):** abas de formato no topo (16:9 | 9:16 | 1:1) e "+ 9:16" / "+ 1:1". O formato novo contém a sequência principal inteira aninhada, com escala que preenche a altura: editar a principal muda todos os formatos. Na principal, a chave "Janela 9:16" mostra o corte do formato com a área de fora escurecida; arrastar a janela enquadra (vira keyframe se animar a posição). Aviso amarelo do que fica cortado na borda (ignora vídeos de fundo). Exportar escolhe o formato. Dois cliques no clipe aninhado voltam para a principal.
- **Pacote para o After Effects:** botão no painel de qualquer clipe de motion. Gera uma pasta com `<nome>.jsx` (recria composições e precomps, textos com fonte/tamanho/cor/contorno/alinhamento, sólidos, nulos, transformação com keyframes, interpolação e suavização; destaque por palavra nas versões do After que têm `characterRange`), `LEIA-ME.txt` (fontes usadas e o que não tem equivalente) e uma cópia do `.ozmotion`. Testado rodando o script num EffectCraft limpo (que imita o modelo de objetos do After) e comparando com o original.
- Keyframes criados pelo OZ (texto, entradas) caem em quadros inteiros, como no After.
- **Ajustes do primeiro teste do dono (20/10, noite):** mãozinha na timeline (o Windows desenha "Grab" como setas); caixa de seleção de keyframes no motion (Shift soma, arrastar move o grupo, Delete apaga); exportar com nome editável no topo, pasta, proporção (cria o formato se faltar), tipo de arquivo (MP4, MP4 H.265, MOV ProRes, GIF) e resolução (720p a 4K).
- **Visor pela placa de vídeo:** play com quadros decodificados à frente e montados na GPU (39% menos processador no exemplo).
- **Nada pesado na thread da tela:** visor (GPU ou processador) e miniaturas da timeline saem de um servidor de quadros único, com threads próprias e o cache da memória escolhida; a tela mostra o quadro pronto mais perto e redesenha quando o pedido chega. Play no processador: ~23 de 24 quadros/s no exemplo.
- **Estilo de texto no painel:** fonte (qualquer uma instalada no Windows, com busca) e estilo, alinhamento, contorno (atrás da letra, acompanha o destaque da legenda) e sombra (Drop Shadow, vai para o pacote do After com a mesma ordem de parâmetros).
- **Importar vídeo traz imagem e som ligados** (BUG-0005).
- **Packs de presets:** aba "Presets" no painel da esquerda (miniaturas feitas numa thread; clique põe no cursor, como cópia na pasta do projeto). Pack "OZ Básico" com 5 presets vem com o app (recriado se faltar). "Salvar como preset" (topo do motion aberto ou painel do clipe) guarda o motion num pack existente ou cria um novo. Pack em arquivo único **.ozpack** para distribuir: "Exportar" ao lado do nome do pack; instalar por "Importar pack", arrastando o arquivo para a janela ou abrindo o app com ele (atualiza um pack de mesmo nome; arquivo estragado não instala nada).
- **Caneta** (P, com um motion aberto): clique ponto a ponto; clicar no primeiro fecha (forma preenchida), Enter termina aberta (linha), Esc cancela; vira a camada "Desenho" (cor no painel FORMA). Com isso **todas as ferramentas do protótipo funcionam**.
- **Seleção direta** (A): clicar num motion no visor abre o motion com o elemento clicado escolhido (o de cima, quando sobrepostos).
- **Velocidade** (0,5× / 1× / 1,5× / 2× ou valor exato; o clipe muda de duração) e **volume** do clipe de áudio (dB).
- **Transições** na entrada e na saída de cada clipe (Dissolver, Preto, Branco, Desfoque, Empurrar, Deslizar, Filme), duração em quadros; trocar não acumula; desenhadas riscadas sobre o corte na timeline.
- **Copiar, recortar, colar e duplicar** (Ctrl+C/X/V/D, também no menu Editar): cola no cursor, na mesma trilha; duplicar põe logo depois. Motion colado usa o mesmo arquivo: o painel mostra "USADO N× · ATUALIZA JUNTO".
- **Ferramenta Recorte** (efeito Crop do FilmCraft): alças nas bordas do vídeo escolhido no visor; seção RECORTE nas propriedades (Esquerda/Direita/Topo/Base em %, "Tirar recorte"); cada arraste é um passo do Ctrl+Z. **Entradas Revelar** (Linear Wipe) **e Glitch**.
- **Grupos na timeline:** Shift + clique soma à seleção; Ctrl+G agrupa, Ctrl+Shift+G desagrupa (também no menu Editar); clicar num clipe do grupo escolhe o grupo; arrastar move o grupo junto num passo só (o áudio ligado anda uma vez); Delete apaga a seleção. Clipe agrupado tem um traço claro embaixo.
- **Aba Mídia com pastas** (bins do FilmCraft): "+ Pasta" (já abre o nome), pastas que abrem/fecham, botão direito no arquivo → Mover para; na pasta → Renomear / Apagar (os arquivos ficam). Dois cliques põem no cursor.
- **Música que abaixa sozinha na fala** (ducking do Essential Sound do FilmCraft): chave no painel do clipe de música, quanto abaixa (dB) e Recalcular; o clipe mostra "· abaixa sozinha na fala"; desligar volta o volume de antes.
- **Ferramenta Forma** (retângulo; botão direito: elipse) com painel FORMA (tamanho, cantos, preenchimento, contorno). **Com o motion aberto, Texto (T) e Forma entram no mesmo motion** (por cima) para montar tarjas; botão direito no elemento ou Ctrl+] / Ctrl+[ mudam a ordem, Delete apaga (o motion fica com pelo menos um).
- **Estilo por palavra no texto:** linha PALAVRAS no painel de texto; escolhida uma palavra, ela ganha fonte, estilo, tamanho, espaçamento e cor próprios ("Voltar ao estilo do texto inteiro" desfaz). Mudar o texto inteiro só arrasta as palavras que seguem o padrão; corrigir o texto mantém o estilo pela posição da palavra. Texto inteiro ganhou Espaçamento. (Pacote do After ainda não leva fonte/tamanho por palavra.)
- **Interface no desenho do protótipo** (`docs/prototipo/`): topo numa linha (marca + menu, projeto no centro com tamanho e FPS, Analisar e Exportar), painel da esquerda com Camadas · Mídia · Presets (olho liga/desliga a camada; Mídia lista o que foi importado, dois cliques põem no cursor), ferramentas coladas no visor (Seleção, Texto, Navalha, Mão; Seleção direta, Forma, Caneta e Recorte marcadas "em breve"), visor com ÁREA SEGURA | PRÉVIA | AJUSTAR em texto mono, transporte com quadro anterior/próximo e duração, timeline com tempo, chave do Ímã e Zoom, trilhas com nome. Painéis sem barra de aba (a barra aparece quando dois painéis são juntados).
- **Menu superior** (Arquivo, Editar, Texto, Efeitos, Presets, Janela, Ajuda com atalhos) e **faixa de Ferramentas** à esquerda, sempre visível (ícones desenhados no app).
- **Painéis em abas** (egui_dock): Camadas, Presets, Visor, Propriedades e Timeline; arrastar a aba para outro canto, juntar abas, redimensionar; layout salvo em `%APPDATA%/oz-video/layout.json`; botão direito na aba → "Restaurar layout padrão".
- **Zoom:** timeline (barra, Ctrl+=/−/0, Ctrl+roda) e visor (Ctrl+roda no ponteiro, botão do meio arrasta, seletor). Alt+roda = altura das trilhas; Shift+roda = rolagem vertical. **Qualidade da prévia** (Automática/Cheia/Metade/1/4).
- **Onda de áudio nos clipes** e **renomear** clipes e camadas (F2, clique no nome, dois cliques na lista).
- **Configurações** (botão no topo e na tela inicial): pasta de cache (com tamanho e "Limpar"), memória RAM (0,5 GB até metade da RAM do PC) e renderização Placa de vídeo / Processador.
- 123 testes automáticos passando (`cargo test --workspace`), 15 deles simulando mouse e teclado na tela (egui_kittest), mais 1 manual na placa de som (`-- --ignored`).
- Bugs: BUG-0001 (motion offline ao reabrir) encontrado por teste e corrigido.
- Roteiro de teste manual: `docs/testes/roteiro-edicao-basica.md`.

## Em andamento

Nada pela metade.

## Limitações conhecidas (ainda não é editor)

- **Investigar (23/10):** com o espaçamento vertical global do tema em 6 px (`spacing.item_spacing`), clicar num preset da aba Presets travou o app no teste de tela (laço sem fim, memória subindo). Com o padrão do egui não acontece. Suspeita: layout do egui_dock com o painel da esquerda; reproduzir no app real antes de mexer de novo no espaçamento.

- Mudanças feitas dentro do motion são gravadas na hora no `.ozmotion` (não entram no "•" de não salvo).
- Legendas: transcrição real conferida em 22/10 (whisper-base, fala em português de 10 s em 2,5 s; vícios "né"/"tipo" achados). Falta testar com vídeo gravado de verdade (áudio de câmera/microfone).

## Próximo passo

1. Com o dono na frente do PC: abrir o OZ Vídeo (`target/release/oz-video.exe`), testar dois cliques no motion, zoom e play, e dar opinião sobre a timeline de motion.
2. Dono segue `docs/testes/roteiro-edicao-basica.md` (21 passos).
3. **Dono autorizar o download do modelo de transcrição** para o teste de ponta a ponta com um vídeo real com fala (só os testes com falas fixas rodaram até agora).
4. Legenda: entrada de cada bloco (Salto, Subir, Aparecer) e presets "Salto" e "Sobe suave" feitos em 22/10; o Nível rápido muda o estilo sem transcrever de novo. Falta: entrada palavra por palavra dentro do bloco (cada palavra numa camada).
5. Análise: legenda em cima do rosto (precisa de detecção de rosto: pedir autorização para baixar o modelo). Vícios de linguagem, saltos de volume, música sem abaixar na fala e legenda rápida demais já estão feitos (22/10).
6. Formato duplo: "Seguir rosto" FEITO em 22/10 (rustface/SeetaFace, modelo de 1,2 MB em %APPDATA%/oz-video/modelos/rosto, baixado com hash conferido; testado com vídeo de rosto andando: 12/12 quadros, janela acompanha). "Reposicionar só no 9:16" feito. "Ajustar só no 9:16" feito em 23/10 (formatos viraram cópias sincronizadas; ver decisões). Detector só pega rosto de frente.
7. Pacote para o After: render ProRes 4444 com transparência de cada precomp (o plano pede; hoje formas, mídia e efeitos ficam só listados no relatório). Testar num After de verdade.
8. Packs: associar .ozpack ao app no instalador. (Preset se adapta ao tamanho do projeto ao aplicar, 22/10. OZ Básico ganhou Tarja nome, Tarja nome e função, Inscreva-se, Abertura e Encerramento em 22/10; miniatura enquadra onde o preset tem conteúdo.)

## Pedidos do dono para depois (anotados 20/10, noite; "não parar o que está fazendo")

- **Alinhar com o protótipo** (`docs/prototipo/README.md`, lista do que falta).
- **Painel de IA (22/10): FEITO "Roteiro → vídeo"** (botão IA no topo, Arquivo › Montar com IA). Dono escolheu: só o Claude, com dois caminhos: chave da API (pede direto, saída estruturada, claude-opus-5-5, fallbacks "default") e "pelo site" para quem tem a conta grátis (copia o pedido para o claude.ai e cola a resposta). Os dois produzem o mesmo **script OZ** (`crates/oz-video/src/ia.rs`). A chave fica em `%APPDATA%/oz-video/chave-claude.txt`. Modelo local: download à parte, depois e só com autorização. Falta: testar com uma chave real (nunca chamou a API de verdade); casar o roteiro com a transcrição das gravações (escolher a tomada certa).
- Menu superior: primeira versão feita (Arquivo, Editar, Texto, Efeitos, Presets, Janela, Ajuda); crescer junto com as funções novas.

## Dúvidas abertas para o dono

- Nome e conteúdo da terceira suíte (OZ Aim, OZ Music, OZ Link) e onde entra o OZ Boost.
- Monetização depois do lançamento (OZ Suite Pro, packs pagos): ideias em `docs/decisoes.md`, nada decidido.
- Configuração mínima de PC.
- Atalho que abre a roda de ferramentas (hoje Q, provisório) e o que vai em cada posição.
- Curvas Overshoot, Bounce e Elastic da roda (o plano pede; o EffectCraft não tem pronto: precisam de expressão ou de keyframes extras).
- Qual fonte larga a identidade OZ usa de fato (o protótipo usou Unbounded).
- Como o arquivo do corte chega do OZ Clips (abrir direto no OZ Vídeo?).
- Pasta local onde ficam os vídeos de teste.
