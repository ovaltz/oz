# Estado do projeto

> Atualizado em: 2026-11-26 · por: Claude Code na nuvem (pedidos de 26/11)

- **21/11 (noite):** o dono aprovou a ordem de 7 fases (`docs/decisoes.md`) e o trabalho passou
  para o Claude Code no PC (a sessão da nuvem parou). **Fase 1:** BUG-0023 corrigido e conferido
  (voz instala em `%APPDATA%\com.oz.aistudio` e fala). **Fase 1 concluída:** o dono testou na tela
  e passou: Início e projetos, Salvar/Ctrl+S, Enter/Ctrl+Enter no chat e o roteiro em cenas
  (incl. gerar a imagem de uma cena e reabrir o app). Próximo: o dono quer ver voz e site depois.
- **21/11: OZ AI Studio 0.1.0 PUBLICADO como Dark** (para o dono instalar em outro PC):
  release `ozaistudio-v0.1.0` em ovaltz/oz-suite (sha E96B3976…, 4,29 MB, download conferido),
  `apps` id `ozaistudio` (Creative · Estúdio de IA, sort 14, ícone `logos/ozaistudio_logo.png`),
  `app_versions` 0.1.0 is_latest, `ozaistudio` em `logos/oz_dark.json` (antes do cadastro).
  Instalador: `oz-ai-studio.iss` (`cargo tauri build --no-bundle` em apps/oz-ai-studio, depois ISCC);
  leva o `voz\servidor_voz.py` ao lado do .exe. No PC novo o ComfyUI portátil ainda não é
  instalado pelo app: apontar no painel Motor para um ComfyUI existente.
- **26/11 — nuvem (seguindo a lista):** item 1 (quantidade e esforço) feito por outra sessão
  (bd7c60c). **Item 2 feito — seletor de elementos:** clique num bloco (Ctrl+clique ou Shift+arrastar
  para vários) e ele aparece no chat em "Usar neste pedido" (× tira); ao enviar, a IA recebe quais
  blocos foram escolhidos (imagens viram referência) e a seleção limpa. **Testar no PC:** escolher
  uma imagem, pedir "faz ela de noite" e ver se a IA usa a imagem como referência.
- **Item 3 feito — mensagem de voz no chat:** botão 🎙 ao lado de Enviar grava e, ao parar, o
  Whisper (o mesmo do OZ Vídeo, em Rust, fora da tela) transforma em texto no campo, para revisar
  e enviar. Na 1ª vez baixa o modelo de fala (~150 MB, mostra %); se o OZ Vídeo já baixou, usa o
  dele. Botão "Gravar amostra de voz" vira um bloco de áudio na tela; aí é só pedir "narra isso
  com a minha voz" (o `gerar_voz` usa o bloco). Motor 127 testes, tela 64, app compila para Windows.
  **Testar no PC:** o Windows pede licença do microfone; falar uma frase e ver o texto; gravar
  amostra e pedir narração com ela.
- **Item 4 (MCP): só pesquisa e proposta** em `docs/ideias/conexoes-mcp.md`, com perguntas para o
  dono (Magnific tem MCP oficial pago; Flow não tem oficial). Nada programado até ele decidir.
- **Item 5 (fase 4, MiniMax H3) parado para decisão do dono:** os GGUF do unsloth **não abrem
  no ComfyUI-GGUF** (conferido no cabeçalho dos arquivos); são para o stable-diffusion.cpp.
  Opções e perguntas em `docs/ideias/video-minimax-h3.md` (recomendo o stable-diffusion.cpp como
  2º motor). **Dono escolheu a opção A e Flow pelo Chrome logado** (`docs/decisoes.md` 26/11);
  pediu só para anotar, programar depois. Magnific aprovado (MCP oficial). PC: 16 GB RAM, 12 GB
  de vídeo — o leitor de texto de 13 GB do H3 fica no limite; ver plano B (leitor 4B) em decisoes.
- **26/11 — onde parei (Claude do PC; o dono vai ficar fora e o PC pode ficar desligado):**
  - Feito e no Git: textos prontos (`escrever_textos`), modo **Automático** no chat, **DeepSeek**
    V4, imagem com **referências** pelo FLUX.2 Klein (personagem fixo; conferido no PC), **cena
    por fios** (nota com imagens ligadas → botão "Gerar cena"; a IA local passou `referencias`
    certo), **IA local na Loja** (Qwen 3.5 9B e Inkling 2 Mini pelo Ollama), BUG-0025.
  - **Quantidade e esforço — pronto (26/11, nuvem), falta testar no PC:** no chat, "Versões"
    (1–4) e "Esforço" (rápido/normal/caprichado), lembrados no app; vão no `chat_enviar` e valem
    quando o pedido não diz outra coisa (`gerar_imagem`/`gerar_video` aceitam `quantidade` e
    `esforco`). Cada versão é uma geração com semente própria, títulos "(1/3)".
  - **Depois, na ordem dos pedidos de 26/11 (`docs/decisoes.md`):** seletor de elementos na tela
    para o chat; mensagem de voz no chat (falar e gravar amostra); conexões por MCP (Magnific,
    Flow…); fase 4 (MiniMax H3 reduzido GGUF + ref2va).
  - **Precisa do dono no PC:** atualizar o Ollama (o Inkling 2 Mini pede v0.40.18+, o PC tem
    0.40.16); testar o app na tela.
