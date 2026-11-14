# BUG-0011 — Copiar e colar não funcionavam

- **Status:** corrigido
- **Aberto em:** 2026-11-14 · por: dono (teste da 0.1.7)
- **Corrigido em:** 2026-11-14
- **Módulo:** timeline / motion
- **Gravidade:** incômodo

## Sintoma
Ctrl+C e Ctrl+V não copiavam nem colavam clipes na timeline. Dentro do motion não existia copiar/colar de elementos.

## Como reproduzir
1. Escolher um clipe, Ctrl+C, levar o cursor para outro lugar, Ctrl+V.
2. Esperado: uma cópia no cursor.
3. Obtido: nada.

## Teste que reproduz
`testes_tela.rs` → `copiar_e_colar_na_timeline_com_os_eventos_do_windows` e `copiar_e_colar_camadas_no_motion` (mandam `Event::Copy`, `Event::Cut` e `Event::Paste`, como o app de verdade recebe). `oz-ponte/src/camadas.rs` → `copiar_e_colar_entre_motions_com_ids_novos`.

## Causa
O egui-winit (Windows) transforma Ctrl+C, Ctrl+X e Ctrl+V em `Event::Copy`, `Event::Cut` e `Event::Paste(texto)` **em vez** de teclas. Além disso, o colar só é entregue se a área de transferência do sistema tiver texto. O app só olhava `key_pressed(C/X/V)` com Ctrl, que nunca chegava. Os testes antigos mandavam teclas, por isso passavam. No motion, o ramo de atalhos não tinha copiar/colar.

## Correção
- `app/copiar_colar.rs`: os pedidos são lidos dos eventos e das teclas. Copiar e recortar também põem os nomes do que foi copiado na área de transferência do sistema, para o Windows entregar o Ctrl+V depois.
- Motion: Ctrl+C, Ctrl+X e Ctrl+V de camadas (`oz_ponte::camadas::copiar/colar`). A cópia fica numa área interna e cola no mesmo motion ou em outro, por cima de tudo, com ids novos; pai e recorte continuam ligados quando vêm juntos; imagens e sólidos vêm junto; o que foi colado fica escolhido. O Ctrl+Z tira.

- **Commit:** (sem commit nesta sessão)
