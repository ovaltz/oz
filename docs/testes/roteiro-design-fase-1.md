# Roteiro de teste — OZ Design, Fase 1 (aba Vetor, primeira versão)

Para o dono testar no PC, sem precisar entender código.
Se algo der errado, anote o número do passo e o que aconteceu: vira um arquivo em `docs/bugs/`.

## Abrir

- [ ] 1. No terminal, na pasta do projeto: `cargo run --release -p oz-design -- --exemplo`
  (a primeira vez demora). Esperado: janela "oz design" com o cartaz de exemplo (círculo vermelho,
  estrela branca, linha e "OZ DESIGN") no meio, camadas à esquerda, propriedades à direita.
- [ ] 2. Arquivo › Novo… Esperado: pergunta se quer salvar (o exemplo não mudou, então não
  pergunta) e mostra os formatos (Post quadrado, Post retrato, Story / Reels, Paisagem, A4,
  Carta, Personalizado). Escolha **Story / Reels**: prancheta 1080×1920 ajustada na tela.

## Desenhar (feeling do Illustrator)

- [ ] 3. Tecla **M** (Retângulo) e arraste no visor. Esperado: retângulo branco com contorno preto,
  já selecionado, com a caixa de 8 alças. Aparece nas camadas como "Retângulo".
- [ ] 4. Tecla **L** (Elipse) e arraste segurando **Shift**. Esperado: círculo perfeito.
- [ ] 5. Tecla **P** (Caneta): clique em 3 pontos e clique de novo no primeiro. Esperado: triângulo
  fechado. Clique e **arraste** ao criar um ponto: sai uma curva.
- [ ] 6. Tecla **T** (Texto), clique no visor e digite. Esperado: o texto aparece.
- [ ] 7. Tecla **V** (Seleção): clique numa forma, arraste para mover, puxe uma alça do canto para
  mudar o tamanho. Fora do canto, perto da alça, o ponteiro vira giro.
- [ ] 8. Tecla **A** (Seleção direta): clique na borda de uma forma. Esperado: aparecem os pontos;
  arraste um ponto para deformar.
- [ ] 9. Segure **Q**, aponte para uma ferramenta e solte. Esperado: a roda de 8 ferramentas abre em
  volta do ponteiro e a escolhida fica ativa.

## Propriedades e camadas

- [ ] 10. Com uma forma selecionada, arraste o número **X** no painel. Esperado: a forma anda junto;
  **Ctrl+Z** desfaz o arraste inteiro de uma vez.
- [ ] 11. Clique na amostra de **Preenchimento** e escolha outra cor. **NENHUM** tira a cor.
- [ ] 12. Mude **Espessura** do contorno e a **Opacidade**.
- [ ] 13. Nas camadas: clique num nome (seleciona), **Shift**+clique (soma), dois cliques (renomeia),
  olho (esconde/mostra).