- **Fase 2 (em andamento):** textos prontos pelo chat feitos (`escrever_textos`: descrição do
  YouTube, post, títulos, anúncio, legenda, e-mail; nota com Copiar; `textos.md`). Conferido com o
  qwen3.5:9b (`oz-ai chat-ferramentas`).

## Novo app do Studio: OZ AI Studio, agregador de IA (15/11) — RETOMADO pelo dono em 21/11

- **Visão (21/11):** projeto inteiro do início ao fim dentro do app (texto, roteiro, imagem, vídeo,
  voz, música, site, app). Ordem proposta: (1) roteiro e texto, (2) do roteiro para a mídia com fila
  noturna, (3) vídeo (Wan2GP x MiniMax H3 GGUF), (4) site e app com prévia, (5) ponte com o OZ Vídeo.
- **Fase 1 em andamento, roteiro em cenas pronto, falta testar no PC:** ferramenta do chat
  `escrever_roteiro` → nota do roteiro + uma nota por cena ligadas, e `roteiro.md` no projeto.
  Roteiro de teste: `docs/testes/oz-ai-studio-roteiro.md`. Motor: 104 testes; tela: 43.
  Próximo: textos prontos (descrição, post, títulos) e "gerar a mídia de todas as cenas".


- **Para retomar:** voz (Chatterbox) corrigida (BUG-0022/0023/0024), falta o PC reinstalar e testar
  (`docs/testes/relatorios/2026-11-16-1030-nuvem.md`); falta o dono testar a tela (Início, projetos,
  Loja, chat, Animar/Variar) pelo roteiro `docs/testes/oz-ai-studio-fase3.md`; pergunta aberta:
  adicionar Krea 2 Turbo, Qwen-Image 2.1 Turbo, LTX-2.3, Stable Audio 3 e MiniMax Music 3 à Loja?
  **Rumo novo decidido pelo dono** (ver `docs/decisoes.md` 16/11 e `docs/testes/relatorios/2026-11-16-1010-pc.md`):
  próximo é decidir o vídeo (MiniMax H3 GGUF, pedido `0954-pc.md`), depois sites/protótipos pelo chat.
  Registrado para depois (ver `docs/decisoes.md`): DeepSeek V4, Gemini, orquestração (comandante/executor/revisor),
  IA local na Loja e FLUX 3 Image Klein.
  A verificação automática de hora em hora foi desligada. — fase de ideia e protótipo

- Decisões em `docs/decisoes.md` (2026-11-15); desenho em `docs/ideias/agregador-de-ia.md`;
  modelos candidatos em `docs/ideias/modelos-candidatos.md`.
- Protótipo visual (5 telas: Início, Conversa, Studio com blocos ligados, Loja + aviso, Conexões):
  fontes em `docs/prototipo/agregador/`, link privado do dono no arquivo da ideia.
- **Fase 1 (esqueleto) pronta, falta testar no Windows:** `crates/oz-ai-motor` (máquina, selo,
  pasta fácil de modelos, aria2c, ComfyUI; 17 testes; comando `oz-ai`) e `apps/oz-ai-studio`
  (Tauri 2 + React + React Flow: tela infinita, notas, soltar arquivos, ligar blocos, chat
  flutuante sem cérebro; 6 testes). A casca Tauri compila para Windows (`cargo check --target
  x86_64-pc-windows-msvc`), mas não foi aberta de verdade aqui (servidor Linux sem tela).
  Roteiro: `docs/testes/oz-ai-studio-fase1.md`.
- **Fase 2 (ComfyUI e downloads) pronta, falta testar no Windows:** acha o ComfyUI que o dono já
  tem (portátil ou com venv), liga escondido (sem janela), espera ficar pronto, desliga ao fechar o
  app; painel **Motor** com pasta do ComfyUI, pasta de modelos (padrão: a do ComfyUI), aria2c (o
  do OZ Downloader), lista de modelos com avisos e fila de downloads com progresso. Comando
  `oz-ai comfy-testar <pasta>`. Motor: 29 testes; tela: 13 testes. Roteiro:
  `docs/testes/oz-ai-studio-fase2.md`.
