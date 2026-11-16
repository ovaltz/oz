# BUG-0021 — OZ AI Studio: `oz-ai chat local` parece travar com a saída num cano

- **Status:** corrigido e conferido no PC (2026-11-16)
- **Aberto em:** 2026-11-16 · por: PC (relatório `2026-11-16-0500-pc.md`)
- **Corrigido em:** 2026-11-16 · por: sessão da nuvem
- **Módulo:** motor (oz-ai-motor, cerebro_local) — só pela linha de comando
- **Gravidade:** incômodo

## Sintoma
`oz-ai chat local:qwen3.5:9b "diga oi" | Out-String` com o Ollama fechado: responde, mas o
comando nunca termina.

## Causa
O `oz-ai` liga o `ollama serve`, que continua rodando. No Windows o processo novo herda as saídas
"herdáveis" do terminal; o cano do PowerShell fica aberto pelo Ollama e nunca fecha.

## Teste que reproduz
Sem teste automático possível na nuvem (comportamento de herança de saídas do Windows). Conferência
manual no PC: o mesmo comando com `| Out-String` deve terminar logo depois da resposta.

## Correção
`cerebro_local::nao_herdar_terminal`: antes de ligar o servidor, marca as saídas padrão do próprio
`oz-ai` como não herdáveis (`SetHandleInformation`). Saídas do `ollama serve` já iam para "nulo".
