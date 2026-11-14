# BUG-0007 — Timeline sem caixa de seleção

- **Status:** corrigido
- **Aberto em:** 2026-11-14 · por: dono (teste da 0.1.6)
- **Corrigido em:** 2026-11-14
- **Módulo:** timeline
- **Gravidade:** incômodo

## Sintoma
Arrastar o mouse num espaço vazio das trilhas (fora do motion) não selecionava vários clipes: o mouse ficava preso arrastando o cursor.

## Como reproduzir
1. Abrir o projeto de exemplo.
2. Apertar o mouse num vazio da V3 e arrastar até cobrir clipes da V2 e da V1.
3. Resultado esperado: uma caixa aparece e os clipes que ela encosta ficam escolhidos.
4. Resultado obtido: o cursor andava junto com o mouse; nada era escolhido.

## Teste que reproduz
`crates/oz-video/src/testes_tela.rs` → `caixa_de_selecao_escolhe_varios_e_delete_apaga_todos` (também `clicar_no_vazio_limpa_e_ctrl_clique_soma` e `arrastar_um_da_selecao_move_todos`).

## Causa
`comecar_arraste` devolvia `Arraste::Cursor` sempre que não havia clipe sob o mouse; a caixa (`Arraste::Caixa`) só existia na timeline do motion.

## Correção
Fora da régua, arrastar no vazio começa `Arraste::Caixa`; ao soltar, `selecionar_caixa` (em `app/soltar_midia.rs`) escolhe os clipes encostados (Shift/Ctrl somam). Ctrl+clique soma/tira como o Shift. Pegar um clipe de uma seleção de vários mantém a seleção e `edicao::mover_varios` move todos num passo do Ctrl+Z. A régua continua movendo o cursor.

- **Commit:** (sem commit nesta sessão)
- **Teste que impede voltar:** os três testes acima.
