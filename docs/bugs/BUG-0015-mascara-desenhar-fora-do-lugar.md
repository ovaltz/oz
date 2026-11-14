# BUG-0015 — Máscara "+ Desenhar" caía fora do lugar desenhado

- **Status:** corrigido
- **Aberto em:** 2026-11-14 · por: dono (teste da 0.1.8: "não sei se funciona")
- **Corrigido em:** 2026-11-14
- **Módulo:** motion
- **Gravidade:** resultado errado

## Sintoma
Desenhar uma máscara com a caneta sobre um texto: o recorte não ficava onde os pontos foram clicados (o texto sumia em parte ou inteiro).

## Como reproduzir
1. Motion de texto (o texto entra subindo). Cursor no meio do motion.
2. Escolher o texto, cartão MÁSCARAS → + Desenhar, clicar 4 pontos em volta do texto e fechar no primeiro.
3. Esperado: o texto continua aparecendo dentro da máscara e o contorno fica onde foi desenhado.
4. Obtido: contorno deslocado (19 px no teste, o tamanho do "subir" da entrada); com pai, deslocado mais ainda.

Também: terminar com Enter com só 2 pontos não fazia nada, sem aviso.

## Teste que reproduz
`oz-ponte` `mascaras::tests::desenhar_no_texto_animado_fica_onde_foi_desenhado` (com o código antigo falhava: contorno em y 80,8 em vez de 100).

## Causa
`mascaras::adicionar_pontos` convertia os pontos da tela para o espaço da camada com a transformação do **começo** da camada (tempo 0), quando o texto ainda está no meio da entrada, e sem o pai. `mover_ponto` e `contorno_na_comp` também ignoravam o pai. Os testes antigos usavam um sólido parado, por isso passavam.

## Correção
- `mascaras::adicionar_pontos_no_tempo`: converte com a matriz da camada no instante do cursor (`EvalCtx::layer_to_comp`: âncora, escala, rotação e pai). O visor (`caneta_no_visor`) usa essa.
- `mover_ponto` e `contorno_na_comp` usam a mesma matriz (pai incluído).
- Menos de 3 pontos: aviso "A máscara precisa de pelo menos 3 pontos".
- Ainda não: + Retângulo/+ Elipse continuam centralizados pelo começo da camada (no espaço da camada, não da tela), o que é o esperado para eles.

- **Commit:** (sem commit, a pedido)
- **Teste que impede voltar:** o acima.
