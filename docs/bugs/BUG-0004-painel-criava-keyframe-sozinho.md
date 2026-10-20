# BUG-0004 — Só mostrar o painel criava keyframe sozinho

- **Status:** corrigido
- **Aberto em:** 2026-10-20 · por: IA (teste da roda de ferramentas)
- **Corrigido em:** 2026-10-20
- **Módulo:** interface
- **Gravidade:** resultado errado (keyframes a mais, Ctrl+Z com passos fantasmas)

## Sintoma
Com um texto animado aberto, a opacidade ganhava um keyframe no cursor sem ninguém mexer, e o
contexto da roda virava "curvas" porque passava a existir keyframe no cursor.

## Como reproduzir
1. Na timeline, apertar T (texto novo, já animado).
2. Esperar alguns quadros sem mexer.
3. Esperado: opacidade com 4 keyframes (entrada e saída).
4. Obtido: 5 keyframes; o 5º no cursor.

## Teste que reproduz
`crates/oz-video/src/testes_tela.rs` → `mostrar_o_painel_nao_cria_keyframe`.

## Causa
O valor calculado entre keyframes saía 100,0000001. O campo numérico (limitado a 0–100) corrigia
para 100 ao desenhar e avisava "mudou"; o painel tratava como edição e gravava keyframe.

## Correção
Campos numéricos com `clamp_existing_to_range(false)`: limitam só o que a pessoa digita/arrasta,
não o valor mostrado.

- **Commit:** (este commit)
- **Teste que impede voltar:** o mesmo acima.
