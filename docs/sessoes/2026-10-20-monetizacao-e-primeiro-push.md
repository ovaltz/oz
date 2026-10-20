# 2026-10-20 — Monetização e primeiro push

**Onde:** Claude Code no PC do dono (conversa, sem código).

## O que foi feito
- Debate sobre como monetizar a OZ Suite: assinatura única (OZ Suite Pro), doação por Pix no OZ Live, packs pagos, o que não cobrar.
- Leitura do planejamento do OZ Vídeo e análise da monetização por packs.
- Repositório iniciado e enviado para `github.com/ovaltz/oz` (privado).

## Decisões
Em `docs/decisoes.md`, bloco "2026-10-20 — Monetização". Principais:
- Lançamento só com packs gratuitos; packs são criados dentro do OZ Vídeo.
- OZ Studio Mobile (transmissão RTMP) descontinuado e retirado da loja.
- Monetização é renda complementar; hoje não há custo fixo.

## Observações
- Alerta técnico registrado no plano: patentes de H.264/HEVC na exportação.

## Próximo passo
Ver `docs/estado.md`.

## Continuação: ambiente e primeira compilação
- Rust 1.97, Build Tools 2026 e Windows SDK já estavam instalados.
- FilmCraft (`fb4cbda4`) e EffectCraft (`ef74d829`) clonados fora do repositório e compilados sem erros.
- Demos renderizadas pela linha de comando: EffectCraft 10 s em 13,9 s; FilmCraft 26,8 s em 56 s (11,4 quadros/s).
- Janelas dos apps ainda não abertas (dono fora de casa).
- Dúvida do dono: o encoder do Windows/placa gera arquivo "pesado" ou incompatível? Resposta: não, gera o mesmo H.264 em .mp4; muda só o programa que monta o arquivo.
