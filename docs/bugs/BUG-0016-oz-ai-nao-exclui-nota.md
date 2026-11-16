# BUG-0016 — OZ AI Studio: não dá para excluir uma nota

- **Status:** aberto
- **Aberto em:** 2026-11-15 · por: dono (teste no PC)
- **Corrigido em:**
- **Módulo:** interface (OZ AI Studio, tela infinita)
- **Gravidade:** incômodo

## Sintoma
Depois de criar uma nota, não há como excluí-la.

## Como reproduzir
1. `npm run tauri dev` em `apps/oz-ai-studio` (ramo `ccr-9c96a163-9c33wv`).
2. Clicar em **Nota** e escrever algo.
3. Tentar excluir a nota (selecionar e apertar Delete, como no roteiro da fase 1, passo 6).
4. Resultado esperado: a nota some.
5. Resultado obtido: a nota continua na tela; o dono não achou nenhum jeito de excluir.

## Teste que reproduz
(a fazer pela sessão da nuvem)

## Causa

## Tentativas que não funcionaram

## Correção
