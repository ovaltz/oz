# BUG-0006 — Importar jogava toda a mídia na timeline

- **Status:** corrigido
- **Aberto em:** 2026-11-14 · por: dono (teste da 0.1.6)
- **Corrigido em:** 2026-11-14
- **Módulo:** interface
- **Gravidade:** incômodo

## Sintoma
Ao importar (Ctrl+I, Arquivo › Importar ou arrastando arquivos para a janela), todas as mídias iam direto para a timeline, empilhadas no cursor.

## Como reproduzir
1. Abrir um projeto.
2. Ctrl+I e escolher dois ou mais vídeos.
3. Resultado esperado: os arquivos aparecem no painel Mídia (como no Premiere, CapCut e After).
4. Resultado obtido: todos entravam na timeline.

## Teste que reproduz
`crates/oz-video/src/testes_tela.rs` → `importar_so_poe_no_painel_midia`.

## Causa
O diálogo e o "soltar arquivos" chamavam `edicao::importar`, que importa **e** põe no cursor.

## Correção
Novo `edicao::importar_para_midia` (só `file.import`) e `OzVideo::importar_arquivos` (em `app/midia_ui.rs`), usado pelo Ctrl+I, pelo menu e pelo soltar arquivos; mostra o painel Mídia depois. `.ozmotion` continua indo para o cursor e `.ozpack` instala. Para a timeline a mídia vai arrastando o cartão ou com dois cliques.

- **Commit:** (sem commit nesta sessão)
- **Teste que impede voltar:** `importar_so_poe_no_painel_midia`
