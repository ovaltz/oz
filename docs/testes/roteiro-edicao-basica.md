# Roteiro de teste — edição básica

Para o dono testar no PC. Abra `target/release/oz-video.exe` (ele abre com o projeto de exemplo).
Se algo der errado, anote o número do passo e o que aconteceu: vira um arquivo em `docs/bugs/`.

## Timeline principal
- [ ] 1. Passe o mouse no meio de um clipe. Esperado: aparece a mãozinha (a mão do Windows, de link).
- [ ] 2. Arraste o clipe da V2 para a direita. Esperado: ele anda junto com o mouse; ao chegar perto do cursor ou da borda de outro clipe, gruda e aparece uma linha amarela (o ímã).
- [ ] 3. Arraste o clipe da V2 para a linha da V3. Esperado: ele muda de trilha. Para uma trilha de áudio, não deixa.
- [ ] 4. Passe o mouse na borda de um clipe. Esperado: o ponteiro vira uma seta dupla. Arraste: o clipe encurta ou aumenta.
- [ ] 5. Aperte **C** (navalha) e clique no meio de um clipe. Esperado: ele vira dois. Aperte **V** para voltar à seleção.
- [ ] 6. Selecione um clipe e aperte **Ctrl+K**. Esperado: corta no cursor. Sem nada selecionado, corta todas as trilhas.
- [ ] 7. Selecione um clipe e aperte **Delete**. Esperado: some e deixa o buraco. Com **Shift+Delete**, o que vem depois encosta.
- [ ] 8. **Ctrl+Z** várias vezes e **Ctrl+Shift+Z** (ou Ctrl+Y). Esperado: desfaz e refaz cada passo.
- [ ] 9. Mova um clipe de vídeo que tem áudio ligado (V1). Esperado: o áudio da A1 vai junto.

## Timeline do motion (dois cliques no clipe roxo)
- [ ] 10. Arraste um losango (keyframe) para os lados. Esperado: ele anda; perto do cursor, do começo/fim do clipe ou de outro keyframe, gruda (linha amarela).
- [ ] 11. Solte e olhe o visor. Esperado: a animação mudou de tempo.
- [ ] 12. **Ctrl+Z**. Esperado: o keyframe volta.
- [ ] 12b. Arraste num espaço vazio das camadas do motion. Esperado: aparece uma caixa; os losangos dentro ficam amarelos (selecionados). Shift soma à seleção.
- [ ] 12c. Arraste um dos amarelos. Esperado: todos andam juntos. **Delete** apaga os selecionados.
- [ ] 13. Clique num elemento à esquerda (ou na linha dele na timeline). Esperado: o painel da direita mostra Posição, Escala, Rotação e Opacidade dele no instante do cursor.
- [ ] 14. Arraste o número da Rotação. Esperado: o elemento gira no visor na hora. Ctrl+Z volta tudo de uma vez (o arraste inteiro é um passo).
- [ ] 15. Clique em **ANIMAR** na Escala. Esperado: vira **ANIMADO** e aparece um losango cheio (keyframe no cursor).
- [ ] 16. Ande o cursor (setas ou clique na régua), mude a Escala. Esperado: aparece um keyframe novo na timeline; dando play, a escala anima entre os dois.
- [ ] 17. Com o cursor em cima de um keyframe, clique em **Ease in-out**. Esperado: o movimento chega e sai suave.
- [ ] 18. Clique no losango ao lado da propriedade. Esperado: apaga o keyframe do cursor (ou cria, se não houver).

## Exportar
- [ ] 19. Clique em **Exportar** (ou Ctrl+M). Esperado: o nome do arquivo em cima (clique nele para renomear, Enter confirma), a pasta com "Alterar pasta…", Proporção (16:9 / 9:16 / 1:1), Arquivo (MP4, MP4 H.265, MOV ProRes, GIF) e Resolução (720p a 4K), com o tamanho final escrito.
- [ ] 19a. Resolução **Personalizada**: digite a largura; com "Manter proporção" a altura acompanha. Desligue e ponha 1080×1080 num vídeo 16:9: aparece Encaixar (barras) / Preencher (corta) / Esticar.
- [ ] 19b. Escolha 9:16 sem ter criado o formato antes. Esperado: ao exportar, o 9:16 é criado e sai o vídeo em pé.
- [ ] 20. Exporte. Esperado: barra de progresso; ao final "Pronto em X s" e "Mostrar na pasta" abre o Explorer no arquivo.
- [ ] 21. Abra o vídeo exportado. Esperado: igual ao visor, com o motion e as mudanças feitas nele.

## Projeto
- [ ] 22. Abra o app sem nada. Esperado: tela de entrada com os três formatos.
- [ ] 23. Escolha Vertical 9:16, dê um nome e clique em **Criar projeto**. Esperado: editor vazio, visor em pé.
- [ ] 24. **Importar** (ou arraste um vídeo seu para a janela). Esperado: o vídeo entra na timeline no cursor.
- [ ] 25. **Ctrl+S**. Esperado: pergunta onde salvar; o título da janela perde o "•".
- [ ] 26. Mexa num clipe e feche a janela. Esperado: pergunta "Salvar as mudanças?".
- [ ] 27. Abra o app de novo. Esperado: o projeto aparece em Recentes e abre igual.
- [ ] 28. Abra o exemplo, salve numa pasta e veja que ao lado do `.ozvideo` aparece a pasta "<nome> motions" com a tarja.