- **Testes no PC do dono (15–16/11), em dupla com o Claude do PC** (`docs/testes/relatorios/`): ComfyUI portátil v0.45.0 em `C:\OZ AI Studio\ComfyUI_windows_portable`, modelos em `C:\OZ AI Studio\Modelos` (organizados pelo app), Comfy Desktop removido; fase 2 passou; BUG-0016 e BUG-0017 corrigidos, falta o dono conferir. Verificação automática de hora em hora puxa os relatórios do PC.
- **Fase 3 (cérebro do chat) pronta, falta testar no PC com chave de API:** Claude Opus/Sonnet/Haiku 5.5 por chave de API (guardada no cofre do Windows), seletor de modelo no próprio chat (troca na hora), resposta aos poucos, o chat lê o que está na tela (notas, textos, nomes, ligações), memória `projeto.md` (8 seções, atualizada pelo Haiku a cada resposta) e `conversa.md`, em `Documentos\OZ AI Studio\Projetos\Novo projeto`. Roteiro: `docs/testes/oz-ai-studio-fase3.md`. Motor: 56 testes; tela: 23.
- **Tela salva no projeto** (`tela.json` + cópias em `arquivos/`) e **Loja de modelos** (botão Modelos: busca, filtros, estrelas, selo, baixar com um clique, aviso de modelo pesado com sugestão). Falta testar no PC. Motor: 63 testes; tela: 29.
- **Gerar imagem pelo chat (Z-Image Turbo):** o Claude chama a ferramenta `gerar_imagem` (escreve o prompt em inglês), o app manda o fluxo oficial para o ComfyUI e a imagem cai num bloco na tela ("Gerando…" → imagem, ou o motivo do erro). Comando `oz-ai gerar-imagem` para testar sem chave. Motor: 73 testes; tela: 30. BUG-0019 (teste instável no Linux) corrigido.
- **Vídeo pelo chat (Wan 2.2 5B, fluxo oficial):** ferramenta `gerar_video` (1–5 s, 960×544 na 3060), inclusive animando uma imagem da tela pelo número do bloco (a imagem vai para `ComfyUI/input/oz`). Comando `oz-ai gerar-video`. Motor: 76 testes; tela: 31.
- **Música pelo chat (ACE-Step 1.5 Turbo, fluxo oficial):** ferramenta `gerar_musica` (estilo em tags, letra com [Verse]/[Chorus] ou instrumental, 10–240 s, idioma). Comando `oz-ai gerar-musica`. Motor: 78 testes.
- **IA local no chat (Ollama):** seletor mostra os modelos instalados no Ollama; sem chave; mesma memória e ferramentas. Comando `oz-ai chat local:<modelo>`. Formato do Ollama não testado de verdade (só com servidor de mentira): falta o PC. Motor: 85 testes; tela: 33.
- **Animar / Variar nos blocos de imagem** (sem chat): o resultado nasce ao lado, ligado ao bloco de origem; blocos gerados guardam a descrição usada. Tela: 37 testes.
- Comandos `oz-ai loja <pasta>` e `oz-ai baixar <pacote> <pasta>` (sugestão do PC, para baixar e testar sem a tela).
- **Teste real no PC (16/11, madrugada, pelo terminal):** downloads da Loja ok (Z-Image 27 min, Wan 36 min, ACE 22 min); imagem Z-Image 10–20 s 1344×768 bonita; vídeo Wan 3 s em ~4 min; música ACE 30 s em 16 s; chat local qwen3.5:9b ok. BUG-0020 (selo vermelho com 15,9 GB) corrigido; o app liga o Ollama sozinho.
- **Voz (Chatterbox) pronta para testar:** instalação de um clique na Loja (pacote "Chatterbox (voz)"), motor de voz ligado sozinho, ferramenta `gerar_voz` (português e mais 22 idiomas, clona voz de um áudio da tela). Comandos `oz-ai voz-instalar` e `oz-ai falar`. Motor: 93 testes; tela: 39; servidor de voz: 6.
- **Pedidos do dono do teste de tela (16/11):** tela inicial com projetos, novo projeto e Modelos de IA; vários projetos (pasta cada um); botão Salvar e Ctrl+S; chat com Ctrl+Enter. Motor: 96 testes; tela: 42.
- Próximos marcos: (4) mais modelos na Loja (pedido do dono), (precisa de nós extras no ComfyUI, ex.: Chatterbox) + bancada de testes com estrelas medidas
  + bancada de testes com estrelas. Pendente: termos da Anthropic sobre assinatura Pro/Max.
- Nome provisório: OZ AI Studio.

## Cores: HEXA, copiar/colar e conta-gotas (14/11)

- Seletor de cor único (`app/seletor_cor.rs`) em todos os lugares: HEXA, copiar/colar (botões e Ctrl+C/V), conta-gotas no visor com lupa (também escolhe a faixa no HSL). Falta conferir no app real.

## Anotações da 0.1.8: timeline, marcadores, configurações, legendas (14/11)

- **Rolagem vertical:** a timeline do motion (camadas + sub-linhas + VÍDEO/ÁUDIO) também ganha a
  barra vertical quando não cabe; nas duas, a roda do mouse sobre a coluna dos nomes rola na
  vertical (Shift+roda na área dos clipes continua valendo). A régua é redesenhada por cima ao rolar.
- **Régua do motion sem tempo negativo:** antes do começo (e depois do fim) do motion a régua fica
  escurecida e sem números.
