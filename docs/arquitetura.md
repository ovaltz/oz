# Arquitetura do OZ Vídeo

> Como as peças se encaixam. Atualizar quando a estrutura mudar.

## Crates (pastas em `crates/`)

| Crate | O que faz | Depende de |
| --- | --- | --- |
| `oz-ponte` | Faz um motion (composição do EffectCraft) virar fonte de mídia do FilmCraft. Formato `.ozmotion`. Conta de tempo da timeline de motion. | FilmCraft (media, frame, time, color), EffectCraft (project, render) |
| `oz-motor` | Monta a sessão do FilmCraft como o OZ Vídeo usa: placa de vídeo, encoders do Windows, abridor de `.ozmotion`. | `oz-ponte`, FilmCraft (engine, export, gpu, platform) |
| `oz-video` | O app (interface própria, egui). | `oz-motor`, `oz-ponte` |

Os motores entram como dependências Git presas a um commit (ver `Cargo.toml` e `docs/decisoes.md`).

## A junção: motion como clipe

1. Um motion fica num arquivo `.ozmotion`: `{"ozMotion": 1, "comp": <id>, "projeto": <projeto do EffectCraft>}`.
2. O abridor `oz_ponte::abridor` é registrado no `MediaPool` do FilmCraft. Quando a timeline importa um `.ozmotion`, ele devolve uma `FonteMotion`.
3. `FonteMotion` implementa o `MediaSource` do FilmCraft: a cada quadro pedido, chama `effectcraft_render::render_frame` e converte o resultado.
4. Conversão de cor: o EffectCraft entrega RGBA pré-multiplicado em sRGB; o FilmCraft compõe em RGBA pré-multiplicado **linear**. A ponte desfaz a pré-multiplicação, converte para linear e pré-multiplica de novo.
5. Tempo: os dois motores usam a mesma unidade (254.016.000.000 ticks por segundo). Não há conversão de escala.
6. Os dois motores usam as mesmas versões de wgpu (30.0.1) e egui (0.36.2): um app só, uma placa de vídeo só.

## Timeline de motion (dois cliques no clipe)

- A régua continua no **tempo do vídeo inteiro**. `MapaTempo` converte entre o tempo do vídeo e o do motion (`video_para_motion`, `motion_para_video`), levando em conta onde o clipe começa e quanto do início foi cortado.
- Camadas do motion: `timeline_motion::faixas` devolve cada camada com início, fim e keyframes já no tempo do vídeo. Keyframes do EffectCraft ficam no tempo da camada; a conversão passa por `Layer::comp_time`.
- Embaixo, o vídeo completo aparece como uma faixa única de miniaturas (uma por segundo, geradas aos poucos) e, abaixo dela, a faixa de áudio: a onda do som já mixado da sequência (`oz_motor::CalculoOnda`, numa thread separada; o app recebe o resultado por um canal).
- Fora do trecho do clipe, a área fica escurecida (o motion não aparece ali).
- Visor: "Vídeo completo" (programa inteiro do FilmCraft) ou "Só motion" (a composição sobre xadrez).
- Play manual; dentro do motion, toca só o trecho do clipe.

## Pontos de atenção

- O `Cargo.lock` veio do EffectCraft, e o `[patch]` do `hayro-syntax` precisa ficar repetido no nosso `Cargo.toml`. Sem isso, o `craft-pdf` não compila.
- O EffectCraft usa por dentro uma versão mais antiga do FilmCraft (codecs, commit `2c5ba7a7`). Hoje entram as duas no programa. Funciona porque a ponte só troca dados simples (pixels, números), mas aumenta o tamanho e o tempo de compilação. Unificar depois com `[patch]`.
- Edição do motion ainda não grava de volta no `.ozmotion` nem avisa o cache de quadros do FilmCraft. Quando a edição existir, a fonte precisa ser substituída no `MediaPool` (`insert_file`) a cada mudança.
- Exportação: NVENC e Media Foundation só funcionam depois de `oz_motor::ligar_hardware()`.
