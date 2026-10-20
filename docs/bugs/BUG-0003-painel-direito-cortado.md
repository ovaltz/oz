# BUG-0003 — Painel da direita cortado no motion de legenda

- **Status:** corrigido
- **Aberto em:** 2026-10-20 · por: IA (print da tela)
- **Corrigido em:** 2026-10-20
- **Módulo:** interface
- **Gravidade:** incômodo

## Sintoma
Num motion de legenda, o painel de propriedades (estilo + texto + entrada + transformação) passava
da altura da janela e os últimos controles ficavam inacessíveis.

## Como reproduzir
1. `oz-video.exe --legendas-demo-motion`.
2. Esperado: dá para chegar a todos os controles do painel.
3. Obtido: botões de ENTRADA cortados, propriedades invisíveis.

## Teste que reproduz
Conferido por print (sem teste automático: depende da altura da janela).

## Causa
Painel sem rolagem.

## Correção
Conteúdo do painel dentro de uma área com rolagem vertical.

- **Commit:** (este commit)
