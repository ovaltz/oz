# Decisões

Formato: data · decisão · motivo. A mais nova no topo.
Decisão de produto é do dono; a IA registra.

## 2026-10-23 — OZ Design: foco total no Vetor antes das outras abas

### Produto (o dono decidiu)
- **Pausar as outras abas** (Páginas, Apresentação, Telas, Guia da marca, desdobramento, ponte com o OZ Vídeo) até o Vetor ficar pronto.
- **Focar em arrumar e finalizar a aba Vetor e o app em si:** painéis e tudo o que falta, porque o app ainda está cru. Só depois partir para as outras abas.

## 2026-10-23 — OZ Design: pedidos do dono depois do primeiro teste

### Produto (o dono pediu)
- Abrir `.ai`, SVG, PDF e EPS editáveis; Ctrl+A no texto; dois cliques na bolinha do texto trocam linha ↔ caixa; cantos das formas (arredondado e outros); cor por HEX, RGB e CMYK; novo documento escolhendo CMYK ou RGB, com sangria e margens; mais respiro na janela Exportar e nos painéis; painéis móveis como no OZ Vídeo.

### Técnico (a IA decidiu; impacto registrado)
- **Painéis com `egui_dock` 0.21.1**, a mesma biblioteca e versão do OZ Vídeo: Camadas (com Símbolos), Pranchetas, Visor (com a faixa de ferramentas) e Propriedades se arrastam, juntam em abas e redimensionam; layout em `%APPDATA%/oz-design/layout.json`; "Restaurar layout padrão" no menu Exibir e no botão direito da aba. O código de layout é uma cópia adaptada do OZ Vídeo; dá para levar ao `oz-nucleo` quando o Vídeo passar a usar o tema comum.
- **Formatos de gráfica** do novo documento vêm em mm, CMYK, 3 mm de sangria e 10 mm de margem (4 mm no cartão de visita), valores comuns de gráfica; tudo editável na janela. As margens viram guias da prancheta (o motor não tem "margem" como o InDesign); o PDF sai com a sangria do documento e marcas de corte.
- **CMYK de verdade:** a cor digitada em CMYK fica guardada como tinta no motor; a cor feita em RGB mostra a conversão pelo perfil de cor ativo.

## 2026-10-23 — OZ Design publicado no OZ Suite (Dark), versão 0.1.0

### Produto (o dono decidiu)
- **Subir o OZ Design no OZ Suite como app Dark, igual ao OZ Vídeo.**

### Técnico (a IA decidiu; impacto registrado)
- Instalador `oz-design.iss` no modelo do OZ Vídeo: AppId `OZSuite_ozdesign`, `Programs\OZ Design`, `ozdesign_setup.exe`; ícone próprio dentro do .exe (ponta de caneta, mesmo estilo do ícone do OZ Vídeo).
- **Caminho gráfico de reserva:** se a placa de vídeo não iniciar pelo caminho padrão (DirectX 12 no Windows), o app se reabre pelo Vulkan e depois pelo OpenGL, em vez de fechar. Achado ao testar o .exe no Wine.
- A 0.1.0 foi compilada para Windows na nuvem (mingw + Inno Setup no Wine) e testada no Wine. Passo a passo em `docs/testes/publicar-oz-design.md`.

## 2026-10-23 — OZ Design: fundo da mesa branco e editável

### Produto (o dono decidiu)
- **O fundo em volta das pranchetas é branco por padrão**, como o dono usa no Illustrator, **e editável** (Exibir › Cor do fundo: Branco, Cinza claro, Cinza médio, Cinza escuro, Preto (OZ) ou outra cor). · A interface continua monocromática escura; só a mesa de trabalho segue o costume do Illustrator.

### Técnico (a IA decidiu)
- A escolha fica em `%APPDATA%/oz-design/preferencias.json` (vale para todos os documentos).
- Em fundo claro as guias são ciano (como no Illustrator); em fundo escuro, o amarelo de guia do Studio. Pranchetas com contorno fino e sombra leve para aparecerem em qualquer fundo.

## 2026-10-23 — OZ Design, Fase 1 (aba Vetor)

### Técnico (a IA decidiu; impacto registrado)
- **Crate `oz-nucleo` (núcleo comum do Studio)** com o tema, os ícones de ferramenta e a roda de ferramentas, vindos do OZ Vídeo. O OZ Design usa desde já; o **OZ Vídeo continua com as cópias** dele até uma sessão no PC do dono (aqui na nuvem o app do Vídeo não compila: depende do Windows), para não mexer no Vídeo sem testar.
- **Formato `.ozdesign` = zip** com `ozdesign.json` (manifesto com versão) e o conteúdo de cada aba no formato do motor (`vetor.vectorcraft` hoje; Páginas e Telas entram como novos arquivos no mesmo zip). Zip porque o arquivo vai juntar várias abas e imagens.
- **Ferramentas do VectorCraft por baixo** da nossa interface (Seleção, Seleção direta, Caneta, Texto, Retângulo, Elipse, Estrela, Linha). Lógica de interação do Illustrator, aparência nossa.
- **Desenho da seleção feito por nós** (o VectorCraft desenha isso na interface dele, que não usamos).
- **Exemplo** (Arquivo › Abrir exemplo, `oz-design --exemplo`): cartaz 1080×1350 feito por comandos.

