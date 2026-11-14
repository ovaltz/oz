# Repositórios avaliados para EFEITOS e PRESETS do OZ Vídeo (14/11/2026)

Critério: o OZ Vídeo é Rust/egui, offline, sem navegador nem Node em produção, licença proprietária (GPL/AGPL só como ideia). Os dados de estrelas, licença e data vieram do `gh api` em 14/11/2026. Os 11 links conferem com os enviados pelo dono. Nenhum repositório foi clonado nem executado.

---

## 1. lemomo-ai/lemo-opuscar ("Lemo Opuscar")
- **~16,0k estrelas · licença mista · push 12/11/2026 · JavaScript**
- **O que é:** um kit para o Claude Code com 99 "estilos de filme". Cada estilo traz um `STYLE.md` (o prompt de estilo) e um filme demo feito só com código, sem modelo de vídeo.
- **Utilidade: ALTA** (para a IA e para o catálogo de presets).
  - (c) Cada `STYLE.md` descreve paleta, tipografia, ritmo, transições e composição. É um modelo para os "estilos" que o "Criar com IA" deve conhecer e para agrupar o pack de presets pela aparência.
  - (b) O código dos demos (MIT) mostra como cada visual é feito (grão, néon, aquarela, LiDAR, jornal), então dá para reimplementar em Rust.
  - (d) A galeria serve de referência visual.
- **Riscos:** os `.md` são **CC BY-NC 4.0 (uso não comercial)**. Não copiar o texto para o app; escrever os nossos a partir da ideia. O código em `core/`, `tools/` e nos demos é MIT. Os filmes são CC BY 4.0. O Clawd e as marcas de terceiros ficam de fora da licença. Os demos rodam em navegador/Node.

## 2. Vincentwei1021/video-shotcraft ("Video ShotCraft")
- **~19,4k estrelas · Apache-2.0 · push 11/11/2026 · TypeScript (Remotion)**
- **O que é:** skill de Claude Code/Codex para vídeos promocionais de produto. Tem 124 cartões de receita de plano (150 shots), storyboard, sincronia com a batida, sound design, conferência de frames e exportação para o JianYing/CapCut.
- **Utilidade: ALTA.** É o repositório mais alinhado com a ideia de "pack de presets + IA".
  - (a) A Apache-2.0 permite uso comercial, com o NOTICE e a atribuição mantidos. As receitas em `references/shots/**.md` têm durações, easings e ordem de entrada que dá para traduzir em presets JSON do EffectCraft.
  - (b) O `references/music-beat-sync.md` e os demos `rhythm/beat-cut-moves` (BeatCutAccelerando, PaparazziFlash) mostram a lógica de corte na batida para reimplementar.
  - (c) O formato de cartão (quando usar, duração, camadas, easing) serve de modelo para o catálogo que a IA consulta.
  - Também serve de referência de mola, stagger e texto por palavra, e o "Motion Workbench" de referência de interface.
- **Riscos:** é tudo Remotion/React/Node, então é preciso portar a lógica. A Apache exige atribuição.

## 3. librosa/librosa
- **~8,9k estrelas · ISC (permissiva) · push 14/11/2026 · Python**
- **O que é:** a biblioteca de referência para análise de áudio e música: onset, beat tracking, tempo, espectrograma, chroma e RMS.
- **Utilidade: ALTA** (como algoritmo).
  - (b) Reimplementar em Rust o `onset_strength` (fluxo espectral), o `beat_track` (programação dinâmica de Ellis) e o `tempo`, mais a energia por banda para animação reativa (pulsar, shake e zoom na batida, detecção de drop). Isso destrava presets como "corte na batida" e "texto pulsa no bumbo". Para a FFT, usar `rustfft`/`realfft` (MIT/Apache).
  - (a) A ISC permite portar a lógica livremente. O aubio é GPL, então serve só como ideia.
- **Riscos:** o Python não entra no app. O resultado precisa ser testado com músicas reais.