## Texto
- [ ] 29. Na timeline, aperte **T** (ou "+ Texto"). Esperado: abre o motion do texto com "Seu texto" selecionado na caixa.
- [ ] 30. Digite. Esperado: o texto muda no visor enquanto digita.
- [ ] 31. Mude tamanho e cor. Esperado: muda na hora. Dê play: o texto entra subindo e sai sumindo.
- [ ] 32. Volte à timeline. Esperado: um clipe roxo "Texto.ozmotion" no cursor; dá para mover, aparar e cortar como os outros.

## Transformação de clipes
- [ ] 33. Clique num clipe de vídeo com o cursor em cima dele. Esperado: TRANSFORMAÇÃO no painel com Posição, Escala, Rotação, Opacidade.
- [ ] 34. Arraste a Escala para 50%. Esperado: o vídeo encolhe no visor; um Ctrl+Z volta.
- [ ] 35. ANIMAR na Opacidade, mude o valor em dois pontos diferentes. Esperado: o vídeo aparece aos poucos ao dar play; o resultado sai igual na exportação.

## Legendas automáticas
- [ ] 36. Abra um projeto com um vídeo seu com fala. Clique em **Legendas**. Esperado: janela com Precisão, Idioma e Estilo.
- [ ] 37. Deixe "Equilibrado", Português, e clique em **Baixar modelo (291 MB) e gerar**. Esperado: barra do download, depois "Ouvindo o áudio…" com barra; no fim um clipe "Legendas" na timeline.
- [ ] 38. Dê play. Esperado: as falas aparecem em blocos de 3 palavras, a palavra falada em amarelo, no tempo da fala.
- [ ] 39. Dois cliques no clipe Legendas. Esperado: cada bloco é uma camada; dá para mudar posição, escala, cor e o texto de cada uma.
- [ ] 40. Anote quanto tempo levou a transcrição e o tamanho do vídeo: ____

## Alças no visor
- [ ] 41. Clique na imagem do visor sobre um vídeo. Esperado: ele fica selecionado (caixa branca com 4 cantos) também na timeline e no painel.
- [ ] 42. Arraste o vídeo pela imagem. Esperado: ele anda junto com o mouse; os números de Posição no painel acompanham.
- [ ] 43. Puxe um canto. Esperado: aumenta ou diminui a partir do centro. Ctrl+Z desfaz o arraste inteiro.

## Alças dentro do motion
- [ ] 47. Crie um texto (T). Clique no texto na imagem. Esperado: caixa roxa com 4 cantos.
- [ ] 48. Arraste o texto. Esperado: ele vai junto com o mouse; dando play, a animação de entrada acontece no lugar novo.
- [ ] 49. Puxe um canto. Esperado: o texto aumenta/diminui. Ctrl+Z desfaz cada arraste.

## Presets
- [ ] 50. Na janela de Legendas, clique nos cartões de estilo. Esperado: o escolhido fica marcado; "Ajustar" abre os controles finos.
- [ ] 51. Abra um motion de legenda e troque o preset no painel. Esperado: a legenda muda na hora no visor; Ctrl+Z volta.
- [ ] 52. Num bloco de legenda, corrija uma palavra na caixa TEXTO. Esperado: a palavra falada continua destacada certa.
- [ ] 53. Num texto (T), clique em Escala / Deslizar / Aparecer. Esperado: muda só a entrada.

## Análise
- [ ] 54. Num vídeo seu com fala, clique em **Análise**. Esperado: 4 notas e a lista de problemas.
- [ ] 55. Clique em "Ir" num silêncio. Esperado: o cursor vai para lá. "Cortar": o silêncio some e a análise roda de novo.
- [ ] 56. Se aparecer "Subir volume", clique. Esperado: a nota de Áudio sobe; exporte e confira que não estoura.

## Roda de ferramentas
- [ ] 57. Na timeline, segure **Q**, aponte para "Navalha" e solte. Esperado: ferramenta Navalha ativa.
- [ ] 58. Dentro de um texto (T), segure Q e escolha "Escala". Esperado: o texto passa a entrar crescendo.
- [ ] 59. Com o cursor em cima de um keyframe, segure Q. Esperado: aparecem as curvas (Linear, Ease…).
- [ ] 60. Diga se Q é uma boa tecla e se mudaria alguma posição: ____

## Formato duplo
- [ ] 61. Num projeto 16:9, clique em "+ 9:16". Esperado: aparece a janela 9:16 no visor, fora dela escurecido.
- [ ] 62. Arraste a janela para enquadrar o rosto. Esperado: anda junto; Ctrl+Z volta.
- [ ] 63. Se uma legenda ou webcam ficar cortada, aparece o aviso amarelo embaixo do visor.
- [ ] 64. Clique na aba "9:16". Esperado: o visor fica em pé com o enquadramento escolhido. Mude algo na 16:9 e veja que muda no 9:16 também.
- [ ] 65. Exportar com o formato 9:16 escolhido. Esperado: vídeo vertical.

## Pacote para o After
- [ ] 66. Selecione um clipe de motion (texto ou legenda) e clique em "Pacote para o After". Esperado: pasta com .jsx, LEIA-ME.txt e .ozmotion.
- [ ] 67. Se tiver o After: Arquivo > Scripts > Executar arquivo de script, escolha o .jsx. Esperado: a composição aparece igual (textos, tempos, animação). Anote o que ficou diferente: ____

## Som
- [ ] 44. Dê play (Espaço). Esperado: o som toca junto com a imagem.
- [ ] 45. Durante o play, clique em outro ponto da régua. Esperado: imagem e som continuam dali.
- [ ] 46. Aperte Espaço várias vezes rápido. Esperado: não trava nem fecha o app.

## Observações livres
-