## 2026-10-23 — OZ Design, Fase 0 (teste de junção)

### Técnico (a IA decidiu; impacto registrado)
- **Motores presos** no `Cargo.toml`: vectorcraft `4a7cba0d`, designcraft `e74208dd`, slidecraft (DeckCraft) `b47195fe`, figcraft `80f91632`. Crate novo `oz-design-ponte`.
- **krilla e hayro no craft-libs `ca50d63`** para todos os motores (o mais novo dos três commits que eles usam; contém os outros). Mudança no OZ Vídeo: `hayro-jbig2` passa do crates.io para o craft-libs, mesma versão 0.3.0; `effectcraft-pdf` compila e os testes do `oz-ponte` passam.
- **Peça na Apresentação em EMF**, não SVG: o DeckCraft não desenha SVG (lacuna conhecida deles). Como o comando de inserir imagem recusa EMF, a ponte insere em PNG e troca a mídia por EMF no modelo do DeckCraft. O `.pptx` sai com o EMF (vetor). Testar no PowerPoint de verdade.
- **Nas Telas a ponte troca a peça** (apaga e importa de novo no mesmo lugar), porque o FigCraft importa SVG como camadas editáveis, sem vínculo. Edição feita na peça dentro da tela se perde ao atualizar: decidir na Fase 4 (travar a peça nas Telas ou virar componente).
- Detalhes em `docs/arquitetura-design.md`.

## 2026-10-23 — OZ Design: respostas do dono ao plano

### Produto (o dono decidiu)
- **Nomes das abas:** ficam os provisórios (Vetor, Páginas, Telas); ajustar depois.
- **Vetor primeiro** depois do teste de junção.
- **Sem loja de modelos prontos.** No lugar: a pessoa cria uma **peça-chave** no Vetor e o app **desdobra automaticamente** em Páginas para os formatos que ela pedir, criando variações **dentro do brandbook (Guia da marca)** cadastrado antes. · Uma peça de mídia vira a campanha inteira seguindo o guia da marca.
- **Guia da marca nos dois jeitos:** preencher no app e importar o PDF do brandbook (o Claude lê e monta; a pessoa confere).
- **Desdobramento em Páginas e também direto no Vetor.**
- **`.ozdesign` abre no OZ Vídeo** como um `.ai` abre no After Effects (camadas separadas, prontas para animar).
- **O dono tem arquivos reais** em todos os formatos (`.ai`, EPS, `.idml`, `.pptx`, `.fig`, PDF, SVG) para testar a importação. Ficam fora do repositório; a lista vai em `docs/testes/arquivos-design.md`.

## 2026-10-23 — Começo do OZ Design (conversa no Claude Code)

### Produto (o dono decidiu)
- **Público: todo tipo de trabalho com o mesmo peso** (redes/lives, identidade, ilustração, livro/revista, apresentação, telas).
- **Cria-se no Vetor; as outras abas fazem o que cada programa tem de melhor.** Ex.: diagramação de livro/revista nas Páginas, protótipo nas Telas. · A pessoa foca no que a aba faz bem, sem refazer a arte em cada uma.
- **Peças do Vetor entram nas outras abas como Smart Object** (vinculado, não cópia), também para imagens e vetores de fora. · Para não pesar e facilitar a importação.
- **PowerPoint junto com a parte de InDesign**: a mesma aba, com animações de entrada, saída, transição e animação simples de texto. Condição do dono: exportar `.pptx`; senão, descartar. · Conferido: o motor DeckCraft abre e salva `.pptx` com animações e transições (alfa; testar com apresentações reais).
- **Figma do mesmo jeito**: o visual complexo vem do Vetor; nas Telas, o que o Figma faz de melhor.
- **Um documento só** (`.ozdesign`) para todas as abas.
- **Formatos na primeira versão:** EPS, PDF, SVG, PNG, JPG, `.ai`, `.pptx`, `.idml` e `.fig`.
- Isso substitui a ordem anotada em 20/10 ("Illustrator + InDesign, depois slides e camada tipo Figma"): agora as quatro partes fazem parte do plano, com o Vetor no centro.

### Técnico (a IA decidiu; impacto registrado)
- **Motores do ArtCraft como bibliotecas, interface nossa:** VectorCraft (Illustrator), DesignCraft (InDesign), DeckCraft (repositório `slidecraft`, PowerPoint) e FigCraft (Figma), todos MIT OU Apache-2.0, mesma base do OZ Vídeo (Rust 1.95, egui 0.36). Versões olhadas em 23/10: vectorcraft `4a7cba0d`, designcraft `e74208dd`, slidecraft `b47195fe`, figcraft `80f91632` (ainda não presas no `Cargo.toml`; isso acontece na Fase 0).
- **"Um documento só" na prática:** um arquivo com uma biblioteca de peças compartilhada; o conteúdo de cada aba fica no modelo do seu motor. A ponte entre eles é o Smart Object (imagem em cache na tela, vetor na exportação). · Fundir os quatro modelos num modelo novo custaria meses e jogaria fora o que os motores já fazem.
- **Fase 0 = teste de junção** antes de qualquer interface, como no OZ Vídeo. Plano em `docs/plano-design.md`.

