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

## Fase 1 — aba Vetor, primeira versão (mesmo dia, "pode seguir")
- Núcleo comum `oz-nucleo` (tema, ícones, roda) e app `oz-design` sobre o VectorCraft: as ferramentas são as do motor, a interface é nossa (identidade do protótipo do OZ Vídeo).
- Documento lido do motor por revisão; desenho numa thread própria; seleção desenhada por nós; arraste no painel = um passo do desfazer; `.ozdesign` em zip; exemplo (cartaz).
- 20 testes no app (11 de tela simulando mouse e teclado), 3 no núcleo. Prints conferidos numa tela virtual: topo, camadas, propriedades, caixa de seleção e pontos da Seleção direta.
- Corrigido antes de enviar (achado nos prints, sem virar bug registrado porque nunca saiu): o menu empurrava o nome do documento e o Exportar para fora; "sem cor" aparecia como "NONE".
- Para o dono: `docs/testes/roteiro-design-fase-1.md`.

## Fase 1 — continuação ("pode seguir criando")
- Painel de texto (fonte com busca, estilo, tamanho, espaçamento, alinhamento), gradiente (Cor | Gradiente), alinhar/distribuir, Combinar formas (Pathfinder), janela de tamanho ao clicar com uma forma, réguas e guias, várias pranchetas (lista e ferramenta Prancheta).
- Achados nos prints e corrigidos antes de enviar: linha do Preenchimento encavalada (virou Cor | Gradiente embaixo); guias não apareciam (o VectorCraft desenha na interface dele; passamos a desenhar no visor); ferramenta Prancheta mostrava as alças na prancheta errada e o nome duplicado.
- 28 testes no app, 3 no núcleo.
- Fundo da mesa branco e editável (pedido do dono com print do Illustrator).

## Fechando a parte do Illustrator ("tenta finalizar ela")
- Colocar imagem, janela Exportar, máscara de recorte, mesclagem, contorno completo, amostras, conta-gotas, efeitos ao vivo (catálogo inteiro), 17 grupos de ferramentas com atalhos do Illustrator, símbolos com edição por dois cliques.
- BUG-0006 (painel alargava e o desenho pulava no meio do arraste): achado por teste, corrigido; a primeira tentativa (posição ao soltar) não era a causa e ficou anotada.
- Testes de tela passaram a simular o relógio em 1/60 s (o padrão de 0,25 s do simulador tornava impossível um duplo clique).
- 43 testes no app. Aba Vetor ~90%; OZ Design ~27%.
- Publicação: instalador e ícone; setup 0.1.0 gerado e testado no Wine; caminho gráfico de reserva (DX12 → Vulkan → OpenGL); release no oz-suite fica para o dono (sessão não pode criar releases).
