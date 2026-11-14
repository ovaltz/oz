# 2026-11-13 — Cortes dentro do OZ Vídeo

**Onde:** Claude Code no PC do dono.

## O que foi feito
- Decisão do dono registrada: cortes estilo OpusClip entram no OZ Vídeo, completos (fala + relatório do OZ Live). Muda a decisão de 27/10.
- `cortes.rs` (motor), `cortes_fluxo.rs` (monta cada corte), `app/cortes_tela.rs` (tela), `transcricao::transcrever_trechos`, `ia::pedir_json`/`pedido_site`/`achar_json`.
- Teste de ponta a ponta com vídeo real: 2 cortes exportados em 1080×1920 com legenda.
- Roteiro manual: `docs/testes/roteiro-cortes.md`.

## Por quê
Quase tudo já existia no OZ Vídeo (transcrição, rosto, legenda, IA, 9:16, exportar); um app só evita passar o corte de um programa para outro.

## Cuidados
- Nenhum código do SupoClip (AGPL); só as ideias do estudo.
- Nos testes a chave do Claude é sempre ignorada (nada de chamar a API de verdade).

## Bugs
Nenhum aberto.

## Próximo passo
Dono seguir o roteiro com uma live real e um podcast; testar o caminho pela fala com a chave do Claude.
