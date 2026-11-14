# BUG-0008 — Não dava para arrastar uma mídia do painel Mídia para a timeline

- **Status:** corrigido (aguardando teste do dono)
- **Aberto em:** 2026-11-14 · por: dono (teste da 0.1.7 instalada)
- **Corrigido em:** 2026-11-14
- **Módulo:** interface
- **Gravidade:** incômodo

## Sintoma
Com o mouse de verdade, apertar num cartão do painel Mídia e arrastar até a timeline não fazia nada.

## Como reproduzir
1. Importar alguns arquivos (aparecem na grade da Mídia).
2. Apertar num cartão e arrastar até uma trilha da timeline; soltar.
3. Resultado esperado: um fantasma do clipe na timeline durante o arraste; ao soltar, o clipe entra ali.
4. Resultado obtido: nada acontecia.

## Teste que reproduz
`crates/oz-video/src/testes_tela.rs`: `arrastar_cartao_com_gesto_de_mouse_real` (um evento por quadro, passos de 4 px, relógio andando a 60 quadros/s, parada em cima do cartão antes de apertar, grade com 31 arquivos e rolagem) e `arrastar_cartao_com_aperto_e_movimento_no_mesmo_quadro`.
**Não consegui fazer esses testes falharem com o código da 0.1.7.** O egui_kittest processa um evento por quadro e, sem ajuda, deixa o relógio parado, então o gesto do teste é mais "limpo" que o real.

## Causa
A causa exata ficou sem confirmação (não reproduziu no teste). O ponto frágil era o mecanismo: o cartão só entregava o arraste ao egui (`dnd_set_drag_payload`) no **único quadro** em que o egui dizia que *aquele cartão* tinha começado a ser arrastado (`drag_started`). Isso depende de três coisas: o egui escolher o cartão (e não o ScrollArea da grade ou outro widget) como dono do arraste; o id automático do cartão continuar o mesmo entre o aperto e o começo do arraste; e esse quadro ser processado. Se qualquer uma falha, o arraste nunca começa. E fora da timeline não aparecia nada seguindo o mouse, então não dava para saber se o cartão tinha sido pego.

## Correção
- O cartão tem id fixo por arquivo (`("cartao_midia", item)`), que não muda se algo antes dele mudar na tela.
- O "pegar" não depende mais do `drag_started` do egui. O aperto do botão em cima do cartão visível fica guardado (`soltar.pegando`, pela posição). Todo quadro, antes dos painéis, `acompanhar_arraste_midia` inicia o arraste quando o mouse anda mais de 5 px com o botão apertado. Dois cliques continuam pondo no cursor.
- Um rótulo com o nome do arquivo acompanha o ponteiro por cima de tudo durante o arraste, com o cursor de "pegar". Na timeline continua o fantasma no tempo de destino, com ímã.
- Os presets usam o mesmo caminho.

- **Commit:** (sem commit nesta sessão)
- **Teste que impede voltar:** os dois testes acima e `arrastar_cartao_da_midia_para_a_timeline`.
