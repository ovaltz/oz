# BUG-0018 — OZ AI Studio: tela não abre no Windows (`chat.ts` × `Chat.tsx`)

- **Status:** corrigido e conferido no PC (2026-11-16)
- **Aberto em:** 2026-11-15 · por: PC (teste do marco 3)
- **Corrigido em:** 2026-11-16 · por: sessão da nuvem
- **Módulo:** interface (OZ AI Studio)
- **Gravidade:** trava o app

## Sintoma
O app compila e a janela abre, mas a tela não carrega. No terminal do `npm run tauri dev`:

```
21:38:20 [vite] (client) [Unhandled error] SyntaxError: The requested module '/src/Chat.ts' does not provide an export named 'Chat'
```

## Como reproduzir
1. Windows, ramo `ccr-9c96a163-9c33wv` no commit `3dbafaf`.
2. Em `apps/oz-ai-studio`: `npm install` e `npm run tauri dev`.
3. Resultado esperado: tela com o chat ("Ligue o Claude", seletor de modelo, botão Memória).
4. Resultado obtido: erro acima; a tela não monta.

## Causa provável
Em `apps/oz-ai-studio/src/` existem `chat.ts` e `Chat.tsx`. No Windows o disco não diferencia
maiúsculas de minúsculas, então `import { Chat } from "./Chat"` (em `App.tsx:18`) é resolvido
para `chat.ts` (o Vite tenta `.ts` antes de `.tsx`), que não exporta `Chat`. No Linux da nuvem
os dois nomes são arquivos diferentes, por isso lá funciona.

Sugestão: renomear um dos dois (ex.: `chat.ts` → `chatLogica.ts`) para não depender de maiúsculas.
Também: `Documentos\OZ AI Studio\Projetos\Novo projeto\projeto.md` não foi criado (provavelmente
porque a tela não montou).

## Teste que reproduz
(a fazer pela sessão da nuvem — ex.: teste que falha se houver dois arquivos em `src/` com o mesmo
nome ignorando maiúsculas.)

## Causa

## Tentativas que não funcionaram

## Correção


## Correção (sessão da nuvem, 2026-11-16)
- Causa confirmada: o Windows não diferencia maiúscula de minúscula; `./Chat` achava `chat.ts`.
  O mesmo acontecia com `loja.ts` × `Loja.tsx`.
- `chat.ts` → `conversa.ts` e `loja.ts` → `catalogo.ts` (e os testes deles).
- Teste: `apps/oz-ai-studio/src/config.test.ts` → "BUG-0018: arquivos com o mesmo nome, só mudando
  maiúscula" (falha se aparecer qualquer par assim em `src/`; conferido criando um par de propósito).
- O teste de download instável, que eu tinha numerado como 0018 sem ver este, virou BUG-0019.
