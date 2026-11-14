# BUG-0010 — Clipe de motion não esticava além da duração do motion

- **Status:** corrigido (só pelo fim; pelo começo ainda não)
- **Aberto em:** 2026-11-14 · por: dono (teste da 0.1.7)
- **Corrigido em:** 2026-11-14
- **Módulo:** timeline / motion
- **Gravidade:** incômodo

## Sintoma
Um retângulo (ou texto, ou preset) feito como motion não crescia na timeline além da duração com que nasceu. Isso também explica "esticar o clipe não estica o miolo" dos presets (`docs/testes/presets-oz-motion.md`).

## Como reproduzir
1. Pôr uma forma de 3 s na timeline.
2. Puxar a borda do fim para 8 s.
3. Esperado: o clipe fica com 8 s, a entrada continua no começo e a saída acontece no fim novo.
4. Obtido: parava em 3 s. O FilmCraft trata o `.ozmotion` como mídia de duração fixa.

## Teste que reproduz
`edicao.rs` → `esticar_clipe_de_motion_estica_o_motion`; `oz-ponte/src/barras.rs` → `esticar_leva_a_saida_para_o_fim_e_a_entrada_fica`.

## Causa
O aparar só mandava `timeline.trim`, que não passa da duração da mídia. A duração do motion (`comp.duration`) nunca mudava.

## Correção
- `oz_ponte::barras::esticar_motion`: muda a duração da composição. O ponto que separa a entrada da saída é o meio do maior trecho sem keyframes. O que vem depois dele anda junto (keyframes e camadas que só começam na saída); camadas que iam até o fim acompanham. Encolher faz o contrário, sem a saída passar por cima da entrada.
- `edicao::aparar`, para a borda do fim de um clipe de motion: quando o fim novo passa da duração (ou quando encolhe um clipe que ia até o fim), grava o motion esticado numa **cópia** do arquivo, troca a mídia do item (`media.replaceFootage`, que relê a duração) e então apara. Por ser uma cópia, o Ctrl+Z volta ao arquivo antigo (são dois passos: trocar a mídia e aparar).
- Ainda não feito: esticar pelo começo do clipe.
- Outros clipes que usam o mesmo arquivo de motion passam a usar o esticado também.

- **Commit:** (sem commit nesta sessão)
