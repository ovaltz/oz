# Anotações do dono testando a 0.1.11

## Áudio
- [x] **Fade de entrada/saída mexe no áudio vizinho.** **Feito:** o fade virou rampa no volume do próprio clipe (keyframes do `volume/level`); o vizinho não muda. Clipe com o volume já animado (abaixar na fala) continua com a transição antiga. Ressalva: aparar o clipe depois não leva a rampa da saída junto (refazer o fade). Com outro clipe encostado, o fade vira uma transição entre os dois (crossfade, `edicao::fade_audio` → `sequence.applyAudioTransition`), então o clipe de antes também abaixa. O dono quer ajustar só um clipe. **Caminho:** fazer o fade como rampa no volume do próprio clipe (keyframes do efeito `volume`/`level` no começo e no fim), sem transição; deixar o crossfade só como opção à parte (ex.: transição de áudio na aba Transições ou chave "Misturar com o vizinho").

## Timeline
- [x] **Miniatura no clipe** (vídeos: tira de quadros; motion ainda só nome) (como no CapCut): imagem do conteúdo dentro do clipe na timeline (vídeo em tiras de quadros, imagem, e quadro do motion), porque o nome do arquivo nem sempre diz o que é. Hoje o clipe mostra só o nome cortado (print do dono).
- [x] **Cabeça da trilha com botões** (olho/alto-falante e cadeado; "…" fica para depois) (como no CapCut): ocultar (olho), mudo (alto-falante), bloquear (cadeado) e "…" em cada trilha da timeline principal.
- [x] **Menu de contexto (botão direito)** nos clipes, trilhas e camadas, com as ações comuns: renomear, duplicar, apagar, dividir, copiar/colar, separar áudio, ocultar/mudo, abrir motion etc.
- [x] **Renomear camadas/clipes** pelo menu de contexto (e dois cliques no nome da trilha/camada).
- [x] **Esticar o motion pelo COMEÇO.** Feito (o fim fica no lugar, um Ctrl+Z). Confirmado pelo dono: pelo fim funciona; pelo começo não dá para aumentar. Fazer a ponta do começo do clipe de motion esticar o motion para trás (como o fim), num passo só do Ctrl+Z.

## Cor
- [x] **Cor automática** (não existe hoje): um botão "Automático" no painel COR que mede o quadro (exposição, balanço de branco, contraste) e preenche o Básico; e "Igualar com outro clipe" (copiar o clima de cor de um clipe para outro).
- [x] **Ajuste de cor de um clipe valendo para o vídeo todo** (falta "Salvar como look") (não existe hoje): botões "Aplicar em todos os clipes" / "Copiar cor" e "Colar cor" (no menu do botão direito também) e "Salvar como look" para reusar em outros projetos (entra na categoria Looks).

## Tela inicial
- [x] Miniatura do projeto nos recentes (gravada ao salvar; projetos antigos mostram ícone até serem salvos de novo).
- [x] Ícones nos cartões do menu lateral (Abrir, Exemplo, Cortes, Configurações).

## Atalhos
- [x] **Ctrl+B divide no cursor** (como no CapCut; Ctrl+K continua). M já põe o marcador.
- [x] **Ctrl+W** fecha o projeto e volta para a tela inicial; **Ctrl+Q** fecha o app (os dois perguntando se há coisa sem salvar).

## Motion
- [x] **Dentro do motion, aumentar e diminuir o tempo dele** (linhas de começo/fim viram alças) (sem precisar voltar para a timeline principal): pontas do trecho do motion arrastáveis na timeline do motion, e campo Duração.

## Copiar efeitos
- [x] **Copiar e colar os efeitos de um clipe em outro** (menu do botão direito → "Copiar efeitos" / "Colar efeitos", como o "Colar atributos" do Premiere): volume e fades, opacidade, transformação, cor, velocidade, efeitos aplicados e transições; escolher o que colar.