- **Marcadores com nota ("pin")** (`app/marcadores_ui.rs`, funções em `edicao.rs`): botão ou M põe
  um marcador no cursor e abre a caixinha de nota (opcional, Enter guarda, Esc fecha); 6 cores;
  alfinete na régua (com ponto quando tem nota); mouse em cima mostra a nota; dois cliques editam;
  arrastar move; botão direito troca a cor, edita ou apaga; botão "Lista de marcadores" na barra da
  timeline abre a lista para navegar e apagar. Guardados nos marcadores da sequência do FilmCraft
  (comentário + cor), então vão no projeto e entram no Ctrl+Z. M num marcador existente abre a nota
  (não apaga mais). Marcadores dentro do motion (comp.markers) ficaram para depois.
- **Configurações do projeto refeitas no visual v2:** título e subtítulo, seções em cartões,
  proporção em cartões com o desenho do formato, resolução e FPS como controle segmentado, tamanho
  do quadro com cadeado de proporção, resumo ("1080×1920 · 30 FPS · 9:16"), Cancelar/Aplicar.
- **Legendas automáticas:** a prévia animada dos estilos saiu de dentro do cartão (cortava o "Pop")
  e virou uma dica ao lado com o quadro inteiro (288×162); vale para a janela e o painel.
- Falta: conferir no app real.

## Prévias ao passar o mouse e qualidade da prévia (14/11)

- **Catálogo de efeitos:** a dica mostra uma prévia animada (220×124, 12 quadros a 12 fps) do efeito
  num "oz" grande sobre o degradê da OZ, animando o parâmetro principal (desfoque, intensidade…) ou
  alternando sem/com o efeito. Gerada numa thread própria com cache (`app/previa_hover.rs`,
  `oz-ponte/src/amostra.rs`); "gerando…" enquanto não fica pronta. Áudio, controles de expressão,
  utilitários, canal 3D e vídeo imersivo ficam só com o texto.
- **Presets:** cartão do pack toca o preset em loop com o mouse em cima (16 quadros, baixa
  resolução, cache por arquivo) e volta à miniatura parada ao sair; a galeria de estilos de legenda
  toca a legenda ("fala galera bora pro vídeo") no cartão.
- **Qualidade da prévia como no After:** Automática, Cheia, Metade, **1/3** e 1/4; modo **Rascunho**
  (sem desfoque de movimento e sem efeitos pesados — lista em `oz-ponte/src/rascunho.rs`) só na
  prévia; botão compacto no transporte (à direita da duração; clique abre o menu), **Ctrl+J** alterna
  Cheia → Metade → 1/4, aviso "Prévia em 1/2 · rascunho" no canto do visor. Exportando, o rascunho
  é desligado para todos os motions (registro de exportações em andamento): sai sempre completo.
- Falta: conferir no app real (visual do botão no transporte, fluidez das prévias).

## Cor de verdade e galeria de transições (14/11)
- **COR** do clipe de vídeo virou color grading (o Lumetri do FilmCraft por baixo; vai no desfazer, um gesto = um passo, e na exportação): Look pronto no topo; cartões Básico (exposição, contraste, realces, sombras, brancos, pretos, temperatura, matiz, vibração, saturação), Rodas de cor (3 rodas desenhadas + luminância), Curvas (RGB, vermelho, verde, azul; clicar cria ponto, dois cliques tiram), HSL (8 faixas de cor; matiz/saturação/luminância só daquela cor, montado com as curvas Matiz×… do Lumetri), LUT (.cube 1D/3D conferido pelo leitor próprio `lut.rs`, intensidade, lista da pasta %APPDATA%/oz-video/luts com amostra de cores) e Antes/depois (segurar o botão; não entra no desfazer). Código: `cor.rs`, `lut.rs`, `app/cor_ui.rs`.
- **Transições**: aba nova no painel da esquerda e botão no trilho; 15 tipos (os 7 de antes + Zoom, Giro, Íris, Cortina, Desfoque de movimento, Chicote, Clarão, Glitch) com prévia A→B feita pelo motor do FilmCraft numa thread. Arrastar para o corte aplica centrada (destaque do corte durante o arraste); dois cliques aplicam no corte mais perto do cursor; bloquinho na timeline clicável (tipo e duração no inspetor), Delete tira. Código: `app/transicoes_ui.rs`, funções de corte em `edicao.rs`.
- Fora por ora: conta-gotas no visor para o HSL; LUT de entrada (só a criativa está na tela).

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
- **Agentes especializados (26/10)** em `.claude/agents/`: testador de bugs, designer, UX/UI, professor (design instrucional) e revisor de código. Ainda não foram usados numa tarefa real.

- **Estudo do SupoClip (27/10)** em `docs/estudos/supoclip.md`: como ele acha os cortes, acerta as bordas e enquadra em 9:16; ideias para o OZ Studio e pontos para o dono decidir. Só ideias: a licença (AGPL) não deixa usar o código.

## Em andamento

Nada pela metade.

## Limitações conhecidas (ainda não é editor)

- **Investigar (23/10):** com o espaçamento vertical global do tema em 6 px (`spacing.item_spacing`), clicar num preset da aba Presets travou o app no teste de tela (laço sem fim, memória subindo). Com o padrão do egui não acontece. Suspeita: layout do egui_dock com o painel da esquerda; reproduzir no app real antes de mexer de novo no espaçamento.