## 2026-10-23 — Formato duplo: cópias sincronizadas (no lugar do espelho)

### Produto (o dono decidiu)
- Opção "completa": cada formato pode ter ajuste próprio por elemento. O dono vai descobrir no uso do dia a dia como prefere; dá para mudar depois.

### Técnico (a IA decidiu; impacto registrado)
- **Formato = cópia de cada clipe da principal**, na mesma trilha e tempo, posicionada onde o original aparece dentro da janela: `posição' = (posição - centro da janela)·k + meio do formato`, `escala' = escala·k`. A janela (centro no tempo, k) e o vínculo cópia↔original ficam nos metadados da sequência (`oz.formato`), que vão no arquivo do projeto.
- **Sincronização fora do histórico**: depois de cada mudança (revisão nova), o app reconstrói os formatos e troca o projeto atual no lugar (`bump_view`, sem passo novo). Como cada passo do desfazer guarda o projeto inteiro já sincronizado, Ctrl+Z/Ctrl+Y voltam principal e formatos juntos. Sem mudança, nada é trocado (comparação da sequência inteira).
- **Ajustes só do formato**: posição/tamanho mexidos na cópia (detectados comparando o Motion com o último que a sincronização escreveu) e motion refeito para o formato ("Ajustar só no 9:16": legenda refeita em pé, no máximo 2 palavras por vez, mesmo tamanho na tela). O tempo continua seguindo a principal.
- Formatos do jeito antigo (principal aninhada) são convertidos sozinhos, com a mesma janela.
- Limites: cortar/mover uma cópia dentro do formato volta ao tempo da principal na próxima sincronização; o motion ajustado não acompanha mudanças de estilo feitas depois na legenda da principal (refazer o ajuste).

## 2026-10-22 — IA: roteiro → vídeo

### Produto (o dono decidiu)
- Só o Claude. Dois caminhos: chave da API, ou "pelo site" para quem tem o Claude grátis (o app gera o pedido, a pessoa cola no claude.ai e traz a resposta). Modelo local só como download à parte, depois.

### Técnico (a IA decidiu; impacto registrado)
- **Script OZ (JSON) entre a IA e o app**: cenas (fala, mídia, duração, texto na tela, tarja, transição) + legenda, música, voz e cor. O mesmo script nos dois caminhos; o app executa com os comandos de sempre, num passo só de desfazer, depois do que já está na timeline.
- API por HTTP direto (Rust não tem SDK oficial), com o `ureq` que já baixava o modelo de transcrição: `claude-opus-5-5`, esforço `medium`, saída estruturada no esquema do script, `fallbacks: "default"` (se os filtros recusarem, outro modelo tenta no servidor).
- Legenda do roteiro com tempo estimado (palavras espalhadas pela cena); com a transcrição do áudio fica exata.
- Mídia citada que não existe vira cartão de texto (e aparece no resumo).

## 2026-10-22 — Ajuste só num formato

### Técnico (a IA decidiu; impacto registrado)
- **"Reposicionar só no 9:16" = cópia do clipe no formato, por cima da principal aninhada**, trazida para dentro da janela (reduzida só se não couber, folga de 4%), com o nome "<clipe> · só no 9:16". · O FilmCraft desenha a sequência aninhada inteira (não dá para esconder um clipe só dentro de um formato); como o original está fora da janela, a cópia não aparece em dobro. Um passo só no desfazer. O aviso do clipe some quando existe a cópia.
- Limite conhecido: a cópia não acompanha edições posteriores do original (corte, posição na timeline); se a janela andar até o original, ele aparece junto. Para isso e para "Quebrar linha só no 9:16" (a legenda está dentro da janela e não pode ser escondida no aninhamento) o formato precisaria virar cópias sincronizadas de todos os clipes, em vez de aninhar a principal. Não feito.
- **RESULTADO 9:16 ao lado do visor**: o formato montado pelo servidor de quadros em ¼ do tamanho, sem a tela esperar.

## 2026-10-20 — Formato de pack

### Técnico (a IA decidiu; impacto registrado)
- **Pack = pasta** em `%APPDATA%/oz-video/packs/<nome>/` com `pack.json` (`nome`, `autor`, `versao`, `app`) e um `.ozmotion` por preset (nome do arquivo = nome do preset). Simples de copiar, abrir no Explorer e versionar.
- Aplicar um preset **copia** o arquivo para a pasta de motions do projeto: o projeto nunca depende do pack (apagar/mudar o pack não estraga projetos).
- "OZ Básico" vem com o app, gerado pelo código, é só leitura e volta se apagado. Packs da pessoa são criados no próprio app ("Salvar como preset"), como o dono pediu (criar packs dentro do OZ Vídeo).
- Distribuir packs (arquivo único) fica para depois do lançamento com packs gratuitos.

