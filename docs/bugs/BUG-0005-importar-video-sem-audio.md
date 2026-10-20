# BUG-0005 — Importar vídeo vinha sem a faixa de áudio

- **Status:** corrigido
- **Aberto em:** 2026-10-20 · por: dono (teste manual)
- **Corrigido em:** 2026-10-20
- **Módulo:** importação
- **Gravidade:** resultado errado (som do vídeo sumia)

## Sintoma
Importar (botão, Ctrl+I ou arrastar) um vídeo com som colocava só a imagem na timeline.
Arquivo só de áudio nem entrava ("the file has no picture").

## Causa
A importação usava `graphics.newFromFile` do FilmCraft, que cria uma *camada de imagem* por
cima (só vídeo).

## Correção
`edicao::importar`: `file.import` + `timeline.place` com imagem e som ligados. A imagem vai na
primeira trilha acima do que já aparece no trecho (V1 num projeto vazio), o som na primeira
trilha de áudio livre; cria trilha nova quando não há lugar. Só áudio vai para trilha de áudio;
imagem parada, vídeo mudo e `.ozmotion` continuam como camada por cima.

## Teste que reproduz
`crates/oz-video/src/exportar.rs` → `importar_video_com_som_traz_imagem_e_audio_ligados`.
