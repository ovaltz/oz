# Roteiro de teste — Fase 1 (base do editor)

Para o dono testar no PC, sem precisar entender código.
Marque cada item. Se algo der errado, anote o número do passo e o que aconteceu: vira um arquivo em `docs/bugs/`.

Use os vídeos listados em `docs/testes/videos.md`.

## Antes de começar
- [ ] Instalei a versão de teste mais recente (número da versão: ______).
- [ ] O app abre sem erro.

## 1. Abrir e importar
- [ ] 1.1 Criar um projeto novo 16:9 (1920×1080, 60 FPS). Esperado: tela do editor vazia.
- [ ] 1.2 Importar o vídeo **V1** (corte curto). Esperado: aparece no painel de mídia com miniatura.
- [ ] 1.3 Arrastar o V1 para a timeline. Esperado: clipe azul na trilha de vídeo e trilha de áudio ligada.
- [ ] 1.4 Importar o **V2** (vídeo longo). Esperado: importa sem travar; anotar quanto tempo levou: ____ s.

## 2. Reproduzir
- [ ] 2.1 Apertar play. Esperado: vídeo e áudio sincronizados, sem engasgar.
- [ ] 2.2 Pausar e avançar quadro a quadro. Esperado: anda um quadro por vez.
- [ ] 2.3 Clicar em pontos da régua da timeline. Esperado: o preview pula para o ponto certo na hora.

## 3. Editar
- [ ] 3.1 Cortar o clipe em dois com a navalha. Esperado: dois clipes, sem pular imagem no ponto do corte.
- [ ] 3.2 Apagar o pedaço do meio e fechar o buraco. Esperado: o resto encosta sozinho.
- [ ] 3.3 Puxar a borda de um clipe para encurtar. Esperado: encurta com precisão de quadro.
- [ ] 3.4 Desfazer (Ctrl+Z) três vezes e refazer (Ctrl+Y). Esperado: volta e avança certinho.

## 4. Seleção (feeling do Illustrator)
- [ ] 4.1 Adicionar um texto e clicar nele no preview. Esperado: aparecem as alças na hora.
- [ ] 4.2 Arrastar e redimensionar o texto pelas alças. Esperado: responde sem atraso.
- [ ] 4.3 Clicar no texto no preview. Esperado: o mesmo item fica destacado na timeline e nas camadas.

## 5. Teste de junção timeline + motion (o mais importante da fase)
- [ ] 5.1 Adicionar um clipe de motion simples (ex.: texto que cresce). Esperado: aparece roxo na timeline.
- [ ] 5.2 Dar play passando pelo clipe de motion. Esperado: a animação aparece por cima do vídeo, sem travar.
- [ ] 5.3 Abrir o clipe de motion, mudar o tamanho final do texto e voltar. Esperado: a mudança aparece na timeline principal.

## 6. Exportar
- [ ] 6.1 Exportar em H.264 1080p. Esperado: termina sem erro; anotar o tempo: ____ s.
- [ ] 6.2 Abrir o arquivo exportado num player comum. Esperado: imagem, áudio e texto iguais ao preview.

## 7. Salvar e reabrir
- [ ] 7.1 Salvar o projeto, fechar o app e reabrir. Esperado: tudo exatamente como estava.

## Observações livres
O que ficou estranho, lento ou confuso, mesmo que não seja erro:

-