- Mudanças feitas dentro do motion são gravadas na hora no `.ozmotion` (não entram no "•" de não salvo).
- Legendas: transcrição real conferida em 22/10 (whisper-base, fala em português de 10 s em 2,5 s; vícios "né"/"tipo" achados). Falta testar com vídeo gravado de verdade (áudio de câmera/microfone).

## Cortes (13/11): primeira versão feita

Decisão do dono: os cortes estilo OpusClip ficam **dentro do OZ Vídeo** (não num app separado), completos já na primeira versão. Feito e no Git:

- **Motor** (`cortes.rs`): pela fala (blocos de 12 min para o Claude, nota 0–100, repetidos tirados, bordas em frases) e pela live (relatório do OZ Live: clipa, marcação, doação e chat agitado viram janelas juntadas e ordenadas pela força).
- **Montagem** (`cortes_fluxo.rs`): cada corte vira um projeto aparado, com a fala guardada, legenda e formato 9:16.
- **Tela** (`app/cortes_tela.rs`, botão "Achar cortes num vídeo longo" na tela inicial): vídeo + relatório com ajuste de diferença → análise em segundo plano com progresso e cancelar → lista (nota, título, duração, motivos, prévia por quadro, editar título/descrição/começo/fim) → exportar os aprovados em 9:16 (legenda de preset + seguir rosto) ou abrir um corte no editor.
- **Sem chave do Claude:** live funciona (momentos sem título e sem nota); fala vai "pelo site", parte por parte.
- **IA** (`ia.rs`): `pedir_json`, `pedido_site`, `achar_json` servem para qualquer tarefa.
- Conferido de ponta a ponta com um vídeo real de 2 min e um relatório de exemplo: 2 momentos, 2 arquivos 1080×1920 com legenda. Roteiro para o dono: `docs/testes/roteiro-cortes.md`.
- Atalhos de conferência sem mouse: `--cortes --cortes-video=<arquivo> --cortes-relatorio=<json> --cortes-analisar --cortes-exportar`.

**Ainda não testado:** o caminho pela fala com a chave do Claude numa chamada real (este PC não tem chave salva); "pelo site" e "Abrir no editor" só passaram pela compilação e pelos testes de lógica; live longa de verdade com relatório real.

**Falta / depois:** prévia com som e play; link do VOD baixando só as janelas; aba Desempenho; publicação direta; trocar o detector de rosto pelo YuNet; relatório com `deslocamentoVodMs` de várias plataformas (hoje usa "obs" ou o primeiro).

## Motion na lógica do After (14/11): painéis e IA

Pedido do dono: adiantar ao máximo a parte "After Effects + IA". Feito, testado e no Git:

- **Efeitos (esquerda, com o motion aberto):** o catálogo inteiro do motor (mais de 300 efeitos, os mesmos do After), em categorias em português, com busca. Dois cliques (ou o "+") aplicam no elemento escolhido.
- **Controles de efeito (direita, aba Efeitos):** cada efeito com liga/desliga, subir/descer, duplicar, voltar ao padrão e remover; todos os parâmetros editáveis (número, ponto, cor, chave, lista, outra camada, texto), com cronômetro e keyframe nos que animam. Parâmetros que não valem para a opção escolhida somem, como no After.
- **Camada (direita):** modo de mesclagem (19 modos), pai, recorte por outro elemento (track matte: transparência ou brilho, normal ou invertido), desfoque de movimento, efeitos ligados, camada de ajuste, solo e guia. Embaixo, o motion inteiro: chave geral do desfoque de movimento, obturador e amostras.
- **Novo elemento:** texto, forma, sólido, camada de ajuste, nulo e duplicar o escolhido.
- **Criar com IA:** a pessoa descreve a animação; o Claude devolve um roteiro que vira elementos, keyframes, entradas prontas, efeitos, modo e pai. Com a chave, um clique; sem ela, pelo site (copiar o pedido, colar a resposta). Um Ctrl+Z desfaz tudo.
- **Código:** `oz-ponte/src/efeitos.rs`, `camadas.rs`, `roteiro_motion.rs`; tela em `oz-video/src/app/painel_motion.rs`.
- **Conferência sem mouse:** `--abrir-motion --efeitos-demo`, `--abrir-motion --camada-demo`, `--abrir-motion --ia-motion-demo` (com `--ia-motion-janela` para ver a janela).
- 230 testes passando (`cargo test --workspace`). Roteiro para o dono: `docs/testes/roteiro-motion-after.md`.

**Ainda não testado:** "Criar com IA" com uma resposta real do Claude (nem pela chave, nem pelo site: só roteiros escritos à mão); a maioria dos 300 efeitos só foi conferida por "entra na camada e aparece no painel", não pelo resultado na imagem; exportação de um motion com efeitos, recorte e desfoque de movimento.

**Limites conhecidos:** parâmetros de caminho, degradê e arquivo aparecem como "—" (sem editor ainda); nomes de efeito e parâmetro em inglês; trocar de pai lê o pai no meio do motion (se o pai tem animação longa, pode haver diferença em outros instantes); o pacote para o After ainda não leva efeitos, modo, pai e recorte.

