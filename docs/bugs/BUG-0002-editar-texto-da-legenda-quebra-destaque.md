# BUG-0002 — Corrigir o texto de uma legenda bagunçaria o destaque da palavra

- **Status:** corrigido
- **Aberto em:** 2026-10-20 · por: IA (revisão da tela antes do teste do dono)
- **Corrigido em:** 2026-10-20
- **Módulo:** legendas
- **Gravidade:** resultado errado

## Sintoma
Ao corrigir no painel o texto de um bloco de legenda (ex.: um erro de transcrição), os trechos de
estilo continuavam com o tamanho do texto antigo: a cor de destaque cairia em letras erradas.

## Como reproduzir
1. Gerar legendas; abrir o motion; escolher um bloco.
2. Mudar o texto na caixa TEXTO para outro com tamanho diferente.
3. Esperado: a palavra falada continua destacada inteira.
4. Obtido (antes da correção): destaque desalinhado.

## Teste que reproduz
`crates/oz-ponte/src/criar.rs` → `corrigir_o_texto_da_legenda_mantem_o_destaque`.

## Causa
`escrever_texto` trocava `doc.text` mas não os `runs` (trechos de estilo), que têm comprimentos fixos.

## Correção
`reajustar_trechos` refaz um trecho por palavra do texto novo, mantendo destacada a palavra na mesma
posição em cada keyframe; os tamanhos dos trechos acompanham a mudança de tamanho do texto.

- **Commit:** (este commit)
- **Teste que impede voltar:** o mesmo acima.
