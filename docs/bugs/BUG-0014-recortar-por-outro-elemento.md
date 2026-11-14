# BUG-0014 — Recortar por outro elemento (track matte) não funcionava

- **Status:** corrigido
- **Aberto em:** 2026-11-14 · por: dono (teste da 0.1.8)
- **Corrigido em:** 2026-11-14
- **Módulo:** motion
- **Gravidade:** resultado errado

## Sintoma
Escolher "Recortar por outro elemento" não mostrava o recorte.

## Como reproduzir
1. No motion: texto por cima de um sólido (ou forma/imagem).
2. Escolher o sólido, aba Camada, Recortar por outro elemento = o texto.
3. Esperado (After): o sólido só aparece dentro das letras e o texto (o molde) some.
4. Obtido: o texto continuava inteiro por cima, com a cor de sempre; o recorte acontecia embaixo dele e parecia não ter feito nada.

## Teste que reproduz
`oz-ponte` `camadas::tests::recorte_esconde_o_molde_e_recorta` (caminho do visor: .ozmotion → FonteMotion → quadro; dentro das letras tem que dar o vermelho do sólido, sem o texto).

## Causa
O motor aplica o track matte certo, mas (como no After) quem esconde a camada usada de molde é quem liga o recorte: o After desliga o olho do molde sozinho. O nosso `camadas::escrever` só gravava o `track_matte`, então o molde continuava visível por cima.

## Correção
`camadas::escrever`: ao escolher o recorte, o molde fica escondido (`switches.video = false`, o olho); ao tirar ou trocar, o molde antigo volta a aparecer se nenhuma outra camada usa ele. `modo_para_o_clipe` ignora moldes.

- **Commit:** (sem commit, a pedido)
- **Teste que impede voltar:** o acima.
