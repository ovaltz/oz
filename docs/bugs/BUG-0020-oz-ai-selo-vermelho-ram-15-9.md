# BUG-0020 — OZ AI Studio: selo "Pesado demais" para tudo na 3060 com 16 GB

- **Status:** corrigido e conferido no PC (2026-11-16)
- **Aberto em:** 2026-11-16 · por: PC
- **Corrigido em:** 2026-11-16 · por: sessão da nuvem
- **Módulo:** outro (oz-ai-motor, selo)
- **Gravidade:** resultado errado

## Sintoma
`oz-ai loja "C:\OZ AI Studio\Modelos"` no PC do dono (RTX 3060 12 GB, 16 GB de RAM):

```
z-image-turbo    Z-Image Turbo            11.3 GB  Pesado demais para o seu PC  faltam 11.3 GB
flux2-klein-4b   FLUX.2 Klein 4B          15.0 GB  Pesado demais para o seu PC  faltam 15.0 GB
wan22-5b         Wan 2.2 5B               16.9 GB  Pesado demais para o seu PC  faltam 15.6 GB
minimax-h3       MiniMax H3               52.0 GB  Pesado demais para o seu PC  faltam 25.3 GB
ace-step-15      ACE-Step 1.5 Turbo        9.3 GB  Pesado demais para o seu PC  faltam 9.3 GB
```
E `oz-ai selo 10 16` → `Pesado demais para o seu PC (RTX 3060 · 12 GB · 16 GB de RAM)`
(o roteiro da fase 1 espera "Roda bem no seu PC").

## Como reproduzir
1. PC com "16 GB" de RAM em que o Windows informa ~15,9 GB utilizáveis.
2. `cargo run -p oz-ai-motor --bin oz-ai -- selo 10 16`
3. Esperado: "Roda bem no seu PC". Obtido: "Pesado demais para o seu PC".

## Causa provável
`selo.rs::avaliar` devolve vermelho se `m.ram_mb < r.ram_mb`. O Windows informa a RAM total sem a
parte reservada pelo hardware (aqui ~15,9 GB = 16.251 MB (Win32_ComputerSystem)), menor que `16 * 1024` = 16.384 MB.
O teste `wan_5b_roda_bem_na_3060` passa porque usa exatamente `16 * 1024`. O texto da máquina
arredonda para "16 GB", escondendo a diferença.

Sugestão: tolerância (ex.: considerar a RAM arredondada para o GB mais próximo, ou aceitar ~5% a
menos) e um teste com `ram_mb` = 16.251.

## Teste que reproduz
`selo::testes::memoria_informada_um_pouco_abaixo_do_nominal` (RAM 16.251 MB e placa 12.282 MB; falhava, agora passa).

## Causa
Confirmada: o selo comparava a RAM informada pelo Windows (sem a parte reservada pelo hardware) com o valor nominal pedido.

## Tentativas que não funcionaram

## Correção
`selo::avaliar` compara a memória arredondada para o GB mais próximo (`nominal_mb`), tanto RAM quanto placa de vídeo. 15,9 GB conta como 16; 15,4 GB continua contando como 15.