**Falta do After (por ordem de valor):** máscaras desenhadas na camada (com modos e suavização); editor de curvas (Graph Editor); aparar começo e fim de cada camada na timeline do motion; animadores de texto (letra por letra); precomposição; expressões; câmera e 3D; marcadores.

## Visual v2 e ferramentas de motion (14/11, tarde)

Instalado como **0.1.4** neste PC (não publicado). Tudo no Git, 165 + 81 testes passando.

- **Visual v2** (protótipo aprovado em `docs/prototipo/v2/`): tons de cinza, cada função num painel com cantos de 10 px e 10 px de espaço; trilho de ferramentas à esquerda com ícone e nome (`app/trilho.rs`); inspetor em cartões; barra de ferramentas da timeline (`app/barra_timeline.rs`).
- **Seleção múltipla no motion** (`app/selecao_motion.rs`, `oz-ponte/src/selecao.rs`): prancheta (Shift/Ctrl, caixa de seleção, mover/escalar/girar o grupo), lista no jeito do After (olho, solo, cadeado), timeline (Ctrl soma, Shift intervalo), Ctrl+A, Esc, setas, Delete, Ctrl+D, painel Alinhar/Distribuir.
- **Barras do motion** (`oz-ponte/src/barras.rs`): pontas aparam, meio desliza com a animação; Alt+[ / Alt+]; Escalonar N quadros.
- **Editor de curva** (`oz-ponte/src/curva.rs`, `app/curva_ui.rs`): alças de influência/velocidade e 6 modelos.
- **Agente `motion-designer`** em `.claude/agents/`; primeiro relatório em `docs/testes/motion-designer-2026-11-14.md`. Estudo da Mister Horse em `docs/estudos/mister-horse.md`.
- Conferência sem mouse nova: `--abrir-motion --curva-demo`.

**Pedido do dono (14/11): no fim de tudo, passar as skills `impeccable` (auditoria e acabamento visual do app inteiro) e `emil-design-eng` (micro-interações: alças, arrastes, transições).**

**Falta (pelo relatório do agente):** máscaras; animadores de texto por letra/palavra; cores mestras do preset; pick whip do Pai; nomes dos efeitos (inglês × português: dono decide); tela inicial no visual v2; sistema de presets com entrada/saída/efeito (estudo Mister Horse).

## Batidas e movimentos de câmera (14/11, noite)

- **Batidas** (`crates/oz-video/src/batidas.rs`, ideia do librosa/ISC reescrita em Rust, FFT própria, sem dependência nova): envelope de ataques (fluxo espectral), BPM por autocorrelação (preferência perto de 120) e batidas por programação dinâmica. Roda numa thread com progresso e cancelar. Testes com cliques sintéticos a 90/120/140 BPM, com e sem ruído.
- **Cartão BATIDA** no clipe de música (`app/batidas_ui.rs`) e botão **Batida** no trilho: "Achar as batidas", BPM, "A cada 1/2/4", "Marcar batidas" (marcadores, um Ctrl+Z), "Cortar na batida" no vídeo escolhido (um Ctrl+Z) e "Ímã nas batidas".
- **Movimentos de câmera** (`movimentos.rs`, ideias das receitas do video-shotcraft/Apache-2.0, nomes e números nossos): 22 movimentos (zoom lento/saindo, soco, panorâmicas, subir/descer, deriva, tremor de mão/impacto, batida, giro, zoom dramático, respiro, aproximação, paralaxe, chicote entrada/saída com desfoque direcional, mergulho entrada/saída, balanço, zoom em degraus). Cartão **MOVIMENTO** (`app/movimentos_ui.rs`) em vídeo/imagem: intensidade 0–200%, "Sincronizar com batidas" (Soco, Batida, Tremor de impacto, Zoom em degraus), Aplicar/Tirar, um passo no Ctrl+Z.
- Falta: teste do dono com música real (roteiro em `docs/testes/roteiro-batidas-movimentos.md`); prévia do caminho do movimento; batidas guardadas só enquanto o app está aberto (não vão para o `.ozvideo`).

## Mola, animador de texto, legendas e looks (14/11, noite)

- **Mola** (`oz_ponte::mola`): oscilador amortecido (rigidez/amortecimento) amostrado em um keyframe
  por quadro entre o keyframe no cursor e o próximo; termina exatamente no destino. Modelos Mola
  suave, Mola elástica, Quique (+ POP para presets). Linha "MOLA" no editor de curva; escolher
  uma curva de Bézier tira a mola. Ctrl+Z desfaz.
- **Animar por parte** (`oz_ponte::animador_texto`): animador de texto do After com seletor em
  rampa (Offset animado); letra/palavra/linha, Subir/Aparecer/Desfocar/Escalar/Máquina de escrever,
  atraso, duração, ordem (esquerda, direita, centro, aleatória). Cartão "ANIMAR POR PARTE" no painel
  do texto (`app/animador_ui.rs`, fechado por padrão). Limite: duração de cada parte ≤ N × atraso.
- **Legendas Pulso e Caixa** (galeria de legendas): Pulso = página com pop 80→105→100 e palavra
  falada com cor + 100→112→108 por animador de texto, 1 q antes da fala; Caixa = retângulo
  arredondado que desliza até a palavra em 3 q.