## 2026-10-20 — Configurações: pasta de cache, memória e GPU/CPU

### Decidido pelo dono
- A pessoa escolhe a **pasta de cache**, **quanta memória RAM** o app usa e se a imagem é feita pela **placa de vídeo ou pelo processador**.

### Técnico (a IA decidiu; impacto registrado)
- Arquivo `%APPDATA%/oz-video/configuracoes.json` (gravação atômica; arquivo estragado = padrão, nunca impede de abrir).
- Cache padrão em `%LOCALAPPDATA%/oz-video/cache` (fora do perfil itinerante). Vai para lá: prévias de render do FilmCraft (`prefs.media_cache.location`), motions de projetos ainda não salvos e o projeto de exemplo. Botão "Limpar" mostra o tamanho e não apaga o que o projeto aberto está usando.
- Memória: de 0,5 GB até **metade da RAM do computador** (padrão 0,75 GB, o do FilmCraft); muda o cache do servidor de quadros na hora.
- "Processador (CPU)" desliga a prévia de GPU, a decodificação pela placa (`playback.hardwareDecoding = off`) e já abre a exportação sem a placa. Trocar de volta para GPU religa a prévia sem reiniciar.

## 2026-10-20 — Prévia pela placa de vídeo e regra de qualidade do Studio

### Decidido pelo dono
- **Regra do Studio: otimizado, sem bugs, fluido, fácil de usar e completo.** A regra de "app extremamente leve" não vale para o Studio. (Registrada no AGENTS.md.)

### Técnico (a IA decidiu; impacto registrado)
- **Visor pelo servidor de quadros + compositor de GPU do FilmCraft** (`filmcraft-ui-egui::frames::FrameServer` e `filmcraft-gpu::GpuCompositor`), mostrando a textura da GPU direto na tela; sem GPU (ou em erro de GPU) volta para a montagem no processador. Cache de quadros de 768 MB (o do FilmCraft).
- **Meia resolução tocando, resolução cheia parado.**
- Medido no PC do dono (projeto de exemplo, 5 s de play, meia resolução): mesma fluidez (~23,5 de 24 quadros/s) com **39% menos processador** (17,6 s contra 28,7 s de CPU).
- `Cargo.lock`: `gpu-allocator` apontado para `windows 0.62.2` (o do FilmCraft); com 0.54 o DirectX 12 do wgpu não compila.

## 2026-10-20 — Ajustes do primeiro teste do dono

### Pedidos do dono
- **Exportar no estilo CapCut:** nome do arquivo no topo, editável com um clique; escolher o formato na hora de exportar.
- **Selecionar vários keyframes com uma caixa** e mover juntos.
- **Mãozinha** sobre os clipes da timeline.

### Técnico (a IA decidiu; impacto registrado)
- Cursor de mão = `PointingHand` (no Windows, `Grab`/`Grabbing` viram as setas de mover). No visor continua a seta de mover (padrão de editor de imagem).
- Exportar: proporção (16:9 / 9:16 / 1:1; se o formato não existe, é criado ao exportar), arquivo (MP4 H.264, MP4 H.265, MOV ProRes HQ, GIF sem som), resolução pelo lado menor (720p, 1080p, 2K, 4K). A sequência exportada vai pelo parâmetro `sequence`, sem trocar a que está aberta. Nome com caracteres proibidos do Windows vira "-"; se já existir, "nome 2".
- **Resolução personalizada** (pedido do dono): largura × altura (16 a 7680, números pares), "Manter proporção" ligado por padrão; com proporção diferente do vídeo, escolha entre Encaixar (barras pretas, padrão), Preencher (corta) e Esticar — os modos de ajuste da exportação do FilmCraft.
- Grupo de keyframes: move com o mesmo deslocamento (na ordem certa para um não cair em cima do outro); um passo de desfazer.

## 2026-10-20 — Pacote para o After Effects (primeira versão)

### Técnico (a IA decidiu; impacto registrado)
- **Script `.jsx` gerado a partir do projeto do EffectCraft**, sem `.aep` (formato fechado). Cobre composições, precomps, texto, sólido, nulo, transformação com keyframes, interpolação e Easy Ease. Formas, mídia, câmera, efeitos, máscaras e expressões entram no relatório como "sem equivalente".
- **Teste de ida e volta no próprio EffectCraft** (`script.run` numa sessão limpa), que imita o modelo de objetos do After. · Valida o script sem ter o After na máquina; um teste num After de verdade continua pendente.
- **Destaque por palavra** só com `TextDocument.characterRange` (After novo), protegido por `if`, para não quebrar em versões antigas.
- **Keyframes do OZ em quadros inteiros** (o After empurra para o quadro ao importar; melhor nascerem certos).

## 2026-10-20 — Formato duplo (primeira versão)

