# BUG-0019 — OZ AI Studio: teste do download falhava às vezes no Linux

- **Status:** corrigido
- **Aberto em:** 2026-11-16 · por: sessão da nuvem
- **Corrigido em:** 2026-11-16 · por: sessão da nuvem
- **Módulo:** motor (oz-ai-motor, download)
- **Gravidade:** incômodo (só nos testes automáticos)

## Sintoma
`download::testes::baixar_repassa_o_progresso_e_o_fim` falhou 1 vez em várias rodadas completas;
rodando só os testes de download, sempre passava.

## Como reproduzir
`cargo test -p oz-ai-motor` várias vezes seguidas (os testes rodam em paralelo).

## Teste que reproduz
O próprio `baixar_repassa_o_progresso_e_o_fim` (intermitente).

## Causa
Corrida conhecida do Linux: o teste grava um "aria2c" de mentira e o executa logo em seguida; se
outro teste abre um processo nesse instante, o arquivo ainda está aberto no processo novo e o
sistema recusa executar ("Text file busy", erro 26).

## Correção
`download::abrir` tenta abrir o processo de novo (até 5 vezes, 50 ms) só nesse erro. Sem efeito no
Windows. Conferido com 6 rodadas completas seguidas sem falha.