- **Presets**: Estalo, Selo Redondo e Chamada com mola de verdade; novos Cascata (por letra) e
  Palavra a Palavra (por palavra) no OZ Motion (15). Pack embutido novo **OZ Looks** (8 camadas de
  ajuste). Fichas em `docs/testes/presets-oz-motion.md`; imagens em `C:\jtmp\presets2`
  (`cargo test -p oz-video presets2_png -- --ignored`).
- **Criar com IA**: regras do repertório nas instruções; curvas mola_suave/mola_elastica/quique e
  `por_parte` no roteiro.
- Testes: `cargo test -p oz-ponte` 94 ok; `cargo test -p oz-video` 188 ok. Sem commit (outro agente
  trabalhando em paralelo).

## Ajustes do teste do dono 0.1.6 (14/11)

- **Importar só põe na Mídia** (Ctrl+I, Arquivo › Importar, arrastar para a janela) e abre o painel Mídia; `.ozmotion` continua indo para o cursor e `.ozpack` instala. BUG-0006.
- **Painel Mídia em grade**: cartões 16:10 com miniatura (quadro a 1/3 da duração, montado nas threads do servidor de quadros e guardado em cache), duração no canto e nome embaixo; áudio mostra uma onda; botão Lista/Grade. Pastas, renomear, botão direito e dois cliques continuam.
- **Caixa de seleção na timeline**: arrastar num vazio das trilhas escolhe todos os clipes que a caixa encosta (Shift/Ctrl somam); clicar no vazio limpa; Ctrl+clique soma/tira; arrastar na régua move o cursor. Arrastar um clipe de uma seleção de vários move todos juntos (um passo do Ctrl+Z, `edicao::mover_varios`; cada um fica na sua trilha). BUG-0007.
- **Arrastar da Mídia (e dos Presets) para a timeline**, com fantasma no tempo de destino e ímã; trilha incompatível ou ocupada → primeira trilha livre do tipo (`edicao::colocar_item_em`). Presets entram no tempo, mas a trilha é escolhida pelo motor.
- **Configurações do projeto** (clicar na pílula do topo ou Arquivo › Configurações do projeto): proporção 16:9/9:16/1:1/4:5/21:9, 720p/1080p/4K, largura e altura livres, FPS 23,976–60, "Ajustar o conteúdo ao novo quadro" (`sequence.settings` com `scaleMotion`). Ctrl+Z desfaz. Cor de fundo ficou de fora: o FilmCraft não tem cor de fundo da sequência.
- **Barras de rolagem** na timeline: horizontal (janela de tempo, polegar do tamanho do que cabe, junto com o zoom; também no motion) e vertical (só quando as trilhas não cabem; só na timeline principal).
- **Divisória arrastável** entre os nomes das trilhas e os clipes (90 px até 40% da timeline), guardada em `%APPDATA%/oz-video/timeline.json`; nomes cortam com "…" só quando não cabem. Área de pegar das divisórias entre painéis aumentada (6 px a mais de cada lado).
- **Depois do teste da 0.1.7:** o arraste da Mídia para a timeline foi refeito para não depender do `drag_started` do egui (BUG-0008); a causa exata não reproduziu em teste. A grade da Mídia ganhou zoom (deslizador e Ctrl + roda, de 1 a 5 colunas) e ícones desenhados de Lista e Grade; a escolha fica em `%APPDATA%/oz-video/midia.json`. Zoom para perto e para longe não anda mais a timeline (BUG-0009).
- **Redimensionar livre no motion** (Illustrator): 8 alças; o lado muda só uma medida, o canto as duas (Shift mantém a proporção, Alt a partir do centro). Formas mudam largura e altura de verdade; texto, imagem e grupos ganham escala X/Y. Cursor certo em cada alça, um Ctrl+Z por gesto (`oz_ponte::redimensionar`). Na timeline principal (clipes no visor) continua a escala uniforme.
- **Motion estica na timeline** pelo fim (BUG-0010): a entrada fica, a saída vai para o fim novo. Pelo começo ainda não.
- **Copiar/colar** (BUG-0011): na timeline (eventos do Windows) e camadas no motion, também entre motions.
- **Presets editáveis**: auditoria automática de todos os presets embutidos (nada travado; escondidas só os recortes; texto troca, forma muda, efeitos e keyframes aparecem). O Corte de Luz sincroniza as "Letras do brilho" com o título. O Nível rápido mostra os outros textos e as cores das formas.
- **Prévia ao passar o mouse** nos cartões de vídeo da Mídia: a posição do mouse escolhe o quadro (16 quadros pequenos por mídia, montados fora da tela e guardados), com uma linha fina; imagem fixa não muda; no áudio a linha anda sobre a onda.
- Falta: teste real do dono; publicar.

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

