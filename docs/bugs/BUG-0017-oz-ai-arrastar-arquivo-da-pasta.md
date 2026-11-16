# BUG-0017 — OZ AI Studio: arrastar arquivo do Explorador para a tela não funciona

- **Status:** corrigido (falta o dono conferir no PC)
- **Aberto em:** 2026-11-15 · por: dono (teste no PC)
- **Corrigido em:** 2026-11-16 · por: sessão da nuvem
- **Módulo:** interface (OZ AI Studio, tela infinita)
- **Gravidade:** resultado errado

## Sintoma
Arrastar um arquivo de uma pasta do Windows e soltar na tela do app não cria bloco.
Só funciona pelo botão **Subir arquivo**.

## Como reproduzir
1. `npm run tauri dev` em `apps/oz-ai-studio` (ramo `ccr-9c96a163-9c33wv`).
2. Abrir uma pasta no Explorador do Windows.
3. Arrastar uma imagem/vídeo/áudio/.txt e soltar na tela pontilhada do app.
4. Resultado esperado (roteiro da fase 1, passo 3): cada arquivo vira um bloco.
5. Resultado obtido: nada acontece. Pelo "Subir arquivo" o mesmo arquivo funciona.

Dica para investigar: no Tauri 2 o arrastar do sistema chega pelo evento de arrastar-e-soltar da
janela (`dragDropEnabled` / `onDragDropEvent`), não pelo `drop` do HTML.

## Teste que reproduz
`apps/oz-ai-studio/src/config.test.ts` → "BUG-0017" (confere a opção da janela).

## Causa
No Tauri 2 a janela captura sozinha os arquivos arrastados do sistema (`dragDropEnabled`, ligado por padrão) e a página nunca recebe o `drop`. No navegador funcionava; no app, não.

## Tentativas que não funcionaram

## Correção
`"dragDropEnabled": false` na janela (`apps/oz-ai-studio/src-tauri/tauri.conf.json`): o arrastar chega à página e o código de soltar arquivos que já existia passa a funcionar.
