# OZ Design — Plano

> Versão de 2026-10-23 (primeira). Decisões em `docs/decisoes.md` (23/10).
> Mudou uma decisão? Atualize aqui e registre em `docs/decisoes.md`.

## Visão

O OZ Design é o app de design do **OZ Suite Studio**: junta o que o Illustrator, o InDesign,
o PowerPoint e o Figma têm de melhor num app só, para Windows.

- **Para quem:** todo tipo de trabalho com o mesmo peso (peças para redes e lives, logo e
  identidade, ilustração, livro e revista, apresentação, telas de app e site).
- **A ideia central:** **cria-se no Vetor**. As outras abas recebem o que foi criado lá e
  fazem o que cada programa faz de melhor. Quem diagrama um livro não fica desenhando dentro
  da diagramação; quem monta telas não fica ilustrando dentro do protótipo.
- Segue o **feeling do Illustrator** e a identidade monocromática do OZ (`docs/plano.md`).

## As abas

Um arquivo **`.ozdesign`** guarda tudo. No topo, abas (nomes provisórios):

| Aba | Faz o que o ... faz de melhor | Motor (ArtCraft) |
| --- | --- | --- |
| **Vetor** | Illustrator: caneta, formas, Pathfinder, cores, gradientes, texto artístico, efeitos, pranchetas | VectorCraft |
| **Páginas** | InDesign: páginas e spreads, páginas-mestre, texto corrido entre caixas, estilos de parágrafo, tabelas, sumário, exportar PDF para gráfica | DesignCraft |
| **Páginas › Apresentação** | PowerPoint: a mesma aba, num documento do tipo apresentação: slides, entrada, saída, transição, animação simples de texto, apresentar em tela cheia, `.pptx` | DeckCraft |
| **Telas** | Figma: frames, auto layout, componentes e variantes, estilos e variáveis, protótipo clicável, entrega para programador | FigCraft |

### Smart Objects: a ponte entre as abas

- Tudo que é criado no Vetor (uma prancheta, um grupo, um logo) pode ser **colocado** em
  Páginas, Apresentação ou Telas como **Smart Object**: um objeto vinculado, não uma cópia.
