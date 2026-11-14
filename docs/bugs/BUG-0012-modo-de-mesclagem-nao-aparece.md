# BUG-0012 — Modo de mesclagem da camada não muda nada no visor

- **Status:** corrigido
- **Aberto em:** 2026-11-14 · por: dono (teste da 0.1.8)
- **Corrigido em:** 2026-11-14
- **Módulo:** motion
- **Gravidade:** resultado errado

## Sintoma
No motion aberto, aba Camada → "Modo de mesclagem" → Multiplicar/Tela/Sobrepor… e nada muda no visor.

## Como reproduzir
1. Abrir um motion de texto por cima de um vídeo (o exemplo serve).
2. Escolher o texto, aba Camada, Modo de mesclagem = Diferença (ou Sobrepor).
3. Esperado: o texto se mistura com o vídeo de baixo (como no After quando o texto está na mesma comp do vídeo).
4. Obtido: nada muda.

## Teste que reproduz
- `oz-ponte` `camadas::tests::modo_de_mesclagem_muda_o_quadro_e_vai_para_o_clipe` (caminho completo: escrever → .ozmotion → FonteMotion → quadro do visor).
- `oz-video` `app::painel_motion::testes::modo_de_mesclagem_pelo_menu_vai_para_o_clipe` (clica na caixa do painel, confere a camada, o clipe na timeline e o Ctrl+Z).

## Causa
O modo era gravado e o motor (EffectCraft) aplica certo: com um sólido embaixo **dentro do motion**, Diferença muda o pixel (conferido no quadro do visor). Mas o motion é um clipe à parte na timeline: ele é desenhado com fundo transparente e só depois o FilmCraft o põe por cima do vídeo, sempre em "Normal". Misturar com transparente não muda nada, então o modo nunca chegava ao vídeo.

## Correção
- `oz_ponte::camadas::modo_para_o_clipe`: quando todas as camadas visíveis do motion usam o mesmo modo (o caso comum: um texto em Sobrepor por cima do vídeo), esse modo vai para o **clipe** do motion na timeline (parâmetro "blend" do efeito Opacity do FilmCraft, os 27 modos do Premiere; `indice_mescla_filmcraft` traduz; "Adicionar" vira Linear Dodge).
- `OzVideo::sincronizar_mescla_do_clipe` (app/painel_motion.rs) roda a cada versão gravada do motion (editar e Ctrl+Z).
- Limite: camadas com modos diferentes deixam o clipe em Normal (cada uma continua misturando com as de baixo dentro do motion). Misturar só uma camada com o vídeo e outra não pediria o vídeo dentro do motion (fica para depois).
- Observação: o menu tem 19 modos e abre com rolagem; os de baixo (Diferença…) pedem rolar a lista.

- **Commit:** (sem commit, a pedido)
- **Teste que impede voltar:** os dois acima.