### Técnico (a IA decidiu; impacto registrado)
- **Formato extra = sequência que contém a principal aninhada** (`timeline.place` com `sequence.nestSequences`), escala que preenche o quadro novo. · Conteúdo compartilhado de verdade (uma edição, todos os formatos) usando só recursos do FilmCraft; a janela do formato é a posição do clipe aninhado, animável.
- **Leitura da janela direto dos dados** (sem abrir a sequência do formato), porque é desenhada a cada quadro; escrita abre o formato, grava e volta.
- **Avisos:** elemento visível no cursor que atravessa a borda da janela; o que cobre a janela de lado a lado (vídeo de fundo) não conta. Calculados só quando algo muda.
- Ainda não há "conteúdo compartilhado, ajustes por formato" para elementos individuais (o plano pede: posição e tamanho de cada elemento por formato). Fica para a próxima etapa.

## 2026-10-20 — Roda de ferramentas (primeira versão)

### Técnico (a IA decidiu; impacto registrado — atalho e posições a confirmar com o dono)
- **Tecla provisória Q**, segurar/apontar/soltar; clique também escolhe; Esc cancela. · Q fica perto da mão esquerda e não é usada por outro atalho do OZ Vídeo.
- **8 posições fixas por contexto** (timeline / motion / keyframe no cursor). Curvas disponíveis: Linear, Ease in, Ease out, Ease in-out, Hold. Overshoot, Bounce e Elastic ficam para depois (não existem prontas no EffectCraft).

## 2026-10-20 — Análise de qualidade (primeira versão)

### Técnico (a IA decidiu; impacto registrado)
- **Medidor EBU R128 do FilmCraft** (LUFS integrado, pico real) sobre a mesma mixagem da exportação, numa thread.
- **Réguas por destino:** volume alvo -14 LUFS nos dois; silêncio máximo 0,7 s (curto) / 1,5 s (longo); primeira fala até 1,5 s (curto) / 6 s (longo). · Valores de mercado para cortes e YouTube; ajustáveis depois.
- **Silêncios pela transcrição quando existe** (entre palavras), senão pelo áudio (abaixo de -45 dBFS). Corte deixa 0,15 s de respiro de cada lado.
- **Correções pelos comandos do FilmCraft:** corte = marcar entrada/saída + `sequence.extract` (fecha o buraco em todas as trilhas); volume = `clip.audioGain` relativo em todos os clipes de áudio, limitado para o pico não passar de -1 dBTP.
- Notas sem dado para medir aparecem como "—" (não inventa nota).

## 2026-10-20 — Presets de legenda e entradas de texto

### Técnico (a IA decidiu; impacto registrado)
- **Pack "Essenciais" de legendas (grátis, de fábrica):** Clássico, Pop, Neon, Uma palavra, Karaokê, Minimalista. · Cobre os estilos mais pedidos em cortes; todos são só combinações do "nível rápido".
- **O `.ozmotion` de legenda guarda as palavras e o estilo** (campo opcional `oz.legendas`); trocar o preset refaz as camadas. Ajustes feitos camada por camada se perdem nessa troca (a tela avisa; Ctrl+Z volta). · Deixa o estilo "nunca travado" sem precisar transcrever de novo.
- **Entradas prontas:** Subir, Escala, Deslizar, Aparecer (nomes do protótipo; "Revelar" e "Glitch" ficam para quando houver máscara/efeito).

## 2026-10-20 — Alças dentro do motion

### Técnico (a IA decidiu; impacto registrado)
- **Arrastar uma camada na imagem desloca a posição inteira (valor e todos os keyframes)**; mudar o número no painel continua criando/atualizando o keyframe do cursor (regra do After). · Quem arrasta um texto espera levar o texto com a animação junto (como no Illustrator e no CapCut); com a regra do After, a entrada animada continuaria nascendo no lugar antigo.
- Caixa de cada camada pela `content_bounds` + `layer_to_comp` do EffectCraft, combinada com a matriz do clipe na timeline (vista "Vídeo completo") ou direto (vista "Só motion").
- Clicar no visor/timeline solta o foco de qualquer campo, para Ctrl+Z, Delete etc. voltarem a ser da edição.

## 2026-10-20 — Som no play

### Técnico (a IA decidiu; impacto registrado)
- **Saída de som com cpal (a mesma biblioteca do FilmCraft), uma thread por reprodução**; parar sinaliza e espera a thread soltar o dispositivo (`join`). · Regra da suíte: abrir o mesmo dispositivo duas vezes ao mesmo tempo já derrubou o OZ Sound Live.
- **Mixagem = `mix_sequence` do FilmCraft**, a mesma da exportação. · O que se ouve no play é o que sai no arquivo.
- O relógio do play continua sendo o do vídeo; o som abre antes do relógio começar para andarem juntos.

## 2026-10-20 — Alças no visor

