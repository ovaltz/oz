# BUG-0025 — OZ AI Studio: testes com servidor de mentira falham no Windows ("Peer disconnected")

- **Status:** corrigido
- **Aberto em:** 2026-11-26 · por: Claude do PC
- **Corrigido em:** 2026-11-26 · por: Claude do PC
- **Módulo:** motor (oz-ai-motor, testes de geracao e cerebro_local)
- **Gravidade:** incômodo (só nos testes automáticos)

## Sintoma
`cargo test -p oz-ai-motor` no Windows falhava quase sempre em
`geracao::testes::gera_do_comeco_ao_fim`, `geracao::testes::recusa_vira_mensagem_clara` e às vezes
em `cerebro_local::testes::conversa_com_o_ollama`:
```
panicked at crates\oz-ai-motor\src\geracao.rs:853:9:
io: Peer disconnected
```

## Como reproduzir
No Windows, `cargo test -q -p oz-ai-motor --lib` 3 vezes seguidas.

## Teste que reproduz
Os próprios três testes acima (falhavam em 3 de 3 rodadas).

## Causa
O servidor de mentira lia só um pedaço do pedido (`read` uma vez), respondia e fechava. Quando o
corpo do pedido (o fluxo do ComfyUI em JSON) não tinha chegado inteiro, o Windows fecha a conexão
com dados não lidos mandando RST, e o cliente vê "Peer disconnected" antes de ler a resposta.

## Correção
`geracao::testes::ler_pedido_inteiro` lê o cabeçalho e o corpo inteiro (pelo Content-Length) antes
de responder; os dois servidores de mentira usam essa função. Conferido com 4 rodadas completas
seguidas sem falha.
