# BUG-0016 — OZ AI Studio: não dá para excluir uma nota

- **Status:** corrigido (falta o dono conferir no PC)
- **Aberto em:** 2026-11-15 · por: dono (teste no PC)
- **Corrigido em:** 2026-11-16 · por: sessão da nuvem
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
`apps/oz-ai-studio/src/bugs.test.tsx` → "BUG-0016: excluir nota" (falhava: não havia botão; agora passa).

## Causa
A nota era só uma caixa de texto ocupando o bloco inteiro: clicar nela entrava no texto em vez de selecionar o bloco, então o Delete apagava letras, não a nota. E não havia botão de excluir.

## Tentativas que não funcionaram

## Correção
Toda nota e todo bloco ganham um botão **×** no canto de cima ("Excluir bloco"), que tira o bloco e as ligações dele. A nota ganhou uma faixa de cima ("Nota") para pegar, mover e selecionar. Arquivos: `apps/oz-ai-studio/src/blocos.tsx`, `src/estilo.css`.
