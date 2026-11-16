# Referências

## Documentos do projeto (na conta claude.ai do dono)
- Plano editável do OZ Vídeo: https://claude.ai/code/artifact/656d1bdd-d148-41b0-a943-817d1efa4c0c
- Protótipo visual da interface (4 telas): https://claude.ai/artifact/CYXEPNY4D8eKj7ujB7APxV

## Base técnica (ArtCraft, MIT OU Apache-2.0)
- FilmCraft (Premiere): https://github.com/storytold/filmcraft
- EffectCraft (After Effects): https://github.com/storytold/effectcraft
- Lacunas conhecidas do EffectCraft: https://github.com/storytold/effectcraft/blob/main/docs/gaps.md
- Requer Rust 1.95 ou mais novo. Interface em egui 0.36; GPU via wgpu.
- Regras de uso: manter LICENSE, NOTICE e ATTRIBUTION; não usar nome, marca ou logos do ArtCraft.

## Método de trabalho
- Fabio Akita, toolkit de IA: https://akitaonrails.com/2026/05/24/dicas-e-toolkit-de-ia-do-akita-ai-jail-ai-memory-ai-usagebar/
- ai-memory 2.0: https://akitaonrails.com/2026/09/02/ai-memory-2-0-melhor-sistema-memoria-agentes-e-times/
- ai-memory no GitHub: https://github.com/akitaonrails/ai-memory (Windows nativo experimental; WSL2 suportado)

## Referências de produto
- CapCut (presets de legenda), Animation Composer / Mister Horse (biblioteca de presets e modelo de packs), Opus Clip (análise, sem nota de viralidade), Affinity (suíte unificada), Illustrator (feeling de edição por objeto).

## Estudos de concorrentes (só ideias; código não entra no OZ)
- SupoClip (AGPL-3.0, acha cortes em vídeo longo, 9:16 com rosto): https://github.com/FujiwaraChoki/supoclip · estudo em `docs/estudos/supoclip.md`
- YuNet, detector de rosto do OpenCV (MIT), usado pelo SupoClip: https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet

## OZ AI Studio — programas e bibliotecas de terceiros
- ComfyUI (GPL-3.0): https://github.com/comfyanonymous/ComfyUI — roda como programa separado, só chamado. Conferir a licença antes de distribuir junto.
- aria2 (GPL-2.0): https://github.com/aria2/aria2 — programa separado, só chamado, para downloads.
- React Flow / @xyflow/react (MIT): https://github.com/xyflow/xyflow — tela infinita e blocos.
- Tauri (MIT ou Apache-2.0): https://github.com/tauri-apps/tauri — casca do app de desktop.
- Magnific MCP: https://docs.magnific.com/modelcontextprotocol — conexão com a conta do usuário.
- Chatterbox (MIT, Resemble AI): https://github.com/resemble-ai/chatterbox — voz; roda num ambiente Python separado.
- uv (MIT ou Apache-2.0, Astral): https://github.com/astral-sh/uv — instala o Python da voz.