- **OZ Studio = OZ Clips + OZ Vídeo?** O dono falou (27/10) que o OZ Studio mistura os dois. Hoje está registrado que o OZ Vídeo é editor livre e o corte chega pronto do OZ Clips. Confirmar se a escolha de cortes entra no Studio, e se pode haver nota do tipo "gancho forte / se entende sozinho" (está decidido: sem nota de viralidade). Ver `docs/estudos/supoclip.md`.
- **App de cortes com o OZ Live** (ideia do dono, 27/10): respostas e perguntas em `docs/ideias/app-de-cortes.md`. Já respondido: VOD, só nos pontos marcados, app local (caminho A), hora = tempo da live. Decidido: app próprio e local; nele ajuste rápido, legenda com presets limitados, vinheta e música; refinamento no OZ Vídeo. Decidido também: três níveis (OZ Clips / app novo "OZ Vídeo Viral", provisório / OZ Vídeo) e nota de viral só no app novo. Publicação decidida como objetivo (subir uma vez, agendar em todas, título/tags por rede). Começa com o "assistente de postagem" (sem aprovação das redes); automático depois. Falta: nome; linguagem do OZ Clips (dono confere); relatório de exemplo (dono vai mandar); dados do criador: aba "Desempenho" no app novo, com planilhas das redes (confirmada; sem juntar com o OZ Analytics).

- Nome e conteúdo da terceira suíte (OZ Aim, OZ Music, OZ Link) e onde entra o OZ Boost.
- Monetização depois do lançamento (OZ Suite Pro, packs pagos): ideias em `docs/decisoes.md`, nada decidido.
- Configuração mínima de PC.
- Atalho que abre a roda de ferramentas (hoje Q, provisório) e o que vai em cada posição.
- Curvas Overshoot, Bounce e Elastic da roda (o plano pede; o EffectCraft não tem pronto: precisam de expressão ou de keyframes extras).
- Qual fonte larga a identidade OZ usa de fato (o protótipo usou Unbounded).
- Como o arquivo do corte chega do OZ Clips (abrir direto no OZ Vídeo?).
- Pasta local onde ficam os vídeos de teste.

## Máscaras, entrada v2, batidas salvas e OZ Textos (14/11)

- **Máscaras** (`oz_ponte::mascaras`): retângulo, elipse e por pontos (caneta); modo Somar/Subtrair/Intersecção/Nenhum, inverter, suavizar, expansão, opacidade, cronômetro do caminho e dos números, renomear, apagar, mover ponto. Conferido renderizando (recorta, feather suaviza, inverter inverte, caminho anima). Cartão MÁSCARAS no inspetor do motion (`app/mascaras_ui.rs`) com + Retângulo, + Elipse, + Desenhar (caneta vira máscara da camada); contorno e pontos arrastáveis na prancheta. "Criar com IA" aceita `mascara` (retângulo/elipse com feather/inverter).
- **Tela de entrada v2** (`app/entrada_v2.rs`): marca na fonte After, painel "Novo projeto" com 16:9, 9:16, 1:1, 4:5 e Personalizado (resolução · FPS, 24/30/60), ações à direita (Abrir, Exemplo, Cortes, Configurações) e Recentes em grade (inicial do nome + data; o projeto não guarda miniatura). Print automático não feito: o egui_kittest está sem o recurso wgpu (mudaria dependências).
- **Batidas salvas**: `<projeto>.ozbatidas.json` ao lado do .ozvideo (clipe, mídia, BPM, batidas); voltam ao abrir (`batidas_salvas.rs`).
- **Pack OZ Textos**: 18 textos animados (`presets_texto.rs`, ficha em `docs/testes/presets-oz-textos.md`).
- Testes: `cargo test --workspace` tudo ok (oz-ponte 108, oz-video 235). Sem commit.

## Motion: estilos de texto, bugs da 0.1.8 e opções em ícones (14/11, agente M)

- **Estilos de texto** (`oz_ponte::estilos_texto`): Tudo em maiúsculas, Versalete, Itálico (usa o estilo Italic/Bold Italic da família se existir; senão inclina), Sobrescrito, Subscrito (do próprio motor, sem reescrever o texto), Sublinhado e Tachado (o EffectCraft não desenha: camada de forma fina "Sublinhado · Nome", filha do texto, travada, refeita a cada edição em `editar_motion`; não acompanha animador letra por letra). Texto inteiro e por palavra; linha de ícones no cartão TEXTO e no da palavra (`app/estilos_texto_ui.rs`).
- **Bugs**: BUG-0012 (modo de mesclagem vai para o clipe quando todas as camadas usam o mesmo), BUG-0013 (nulo clicável no visor; arrastar filho no espaço do pai), BUG-0014 (recorte esconde o molde), BUG-0015 (máscara desenhada usa a transformação do cursor, com pai).
- **Ícones** (`app/icones_motion.rs`, desenhados no app, tons de cinza): entradas prontas, efeitos e ordem do animar por parte, modos de máscara.
- Testes: oz-ponte 118 ok. oz-video 255 ok e 1 falha que não é desta parte (`testes_tela::painel_liga_a_animacao_e_cria_keyframe`: o clique no cronômetro "Animar rotação" não liga; continua falhando com a linha de estilos e a sincronização do modo desligadas; o botão está dentro da janela; provável mudança de outro agente no painel, a conferir). Sem commit.
