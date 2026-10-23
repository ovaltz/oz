# 2026-10-23 — Começo do OZ Design

**Onde:** Claude Code na nuvem.

## O que foi feito
- Procurados motores para o OZ Design: o ArtCraft tem **VectorCraft** (Illustrator), **DesignCraft** (InDesign), **DeckCraft** (PowerPoint, repositório `slidecraft`) e **FigCraft** (Figma), todos MIT/Apache e na mesma base do OZ Vídeo. Também existe o PhotoCraft (para o OZ Photo, depois).
- Conferido que o DeckCraft abre e salva `.pptx` com animações e transições (condição do dono para manter a parte de PowerPoint).
- Dono decidiu: público amplo; cria-se no Vetor; outras abas recebem as peças como Smart Object; PowerPoint dentro da aba de InDesign; Figma recebe o visual do Vetor; um arquivo só; formatos EPS, PDF, SVG, PNG, JPG, `.ai`, `.pptx`, `.idml`, `.fig`.
- Escrito `docs/plano-design.md` com abas, Smart Objects, formatos, motores e fases (0 a 4).

## Bugs
Nenhum.

## Próximo passo
Fase 0 (teste de junção). Dúvidas abertas no fim do plano.

## Respostas do dono (mesmo dia)
- Abas com nomes provisórios; Vetor primeiro.
- No lugar de modelos prontos: desdobrar a peça-chave em vários formatos e variações seguindo o Guia da marca (entrou no plano, Fase 2).
- `.ozdesign` abre no OZ Vídeo como `.ai` no After (Fase 5).
- Dono tem arquivos reais de todos os formatos: lista em `docs/testes/arquivos-design.md`.
- Guia da marca: no app e pelo PDF. Desdobramento em Páginas e no Vetor.

## Fase 0 — teste de junção (mesmo dia, "pode seguir")
- Crate `oz-design-ponte` com os quatro motores presos a um commit. Único conflito: krilla/hayro em três commits do craft-libs; resolvido usando o mais novo (`ca50d63`), que o OZ Vídeo já usava. Testes do `oz-ponte` (56) continuam passando.
- Peça do Vetor como Smart Object: Páginas (SVG vinculado + `links.update`), Apresentação (EMF; o DeckCraft não desenha SVG e recusa EMF no inserir, então a ponte troca a mídia no modelo), Telas (vetor editável, trocado pela ponte).
- 4 testes: aparece nas três abas, atualiza nas três, exporta PDF/`.pptx`/PNG, continua vetor. Comando `oz-design-juncao` com tempos: 0,8 s no total, 110 MB.
- Problemas no caminho (não viraram bug nosso; são lacunas dos motores): DeckCraft desenhava um "X" no lugar do SVG; `insert.picture` recusa EMF.
- Roteiro manual: `docs/testes/roteiro-design-fase-0.md`.
