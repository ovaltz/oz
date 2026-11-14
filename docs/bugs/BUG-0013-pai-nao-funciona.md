# BUG-0013 — Pai (parent) parecia não funcionar

- **Status:** corrigido
- **Aberto em:** 2026-11-14 · por: dono (teste da 0.1.8)
- **Corrigido em:** 2026-11-14
- **Módulo:** motion
- **Gravidade:** resultado errado

## Sintoma
Escolher um Pai no painel Camada não parecia fazer nada.

## Como reproduzir
1. No motion: + Nulo; escolher o texto, aba Camada, Pai = Nulo.
2. Tentar mover o nulo no visor para levar o texto junto.
3. Esperado: clicar/arrastar o nulo (o quadrado do nulo, como no After) e o texto ir junto; arrastar o filho andar junto com o mouse.
4. Obtido: o nulo não podia ser clicado no visor (não tem pixels, não entrava na lista de caixas); com o pai em escala diferente de 100% ou girado, arrastar o filho andava pela metade ou torto.

## Teste que reproduz
- `oz-ponte` `camadas::tests::pai_leva_o_filho_no_quadro` (mover o pai leva o filho no quadro do visor; já passava: o motor estava certo).
- `oz-ponte` `selecao::tests::arrastar_filho_de_pai_escalado_segue_o_mouse` (falhava: o filho andava 20 px em vez de 40, e o nulo não entrava na seleção).

## Causa
O parentesco em si funcionava (gravado, relido e desenhado; ao ganhar pai o elemento fica no lugar, como no After, então "nada muda" na hora). O que travava o uso: (1) `caixas_camadas` só devolvia camadas com pixels, então o nulo não podia ser escolhido nem arrastado no visor; (2) `selecao::deslocar` somava o deslocamento da tela direto na posição do filho, que é medida no espaço do pai.

## Correção
- `timeline_motion::caixas_para_selecao`: caixas da seleção do visor com o nulo como quadrado de 100×100 (usado em `app/selecao_motion.rs`; a adaptação de conteúdo continua com `caixas_camadas`).
- `selecao::deslocar` / `aplicar_deslocamentos` convertem o deslocamento para o espaço do pai (inversa da matriz do pai no meio do motion).

- **Commit:** (sem commit, a pedido)
- **Teste que impede voltar:** os dois acima.