### Técnico (a IA decidiu; impacto registrado)
- **Caixa de cada clipe calculada com a mesma função do FilmCraft (`motion_matrix`)** que desenha a imagem. · A caixa sempre bate com o que aparece, inclusive com escala, rotação e âncora.
- **Clique pega o clipe de cima naquele ponto**; arrastar move a Posição; puxar um canto muda a Escala pelo centro, proporcional. Edição pelos mesmos comandos do painel (um passo de desfazer por arraste).

## 2026-10-20 — Legendas automáticas (primeira versão)

### Técnico (a IA decidiu; impacto registrado)
- **Transcrição com o Whisper do FilmCraft** (Rust puro, candle, no processador), modelos multilíngues tiny/base/small, padrão "Equilibrado" (base, 291 MB). · Roda offline no PC, sem serviço pago; o próprio FilmCraft já testa essa peça.
- **Modelo baixado só quando a pessoa clica** num botão que mostra o tamanho; fica em `%APPDATA%/oz-video/modelos`; o download confere o SHA-256 de cada arquivo (feito pelo FilmCraft).
- **Transcrição numa thread nossa** (as mesmas peças que o comando do FilmCraft usa), com progresso e cancelar; o resultado entra no projeto por `transcript.set` (desfazer) e as palavras no tempo da timeline vêm de `transcript.inspect` (já respeita cortes). · O comando pronto do FilmCraft travaria a tela durante minutos.
- **Legenda = um motion** ("Legendas"): blocos de até N palavras (quebra também em pausas acima de 0,45 s e em fim de frase); uma camada de texto por bloco; a palavra falada troca de cor por keyframes "hold" no texto com trechos de estilo. · Fica editável no nível motion, como o plano pede; nada travado.
- **Estilo padrão:** branco, palavra falada amarela (#F5D90A), MAIÚSCULAS, contorno preto, 7,5% do lado menor, a 72% da altura, 3 palavras por vez. · Padrão de legenda de corte (Shorts/Reels); o dono ajusta.

## 2026-10-20 — Transformação dos clipes comuns

### Técnico (a IA decidiu; impacto registrado)
- **Clipe comum usa os efeitos fixos "Motion" e "Opacity" do FilmCraft**, pelos comandos `effects.setParam`, `effects.toggleAnimation` e `effects.addKeyframe`. · Entra no desfazer e na exportação sem código novo de renderização.
- **Mesmo desenho de painel para camada de motion e clipe comum** (função única `linha_propriedade`). · A pessoa aprende uma vez.
- Armadilha registrada: esses comandos precisam de `"mask": null` explícito; sem isso o FilmCraft procura o parâmetro numa máscara e não faz nada, sem erro.

## 2026-10-20 — Texto do zero

### Técnico (a IA decidiu; impacto registrado)
- **Texto novo = um motion próprio** (um `.ozmotion` com uma camada de texto), não um título do FilmCraft. · Tudo que é motion passa pelo mesmo caminho (timeline de motion, propriedades, keyframes), e o texto já nasce editável no nível motion, como pede o plano.
- **Texto nasce com entrada e saída** (aparece e sobe em 0,35 s; some nos últimos 0,3 s), 3 s de duração, centralizado, tamanho = 9% do lado menor do vídeo. · Um ponto de partida que já fica bonito em 16:9 e 9:16; os presets vão substituir isso.
- **Motions criados antes de salvar o projeto** ficam numa pasta provisória e vão para "<nome> motions" ao salvar.

## 2026-10-20 — Projeto: novo, abrir, salvar

### Técnico (a IA decidiu; impacto registrado)
- **Arquivo do projeto `.ozvideo`** (por dentro é o projeto do FilmCraft). · Extensão própria; não expõe o nome do motor.
- **Motions ficam na pasta "<nome do projeto> motions" ao lado do `.ozvideo`.** Ao salvar, os que estão fora são copiados para lá e a timeline passa a apontar para as cópias (`media.replaceFootage`). · Mover a pasta do projeto leva tudo junto.
- **Formatos da tela de entrada:** Horizontal 16:9 (1920×1080), Vertical 9:16 (1080×1920), Quadrado 1:1 (1080×1080); 30 ou 60 FPS. · Os destinos do plano (YouTube; Shorts/Reels/TikTok; feed). O formato duplo (um projeto, vários formatos) vem depois.
- **Diálogos de arquivo do Windows** pela biblioteca `rfd` (a mesma do FilmCraft).
- **Recentes** guardados em `%APPDATA%/oz-video/recentes.json` (8 últimos).

## 2026-10-20 — Painel de propriedades e exportação

### Técnico (a IA decidiu; impacto registrado)
- **Painel segue a regra do After Effects:** sem cronômetro, mudar o valor muda o valor fixo; com cronômetro (ANIMAR), cria ou atualiza o keyframe no cursor. · Quem vem do After já sabe usar; código vem pronto do EffectCraft (`set_value_at`, `set_animated`, `easy_ease`).
- **Escala no painel é uniforme** (um número só). · Mais simples para o uso comum; escala separada X/Y fica para o nível motion completo.
- **Suavizações iniciais: Linear, Ease in, Ease out, Ease in-out**, aplicadas ao keyframe do cursor em todas as propriedades da camada. · Os nomes do protótipo; a roda de curvas (8 posições) vem depois.
- **Exportação em segundo plano** (`file.exportMedia` com `wait: false`, acompanhando o trabalho do FilmCraft). Placa de vídeo ligada por padrão. Arquivo padrão em Vídeos, "oz video N.mp4". Atalho Ctrl+M (o mesmo do Premiere).

## 2026-10-20 — Edição básica

### Técnico (a IA decidiu; impacto registrado)
- **Toda edição da timeline principal passa pelos comandos do FilmCraft** (`timeline.move`, `timeline.trim`, `timeline.razor`, `edit.clear`, `edit.rippleDelete`, `edit.undo/redo`). · Desfazer, clipes ligados e regras de trilha travada vêm prontos e testados pelo FilmCraft.
- **Arraste mostra prévia e só manda o comando ao soltar.** · Um passo de desfazer por gesto, e o FilmCraft não recalcula a cada pixel.
- **Keyframe arrastado move o instante inteiro da camada** (todas as propriedades com keyframe naquele tempo), como o losango único que a timeline mostra. Edição em propriedade isolada fica para o painel de propriedades.
- **Desfazer do motion é próprio do OZ Vídeo** (pilha de versões do projeto do EffectCraft enquanto o motion está aberto); fora do motion, Ctrl+Z é o do FilmCraft.
- **Atalhos iniciais:** V seleção, C navalha, Ctrl+K cortar no cursor, Delete/Backspace apagar, Shift+Delete apagar fechando o buraco, Ctrl+Z, Ctrl+Shift+Z, Ctrl+Y. · Padrões conhecidos de editores; podem mudar quando a roda de ferramentas existir.
- **Testes de tela com egui_kittest** (mouse e teclado simulados, sem abrir janela).

## 2026-10-20 — Fase 1: junção dos motores e primeira interface

### Produto (pedido do dono nesta sessão)
- **Motion como precomp na timeline principal; dois cliques abrem a timeline do motion "numa subcamada".** Na timeline do motion, a régua fica no tempo do vídeo inteiro, o vídeo completo aparece embaixo como uma faixa única de referência, e as camadas do motion começam no ponto onde o clipe está. · O usuário se guia pelo tempo do vídeo enquanto anima.

- **Abrir o motion troca a tela inteira** (não abre num painel por cima da timeline principal). · Decisão do dono.
- **A timeline do motion mostra, embaixo, o vídeo completo e uma faixa de áudio** com a onda do som já mixado da sequência. · Guiar o tempo da animação também pela fala e pela música.

### Técnico (a IA decidiu; impacto registrado)
- **Onda do áudio calculada numa thread separada** (`oz_motor::CalculoOnda`, 50 pontos por segundo, pico de cada trecho) para não travar a tela em vídeos longos.
- **Junção pelo `MediaSource` do FilmCraft.** O motion vira uma fonte de mídia com transparência, aberta de um arquivo `.ozmotion` por um abridor registrado no `MediaPool`. · Não precisa mexer no código dos motores: o FilmCraft trata o motion como um clipe qualquer (corte, posição, exportação).
- **Formato `.ozmotion` v1:** JSON com `ozMotion` (versão), `comp` (id da composição) e `projeto` (projeto do EffectCraft inteiro). · Simples, legível e já serve para reaproveitar o mesmo motion em vários clipes.
- **Crates `oz-ponte` (junção, testável sem tela), `oz-motor` (liga placa de vídeo e encoders) e `oz-video` (o app).** Detalhes em `docs/arquitetura.md`.
- **Exportação pela placa de vídeo (NVENC) como padrão.** · Medido no PC do dono (RTX 3060), vídeo real de 26,8 s + motion: 7,6 s com NVENC contra 26,8 s com o encoder próprio. Também resolve a questão das patentes de H.264.
- **Fontes da interface: Inter e JetBrains Mono (OFL), embutidas no app.** · Suíte offline-first. A Unbounded do protótipo não está nos motores; o wordmark usa Inter SemiBold por enquanto.

## 2026-10-20 — Versões do ArtCraft usadas como referência

- **FilmCraft `fb4cbda4` (2026-10-19, v0.9.0)** e **EffectCraft `ef74d829` (2026-10-18, v0.12.0)**, clonados em `Downloads\oz-studio\referencias\` (fora deste repositório). · Primeira compilação no PC do dono; base para o teste de junção da Fase 1.

## 2026-10-20 — Monetização (conversa no Claude Code)

### Decidido
- **Lançar o OZ Vídeo só com packs gratuitos.** Loja de packs pagos fica para depois. · Os packs são criados dentro do próprio OZ Vídeo; não dá para produzi-los fora (After, Premiere, CapCut) antes de a ferramenta funcionar.
- **OZ Studio Mobile (app de transmissão por RTMP) descontinuado e retirado da loja da OZ Suite.** · Não fazia sentido no momento; e o nome colidia com o "OZ Studio" desta suíte.
- **Monetização da OZ é renda complementar**, e hoje não há nenhum custo fixo (nada pago por mês). · Define o tamanho do investimento: nada que crie custo antes de ter receita.

### Ideias em debate (nada decidido)
- **OZ Suite Pro:** uma assinatura única barata (anotado R$ 9,90/mês) que libera o Pro em todos os apps. O essencial continua grátis; o Pro concentra o que tem custo de nuvem ou é de uso profissional. No Studio, poderia incluir todos os packs.
- **Packs pagos depois:** avulsos ou incluídos no Pro (modelo Envato / Mister Horse). Prender o pack à conta, sem proteção pesada contra pirataria.
- **Doação por Pix no OZ Live:** primeiro com o streamer conectando a própria conta do gateway (sem taxa da OZ, sem risco jurídico, recurso do Pro); depois, se crescer, split com subcontas (OZ fica com uma porcentagem; exige CNPJ). Receber o dinheiro na conta da OZ e repassar foi descartado (problema fiscal e regulatório).
- **Não cobrar por download de mídia nem emulação** (OZ Music, OZ Clips, OZ Link): cobrar transforma zona cinzenta em lucro com conteúdo protegido.
- Antes de cobrar qualquer coisa: CNPJ, termos de uso e política de privacidade (LGPD), e saber quantos usuários ativos cada app tem.

### Técnico (a verificar na Fase 1)
- **Patentes de H.264/HEVC:** avaliar exportação por Media Foundation ou NVENC/AMF em vez de encoder próprio. · Licença MIT/Apache não cobre patentes; vender ou distribuir encoder próprio tem risco.

## 2026-10-20 — Planejamento inicial (conversa no claude.ai)

### Ecossistema
- **OZ Suite vira OZ Suite Live** (transmissão). Criada a **OZ Suite Studio** (criação). · Separar ferramentas de live das de criação.
- **OZ Suite Studio = 3 apps:** OZ Vídeo (After + CapCut), OZ Design (Illustrator + InDesign, depois slides e camada tipo Figma), OZ Photo (Photoshop + Lightroom, em dois modos: Revelar e Editar). · Edição de pixel, layout/vetor e vídeo são formas de trabalhar diferentes.
- **Os três apps compartilham um núcleo** (canvas, camadas, texto, cores, exportação). · Não manter três apps do zero; arquivos passam de um para outro.
- **Começar pelo OZ Vídeo.** · Tem base pronta no ArtCraft e conecta OZ Live e OZ Clips.
- **Terceira suíte** (entretenimento/gamer) com OZ Aim, OZ Music, OZ Link: nome e conteúdo em aberto.
- **PC Check na gaveta** por enquanto.

### Base técnica
- **Usar motores do FilmCraft e do EffectCraft como bibliotecas; interface própria do zero.** · Evita herdar bugs e risco jurídico da interface clonada da Adobe; licença MIT/Apache permite, mantendo créditos.
- **Só Windows.** · Simplifica testes.
- **Desenvolvimento no Claude Code no PC do dono**; planejamento pode continuar no chat. · Build e testes no próprio Windows.
- **Repositório privado separado** do `oz-suite` (público).

### Produto
- **Editor livre**, não fluxo automático. · O corte já chega pronto do OZ Clips; o usuário edita.
- **Presets estilo CapCut / Animation Composer, totalmente editáveis**, em dois níveis (rápido e motion). · No CapCut não dá para trocar a cor de um preset animado.
- **Análise de qualidade com nota por categoria, sem nota de viralidade.** · Só o que dá para medir: áudio, ritmo, falas vazias, legendas.
- **Motion:** clipe de motion (precomp) + mini timeline no painel de propriedades + timeline de motion separada + preview único com "vídeo completo / só motion".
- **Play sempre manual; buffer de render só do trecho do clipe em edição.**
- **Formato duplo:** um projeto com vários formatos; conteúdo compartilhado, posição e tamanho por formato.
- **Sem salvar em .aep.** Em vez disso, pacote para o After: assets, script .jsx, precomps separadas (script + ProRes 4444) e relatório.

### Interação e design
- **Feeling do Illustrator em todos os apps do Studio**, com a aparência do OZ.
- **Roda de ferramentas no Studio, com 8 posições fixas**, contextual, incluindo curvas de animação.
- **Interface monocromática** (preto, cinza, branco). Cor só nos clipes da timeline (por tipo, trocável) e em status.

### Monetização (em debate)
- Proposta: editor grátis, packs pagos numa loja dentro do app. Presets criados do zero.

### Método de trabalho
- **Memória do projeto no próprio repositório** (`AGENTS.md`, `docs/estado.md`, `docs/sessoes/`, `docs/decisoes.md`, `docs/bugs/`), inspirado no método do Fabio Akita. · Qualquer IA ou sessão retoma de onde parou; histórico de bugs e correções.
- **Salvar por marco**, não só no fim da sessão.
- **Todo bug começa com um teste que reproduz o problema.**
