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

O que **ainda não** tem: abas Páginas e Telas, painel de amostras (cores salvas), efeitos
(sombra, desfoque), símbolos, exportar só uma prancheta escolhida.