## 4. pmndrs/react-postprocessing (e a lib base pmndrs/postprocessing)
- **~1,6k estrelas · MIT · push 21/10/2026 · TypeScript**
- **O que é:** wrapper React da lib `postprocessing` do three.js, com bloom, aberração cromática, glitch, noise/grão, vinheta, DOF, scanline, pixelation, LUT, god rays e tilt-shift.
- **Utilidade: ALTA** (pelos shaders).
  - (a)/(b) O valor está nos shaders GLSL da `pmndrs/postprocessing` (MIT), para portar para WGSL ou CPU: Bloom, ChromaticAberration, Glitch, Noise, Vignette, Scanline, Pixelation, LUT3D, ToneMapping, ShockWave e TiltShift. O wrapper React em si não serve.
- **Riscos:** de licença, só manter o aviso. O trabalho é o porte de GLSL para WGSL.

## 5. mrdoob/three.js
- **~118k estrelas · MIT · push 14/11/2026 · JavaScript**
- **O que é:** a biblioteca 3D de referência para web (WebGL/WebGPU).
- **Utilidade: MÉDIA.** Não dá para usar direto, mas é a melhor referência para o 3D que falta no motor.
  - (b) Câmera perspectiva e camadas 2.5D estilo After, curvas para caminhos de câmera (CatmullRom, Bezier3), texto 3D extrudado e shaders em `examples/jsm/shaders` (Film, RGBShift, DigitalGlitch, Bokeh, Afterimage), tudo MIT. Em Rust, o caminho é wgpu + glam (ou `three-d`).
- **Riscos:** é um repositório enorme. Ler só os arquivos pontuais.

## 6. patch-gg/pixelfx
- **~7,4k estrelas · MIT · push 13/11/2026 · JavaScript**
- **O que é:** 244 efeitos de pixel art (fogo, explosão, raio, clima, glitch, UI), cada um em pouco código, rodando sobre um simulador de partículas (`src/core/sim.js`).
- **Utilidade: MÉDIA.**
  - (b) Partículas determinísticas e a sequência antecipação → impacto → congelamento → recuperação. É um bom modelo para presets de impacto e transição (flash, pow, poeira, faíscas) e para timing de overshoot.
  - (d) Pode virar um pack "Retro/8-bit", que combina com o público gamer da suíte.
- **Riscos:** o `sim.js` e alguns efeitos foram adaptados de Hugo Duprez/Sprite Fusion. Conferir o cabeçalho de cada arquivo antes de portar.

## 7. yihui-dev/awesome-opus5-5-videos ("Opus 5.5 videos")
- **~15,2k estrelas · MIT · push 13/10/2026 · sem código**
- **O que é:** 703 prompts (em `prompts/` e `data/videos.json`) de vídeos virais que o Opus 5.5 fez em código. Categorias: motion graphics, explainers, 3D e jogos.
- **Utilidade: MÉDIA** (c). É um corpus para calibrar o "Criar com IA": mostra o vocabulário dos pedidos reais e rende exemplos few-shot. Dá para filtrar por "motion graphics".
- **Riscos:** a MIT cobre a curadoria, mas cada prompt é do seu autor. Usar só como estudo. Os prompts geram HTML/Three.js, então precisam ser adaptados ao nosso JSON.

## 8. joeseesun/opus-video-prompts ("Opus video prompts")
- **~1,1k estrelas · SEM LICENÇA · push 27/09/2026 · sem código**
- **O que é:** 18 prompts completos e 54 casos (em chinês), com uma seção de lições de escrita de prompt.
- **Utilidade: BAIXA a MÉDIA** (c/d). As lições (storyboard antes, conferir os frames, effort alto) ajudam no prompt de sistema. Repete muito do item 7.
- **Riscos:** sem licença, todos os direitos ficam reservados ao autor. Só leitura.

## 9. JohnHeibel/ClaudeAnimationBase ("Claude Animation Base")
- **~3,0k estrelas · MIT · push 24/09/2026 · JavaScript (p5.js + p5.brush)**
- **O que é:** kit para animar um personagem desenhado à mão com o Claude. O `ANIMATION_GUIDE.md` traz regras de timing, princípios de animação e o fluxo storyboard → shots → contact sheet.
- **Utilidade: BAIXA a MÉDIA.**
  - (c) As regras do guia (MIT) servem para o prompt da IA: "algo acontece em toda cena", "sempre transição", conferir por contact sheet.
  - (b) A "linha fervendo" (traço tremido) pode virar um efeito de texto/forma desenhado à mão.
