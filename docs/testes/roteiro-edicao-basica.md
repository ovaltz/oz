# Roteiro de teste — edição básica

Para o dono testar no PC. Abra `target/release/oz-video.exe` (ele abre com o projeto de exemplo).
Se algo der errado, anote o número do passo e o que aconteceu: vira um arquivo em `docs/bugs/`.

## Timeline principal
- [ ] 1. Passe o mouse no meio de um clipe. Esperado: aparece a mãozinha.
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
- [ ] 13. Volte à timeline e exporte (ainda não há botão: avisar se sentir falta).

## Observações livres
-