- **Editou no Vetor, atualiza em todo lugar** (como símbolo do Illustrator e o "motion usado
  N×" do OZ Vídeo). Dois cliques no Smart Object abrem a peça no Vetor. Opção de desvincular.
- **Para não pesar:** nas outras abas o Smart Object aparece como uma imagem pronta, feita
  fora da thread da tela e refeita só quando a peça muda ou o zoom pede mais resolução. Na
  exportação (PDF, SVG, `.pptx`) ele volta a ser vetor de verdade.
- Imagens e vetores de fora (PNG, JPG, SVG, PDF, `.ai`, EPS) também entram como Smart
  Object vinculado ao arquivo, com aviso quando o arquivo muda ou some.

## Desdobramento pela marca (no lugar de modelos prontos)

Em vez de uma loja de templates, o OZ Design **desdobra a peça-chave**:

1. A pessoa cadastra antes o **Guia da marca** (brandbook): cores, fontes, logos e suas
   versões, margens e área de respiro, tamanhos mínimos, o que pode e o que não pode.
   **Dois jeitos:** preencher no próprio app, ou importar o PDF do brandbook (o Claude lê e
   monta o Guia, e a pessoa confere e ajusta no app).
2. Cria a **peça-chave** no Vetor (ex.: o anúncio principal de uma campanha).
3. Em Páginas, pede os formatos que quer (post 1:1, story 9:16, banner, outdoor, capa de
   vídeo, A4...). O app **desdobra sozinho**: reposiciona e redimensiona cada elemento seguindo
   o Guia (o logo nunca fica menor que o mínimo, o texto respeita a margem, a cor certa no
   fundo certo) e cria **variações** dentro do que o Guia permite.
4. Cada formato desdobrado continua ligado à peça-chave (Smart Object): mudar o texto ou a
   foto na peça-chave atualiza todos; ajustes feitos num formato ficam só nele.
5. O desdobramento funciona **em Páginas e também direto no Vetor** (ex.: um post vira story
   e banner sem passar pela diagramação).
6. O app avisa quando um formato quebra uma regra do Guia (como o aviso de corte do formato
   duplo do OZ Vídeo).

É a mesma ideia do formato duplo do OZ Vídeo, levada para o design. A IA (Claude) também
sugere variações; a regra do Guia sempre manda.

## Ponte com o OZ Vídeo

Um arquivo `.ozdesign` abre no OZ Vídeo como um `.ai` abre no After Effects: cada prancheta
vira um motion e cada camada vira uma camada do motion, pronta para animar. Editou no OZ
Design, o OZ Vídeo atualiza (vinculado).

## Arquivos de outros programas

| Formato | Abrir | Salvar/exportar | Quem faz |
| --- | --- | --- | --- |
| PDF | sim | sim (inclusive para gráfica) | os quatro motores |
| SVG, PNG, JPG | sim | sim | os quatro motores |
| EPS | sim | sim | VectorCraft |
| `.ai` (Illustrator) | sim (os salvos com compatibilidade PDF e os antigos v7) | sim (compatível com PDF) | VectorCraft |
| `.idml` (InDesign) | sim | sim | DesignCraft |
| `.pptx` (PowerPoint) | sim | sim, com animações e transições | DeckCraft |
| `.fig` (Figma) | sim, ainda não testado em arquivos reais | não (o Figma não aceita arquivo de fora) | FigCraft |

Riscos: os motores estão em pré-alfa (DesignCraft) e alfa (os outros três). `.pptx` e `.fig`
precisam ser testados com arquivos reais do dono antes de prometer.

## Base técnica

Os quatro motores são do ArtCraft (Rust, licença MIT OU Apache-2.0), feitos pela mesma equipe
do FilmCraft/EffectCraft e com a mesma base do OZ Vídeo (Rust 1.95, egui 0.36, renderização
`vello_cpu` multithread). Cada um separa motor e interface e tem todos os comandos acessíveis
por código (bom para testes por linha de comando e para a IA montar peças).

| Motor | Repositório | Estágio (23/10) | Tamanho |
| --- | --- | --- | --- |
| VectorCraft | storytold/vectorcraft | alfa | ~350 mil linhas |
| DesignCraft | storytold/designcraft | pré-alfa (alfa em poucas horas de trabalho deles) | ~250 mil |
| DeckCraft | storytold/slidecraft | alfa | ~200 mil |
| FigCraft | storytold/figcraft | alfa | ~240 mil |

Como fica no código (proposta técnica, registrada em decisões):

- **Um arquivo só**, uma **biblioteca de peças** compartilhada (as peças do Vetor) e, dentro,
  o conteúdo de cada aba no modelo do seu motor. Os motores ficam como bibliotecas presas a um
  commit, igual ao OZ Vídeo; a interface é nossa, do zero.
- A ponte (`oz-design-ponte`, como o `oz-ponte` do Vídeo) transforma uma peça do Vetor em
  objeto de cada motor: imagem em cache para a tela e vetor para exportar.
- O **núcleo comum** do Studio (canvas, camadas, texto, cores, exportação) nasce aqui e o
  OZ Vídeo passa a usar aos poucos.

## Fases

**Fase 0 — Teste de junção: PASSOU (23/10).** Detalhes em `docs/arquitetura-design.md`; roteiro
manual em `docs/testes/roteiro-design-fase-0.md`. O plano era (como foi no OZ Vídeo): os quatro motores compilam juntos no
mesmo programa; uma peça desenhada no Vetor entra como Smart Object numa página, num slide e
numa tela; mudar a peça atualiza os três; exportar PDF, `.pptx` e PNG. Medir tempo de abrir,
memória e o custo do cache. Se dois motores brigarem por versão de biblioteca, resolver aqui.

**Fase 1 — Vetor (~90% em 23/10; roteiro em `docs/testes/roteiro-design-fase-1.md`):** interface OZ da aba Vetor (ferramentas, camadas, propriedades, roda de
ferramentas, pranchetas), abrir/salvar `.ozdesign`, SVG/PDF/PNG/JPG/EPS/`.ai`.

> **Decisão do dono (23/10):** as Fases 2 a 5 ficam pausadas até a aba Vetor e o app (painéis e tudo o que falta) estarem prontos e polidos.

**Fase 2 — Páginas e Smart Objects:** publicação (livro, revista), colocar peças do Vetor e
imagens, texto corrido, PDF para gráfica, `.idml`. **Guia da marca** (no app e pelo PDF)
e **desdobramento** da peça-chave em formatos e variações, em Páginas e no Vetor.

**Fase 3 — Apresentação:** tipo apresentação dentro de Páginas, animações e transições,
apresentar, `.pptx`.

**Fase 4 — Telas:** frames, auto layout, componentes, protótipo, `.fig`.

**Fase 5 — Ponte com o OZ Vídeo:** `.ozdesign` aberto no OZ Vídeo com as camadas separadas.

Cada fase tem testes automáticos por linha de comando e roteiro manual em `docs/testes/`.

## Em aberto (para o dono)

- Nomes das abas: ficam os provisórios (Vetor, Páginas, Telas); ajustamos depois.