## Feito nesta rodada (15/11)
- [x] Menu do botão direito nos clipes (renomear, motion, dividir, duplicar, copiar/recortar/colar, agrupar, cor, ocultar/silenciar, apagar) e nas camadas do motion (renomear, propriedades, duplicar, subir/descer, solo, travar, apagar).
- [x] Cor: Automático, Copiar cor, Colar cor, Em todos os vídeos (no painel COR e no menu).

## Roda de atalhos
- [x] Shift + botão direito abre a roda (além de segurar Q).
- [ ] **Visual da roda e quais ferramentas entram nela**: avaliar depois junto com o dono (não mexer agora).

## Copiar efeitos
- [x] "Copiar efeitos e ajustes" / "Colar efeitos e ajustes" no botão direito (posição/escala, opacidade, velocidade, volume, cor e efeitos aplicados). Transições não vão junto.
- [x] Ctrl+W fecha o projeto; Ctrl+Q fecha o app.

## Painéis (modular)
- [x] Ferramentas virou painel próprio: vai para qualquer lado; deitada fica na horizontal. Tamanho fixo em pixels (fina).
- [x] Ícones da barra sem nome; o nome aparece ao parar o mouse.
- [x] Menu da aba (botão direito): levar o painel para a lateral/topo/base da janela inteira (ex.: visor na altura toda).
- [x] Sem X nas abas: mostrar/ocultar só pelo menu Janela. Espaços de trabalho prontos: Edição, Motion, Visor na lateral, Ferramentas em cima.
- [ ] Separar o painel da esquerda e o de propriedades em painéis menores (Mídia, Presets, Cor, Áudio…) e salvar espaços de trabalho próprios.
- [x] (0.1.13) Abas com nome tiradas de novo (arrasta pela faixa de cima do painel); "Levar painel para a janela inteira" também no menu Janela.
- [x] Barra de ferramentas rola com a roda do mouse quando não cabe (sem barra à mostra).
- [x] Arrastar painel mostra direto onde ele encaixa (sem os botões de sugestão).
- [x] Visor estreito: os controles da direita descem para uma 2ª linha (não se sobrepõem).
- [ ] Timeline estreita: a barra de cima (tempo, Ímã, Zoom) se sobrepõe; quebrar em 2 linhas como o visor.

## OZ Encoder (Converter mídia) — 15/11
- [x] Na tela inicial, "Converter mídia" no lugar de "Abrir exemplo" (o exemplo segue no menu). Abre a tela do OZ Encoder.
- [x] Arrastar/escolher arquivos; formato por tipo (vídeos → MP4/MOV/WEBM/GIF/MP3/WAV/M4A, imagens → JPG/PNG/WEBP, áudios → MP3/WAV/M4A); qualidade, tamanho, pasta; fila em segundo plano com progresso, cancelar, abrir pasta.
- [x] Motor: ffmpeg à parte (procura ao lado do app, em %APPDATA%\oz-video\ffmpeg ou no PATH; botão "Baixar o conversor" se faltar). No PC do dono foi copiado o de C:\yt-dlp.
- [ ] HEIC do iPhone: conferir com uma foto real (depende do ffmpeg).
- [ ] Exportar o projeto do OZ Vídeo pela fila (segundo plano, vários formatos); After (aerender) e XML do Premiere ficam para depois.
- [x] Miniatura do projeto também ao abrir o projeto e ao voltar para o início (antes só ao salvar).

## Script e pasta do projeto (15/11)
- [x] **Script universal** (Editar → Script, Ctrl+Shift+K): "Copiar pedido para o Claude" leva o pedido + retrato do projeto (ids, tempos, trilhas) + os ~640 comandos do motor; cola a resposta, confere os passos e executa tudo num passo só do Ctrl+Z (se um passo falha, nada muda). Com a chave salva: "Pedir ao Claude" direto. Bloqueados: arquivo (salvar/abrir/exportar), janelas e preferências; importar mídia é liberado.
- [ ] Script ainda não cria textos, motions, presets nem cor do OZ (só comandos do motor): criar comandos "oz.*" para isso.
- [x] **Pasta do projeto**: projeto novo nasce em Documentos\OZ Vídeo\<nome>; mídia importada é copiada em segundo plano para "<nome> mídia\Vídeos|Áudios|Imagens" e a timeline usa a cópia (separada do cache). Projetos antigos organizam ao abrir/salvar.
- XML para Premiere/After: o dono pediu para deixar de fora por enquanto (o motor já exporta FCP7 XML/AAF/EDL/OTIO).