- [ ] 14. **Ctrl+G** agrupa, **Ctrl+Shift+G** desagrupa, **Ctrl+]** / **Ctrl+[** sobe/desce,
  **Ctrl+D** duplica, **Delete** apaga, **Ctrl+Z** / **Ctrl+Shift+Z** desfaz/refaz.

## Visor

- [ ] 15. **Ctrl + roda** aproxima no ponteiro; roda rola; **Espaço** + arrastar (ou botão do meio,
  ou **H**) move a vista; **Ctrl+0** ajusta; **Ctrl+1** 100%.
- [ ] 16. Com um desenho cheio de formas, o zoom continua solto (o desenho é feito fora da tela).

## Arquivo

- [ ] 17. **Ctrl+S**: salva como `.ozdesign`. O "•" some do título.
- [ ] 18. Mude algo e feche a janela. Esperado: pergunta "Salvar as mudanças?".
- [ ] 19. **Ctrl+O** e abra o arquivo salvo: tudo volta igual (cores, nomes das camadas).
- [ ] 20. **Exportar** (botão no topo): PNG, JPG, SVG e PDF. Abra cada um fora do app.
- [ ] 21. Arquivo › Exportar › **Illustrator (.ai)** e abra no Illustrator de verdade.

## Novidades (continuação da Fase 1)

- [ ] 22. Com a **Seleção**, clique num texto: aparece **TEXTO** no painel. Troque a fonte (digite
  para buscar), o estilo, o tamanho, o espaçamento e o alinhamento.
- [ ] 23. Com uma forma selecionada, em Preenchimento escolha **Gradiente**. Troque Linear/Radial,
  o ângulo e as cores; **+** põe mais uma cor; botão direito numa cor tira ela. **Cor** volta.
- [ ] 24. Selecione duas formas: em **Alinhar**, os 6 botões (esquerda, centro, direita, topo,
  meio, base). Com uma forma só, alinha na prancheta. Com três ou mais, aparece **Distribuir**.
- [ ] 25. Duas formas que se cruzam: **Combinar formas** › Unir, Subtrair frente, Interseção...
  (também no menu **Combinar**).
- [ ] 26. Retângulo (M) e **clique sem arrastar**: abre a janela de tamanho. Com **Alt**, a forma
  fica centrada no clique. Estrela: raios e pontas. Linha: comprimento e ângulo.
- [ ] 27. **Réguas**: arraste da régua de cima para o desenho (guia horizontal amarela) e da
  esquerda (vertical). Com a Seleção, arraste a guia; Delete apaga a escolhida. **Ctrl+R** esconde
  as réguas. Exibir › Travar guias / Apagar todas as guias.
- [ ] 28. **Pranchetas** (embaixo das camadas): **+** cria outra do mesmo tamanho ao lado; clique
  vai até ela; dois cliques renomeiam; × apaga. **Shift+O** (ferramenta Prancheta) muda o tamanho e
  a posição da prancheta arrastando.

- [ ] 29. O fundo em volta da prancheta é **branco**. Exibir › **Cor do fundo**: troque para Cinza escuro; feche e abra o app: continua a cor escolhida.

## Para fechar a parte do Illustrator

- [ ] 30. **Colocar imagem**: Arquivo › Colocar imagem (Ctrl+Shift+P) ou arraste uma foto, SVG, PDF
  ou .ai do Windows para a janela. Salve e reabra: a imagem vai junto no .ozdesign.
- [ ] 31. **Exportar** (botão do topo ou Ctrl+E): escolha formato, "Prancheta ativa", "Todas as
  pranchetas" ou "Só o que está selecionado", tamanho (1×, 2×…) e fundo branco.
- [ ] 32. Duas formas selecionadas, **Ctrl+7**: a de cima recorta a de baixo (máscara).
  **Ctrl+Alt+7** solta.
- [ ] 33. Opacidade: troque o **modo de mesclagem** (Multiplicação, Tela, Sobrepor…).
- [ ] 34. Contorno: **pontas**, **cantos**, **posição** (centro, dentro, fora) e **tracejado**.
- [ ] 35. **Amostras**: clique numa cor (preenchimento), Shift+clique (contorno), **+** guarda a cor
  atual, botão direito apaga.
- [ ] 36. **Conta-gotas (I)**: com uma forma selecionada, clique em outra: copia a cor.
- [ ] 37. **+ Efeito**: Sombra projetada, Brilho externo, Desfoque… Clique no nome do efeito para
  abrir os valores; olho esconde; × tira. Em "+ Efeito" estão também todos os outros, por grupo.
- [ ] 38. **Faixa de ferramentas em grupos**: botão direito num botão com triângulo mostra as
  outras (Curvatura, Texto em caminho, Polígono, Lápis, Tesoura, Refletir, Construtor de formas,
  Malha, Mistura…). Atalhos do Illustrator: B, N, Shift+E, C, R, O, S, E, Shift+M, K, G, U, W.
- [ ] 39. **Símbolos** (aba ao lado de Camadas): selecione uma arte e clique em +. Clique no
  símbolo para pôr cópias. Mude a cor de uma cópia pela edição do símbolo (dois cliques numa cópia)
  e veja todas mudarem. "Desvincular do símbolo" solta uma cópia.

- [ ] 40. **Abrir arquivo de fora**: Ctrl+O e escolha um `.ai`, SVG, PDF ou EPS: abre editável.
- [ ] 41. **Texto**: editando um texto, Ctrl+A escolhe tudo; Ctrl+C / Ctrl+V copiam e colam.
  Dois cliques na bolinha ao lado da caixa do texto trocam texto de linha ↔ caixa de texto.
- [ ] 42. **Cantos**: selecione um retângulo; em Cantos, arraste o raio ou escolha Redondo,
  Invertido ou Chanfrado. As bolinhas dentro dos cantos também arredondam.
- [ ] 43. **Editor de cor**: clique na amostra de Preenchimento: abre o seletor. Digite um HEX
  (com ou sem #, ex. `f80`) e Enter; mude R, G, B; mude C, M, Y, K. Ctrl+Z desfaz cada mudança.
- [ ] 44. **Novo documento** (Ctrl+N): escolha A4. Vem em mm, CMYK, 3 mm de sangria e 10 mm de
  margem. Criar: a linha vermelha é a sangria, as guias azuis são as margens, o topo diz CMYK.
- [ ] 45. Exporte esse A4 em PDF e abra no Acrobat: a página tem a sangria e as marcas de corte.

- [ ] 46. **Painéis móveis**: arraste a faixa de cima do painel Propriedades e solte sobre Camadas
  (aparece um quadro mostrando onde ele vai encaixar). Arraste as divisórias para mudar larguras.
  Feche e abra o app: o layout continua. Exibir › Restaurar layout padrão volta ao original.

O que **ainda não** tem nesta aba: biblioteca de pincéis (o Pincel usa o padrão), estilos gráficos,
variáveis, perspectiva e gráficos (o motor tem; ficam para quando o dono pedir).
