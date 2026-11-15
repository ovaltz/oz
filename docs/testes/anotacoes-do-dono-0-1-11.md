# Anotações do dono testando a 0.1.11

## Áudio
- [x] **Fade de entrada/saída mexe no áudio vizinho.** **Feito:** o fade virou rampa no volume do próprio clipe (keyframes do `volume/level`); o vizinho não muda. Clipe com o volume já animado (abaixar na fala) continua com a transição antiga. Ressalva: aparar o clipe depois não leva a rampa da saída junto (refazer o fade). Com outro clipe encostado, o fade vira uma transição entre os dois (crossfade, `edicao::fade_audio` → `sequence.applyAudioTransition`), então o clipe de antes também abaixa. O dono quer ajustar só um clipe. **Caminho:** fazer o fade como rampa no volume do próprio clipe (keyframes do efeito `volume`/`level` no começo e no fim), sem transição; deixar o crossfade só como opção à parte (ex.: transição de áudio na aba Transições ou chave "Misturar com o vizinho").

## Timeline
- [ ] **Miniatura no clipe** (como no CapCut): imagem do conteúdo dentro do clipe na timeline (vídeo em tiras de quadros, imagem, e quadro do motion), porque o nome do arquivo nem sempre diz o que é. Hoje o clipe mostra só o nome cortado (print do dono).
- [ ] **Cabeça da trilha com botões** (como no CapCut): ocultar (olho), mudo (alto-falante), bloquear (cadeado) e "…" em cada trilha da timeline principal.
- [ ] **Menu de contexto (botão direito)** nos clipes, trilhas e camadas, com as ações comuns: renomear, duplicar, apagar, dividir, copiar/colar, separar áudio, ocultar/mudo, abrir motion etc.
- [ ] **Renomear camadas/clipes** pelo menu de contexto (e dois cliques no nome da trilha/camada).
- [ ] **Esticar o motion pelo COMEÇO.** Confirmado pelo dono: pelo fim funciona; pelo começo não dá para aumentar. Fazer a ponta do começo do clipe de motion esticar o motion para trás (como o fim), num passo só do Ctrl+Z.

## Cor
- [ ] **Cor automática** (não existe hoje): um botão "Automático" no painel COR que mede o quadro (exposição, balanço de branco, contraste) e preenche o Básico; e "Igualar com outro clipe" (copiar o clima de cor de um clipe para outro).
- [ ] **Ajuste de cor de um clipe valendo para o vídeo todo** (não existe hoje): botões "Aplicar em todos os clipes" / "Copiar cor" e "Colar cor" (no menu do botão direito também) e "Salvar como look" para reusar em outros projetos (entra na categoria Looks).

## Tela inicial
- [x] Miniatura do projeto nos recentes (gravada ao salvar; projetos antigos mostram ícone até serem salvos de novo).
- [x] Ícones nos cartões do menu lateral (Abrir, Exemplo, Cortes, Configurações).