## Testes antes da 0.1.16 (15/11)
Relatórios: docs/testes/motion-designer-2026-11-15.md, acabamento-impeccable-emil-2026-11-15.md, revisao-codigo-2026-11-15.md.
- [x] Revisão de código: script só com comandos de edição (lista de permitidos; export/render/proxy bloqueados; lista vazia recusada); troca pela cópia da pasta do projeto não mexe no Ctrl+Z/Ctrl+Y; cópia reaproveitada só com mesmo tamanho e data; cancelar ffmpeg sem corrida; aspas no PowerShell; motion novo apagado se esticar falhar.
- [x] Acabamento: transporte do visor estreito sem cortar; categorias só com ícone quando estreitas; Mesclagem/Pai longe da borda; timeline estreita em 2 linhas; Propriedades sem clipe mostra o projeto e "Configurações do projeto…".
- [x] Modelos: Roteiro → vídeo (Padrão, Games, Corte de live, Tutorial, Vlog, Podcast, Review, Anúncio) e Cortes (Podcast, Games, Live, Aula, Humor, Motivacional).
- [ ] Ainda dos relatórios: visor maior no layout padrão; alças de áudio só ao passar o mouse e nome numa faixa própria; estados da barra de ferramentas (ligado/normal/desligado) e retorno ao clicar; azul dos valores do motion → cinza; curva de keyframe/F9 easy ease visível na timeline; cronômetro aceso e tecla U; editor de curvas, trim paths, wiggle, pré-composição.

## Rodada depois da 0.1.16 (15/11)
- [x] Visor maior no layout padrão (laterais 18% e 23%; vale em Janela → Espaços → Edição para quem já tem layout salvo).
- [x] Alças de volume/fade só com o mouse em cima ou clipe escolhido; linha discreta no resto; nome do clipe numa faixa no alto.
- [x] Botões da barra de ferramentas afundam ao apertar.
- [x] Valores do motion em cinza (sem o azul).
- [x] F9 suaviza os keyframes escolhidos (Shift+F9 entrada, Ctrl+Shift+F9 saída); U abre/fecha as camadas com animação.
- [x] Curva do movimento desenhada na linha de cada propriedade (entre os keyframes); clicar no trecho põe o cursor lá e mostra o editor de curva em Aparência.
- [x] Botão direito na camada: Pré-compor (junta as escolhidas), Tremor (wiggle 2×/s, 25 px) liga/desliga, Traço que se desenha (Trim Paths de 0 a 100% em 1 s, só formas).
- [ ] Graph Editor completo (curva de velocidade grande, várias propriedades juntas); ajustar força do tremor e duração do traço pela tela.

## Revisores na rodada depois da 0.1.16 (15/11)
Relatórios: docs/testes/*-2026-11-15-rodada2.md.
- [x] Pré-compor: seleção, keyframes escolhidos e camadas abertas voltam a apontar certo (a camada nova fica escolhida).
- [x] Traço que se desenha vira liga/desliga (não empilha) e começa no cursor; só aparece no menu para formas.
- [x] Tremor não apaga outra expressão que já esteja na posição (avisa).
- [x] Curva da posição mostra quanto o movimento andou; escala única por propriedade (trecho parado fica reto); linha mais forte e trecho escolhido destacado.
- [x] Menu da camada com rótulos curtos e estado (Tremor: desligar / Traço: tirar) e "Suavizar keyframes F9".
- [x] U age na camada escolhida (sem escolha: todas as animadas).
- [ ] Emil: afundar suave (~0,1 s) e fade nas alças de áudio; raios 6–8 → 4–5; nome no alto do clipe encostando; reequilibrar painéis; F9 sem sinal visual; curva X/Y separados.