- **Riscos:** o Clawd é da Anthropic e não pode ser usado. A renderização depende do Chrome headless.

## 10. ahujasid/mcp-for-blender ("Blender MCP")
- **~34,4k estrelas · MIT · push 13/11/2026 · Python**
- **O que é:** servidor MCP com addon para um LLM controlar o Blender (criar cena, objetos e materiais, buscar assets online).
- **Utilidade: BAIXA.** Só inspiração (d): o padrão "LLM chama ferramentas que mexem na cena" é parecido com o nosso roteiro JSON → camadas.
- **Riscos:** exige Blender, Python/uv e rede, o que não cabe num app offline.

## 11. pmndrs/react-three-rapier ("React Rapier")
- **~1,6k estrelas · MIT · push 12/10/2026 · TypeScript**
- **O que é:** física Rapier para o react-three-fiber.
- **Utilidade: BAIXA.** O wrapper não serve. O motor por trás, o **Rapier, é Rust nativo** (`rapier2d`, Apache-2.0) e pode render presets de física (letras quicando, confete). Para mola/overshoot não precisa de física: um oscilador amortecido analítico resolve.
- **Riscos:** a simulação precisa ser determinística ou pré-calculada para o scrub da timeline funcionar.

---

## Tabela-resumo (por utilidade)

| # | Repositório | Utilidade | Licença | Uso principal |
|---|---|---|---|---|
| 1 | Vincentwei1021/video-shotcraft | ALTA | Apache-2.0 | Receitas → presets JSON; corte na batida; formato de catálogo para a IA |
| 2 | lemomo-ai/lemo-opuscar | ALTA | MIT (código) / **CC BY-NC (docs)** | Catálogo de estilos visuais (só a ideia dos STYLE.md) |
| 3 | librosa/librosa | ALTA | ISC | Onset/beat/tempo em Rust |
| 4 | pmndrs/react-postprocessing (+postprocessing) | ALTA | MIT | Shaders de bloom, glitch, aberração, grão, LUT |
| 5 | mrdoob/three.js | MÉDIA | MIT | Referência de 3D/2.5D e shaders de filme |
| 6 | patch-gg/pixelfx | MÉDIA | MIT (conferir cabeçalhos) | Partículas, timing de impacto, pack Retro |
| 7 | yihui-dev/awesome-opus5-5-videos | MÉDIA | MIT (curadoria) | Corpus de prompts para a IA |
| 8 | JohnHeibel/ClaudeAnimationBase | BAIXA a MÉDIA | MIT | Regras de animação para o prompt; traço tremido |
| 9 | joeseesun/opus-video-prompts | BAIXA a MÉDIA | sem licença | Lições de prompt (só leitura) |
| 10 | ahujasid/mcp-for-blender | BAIXA | MIT | Padrão LLM → ferramentas |
| 11 | pmndrs/react-three-rapier | BAIXA | MIT | Indica o `rapier2d` (Rust) para física |

## Recomendação: o que aproveitar primeiro
1. **Shaders da `pmndrs/postprocessing` (MIT):** portar Bloom, ChromaticAberration, Glitch, Noise/Grão, Vignette e LUT para WGSL.
2. **Beat tracking no estilo librosa em Rust** (fluxo espectral + DP de Ellis com `realfft`): presets de corte e pulso na batida, mais um campo `beats` no JSON da IA.
3. **Receitas do video-shotcraft (Apache-2.0):** traduzir 20 a 30 cartões (títulos, tarjas, stagger por palavra, transições) em presets e adotar o formato de cartão no catálogo da IA.
4. **Mola/overshoot analítica** (massa, rigidez, amortecimento) e stagger por letra/palavra, sem dependência externa.
5. **Prompt do "Criar com IA":** escrever estilos próprios inspirados no lemo-opuscar (sem copiar texto CC BY-NC) e regras inspiradas no ClaudeAnimationBase e no awesome-opus5-5.
