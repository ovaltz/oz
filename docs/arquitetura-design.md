# Arquitetura do OZ Design

> Como as peças se encaixam. Atualizar quando a estrutura mudar. Plano em `docs/plano-design.md`.

## Crates

| Crate | O que faz | Depende de |
| --- | --- | --- |
| `oz-nucleo` | Núcleo comum do Studio: tema (cores, fontes, estilo), ícones de ferramenta, roda de ferramentas. O OZ Design usa; o OZ Vídeo ainda tem as cópias dele. | egui |
| `oz-design` | O app (janela própria, egui). Documento, arquivo `.ozdesign`, visor, painéis, exemplo. | `oz-nucleo`, VectorCraft (engine, render, tools, geom, doc) |
| `oz-design-ponte` | Um documento com as quatro abas e os Smart Objects entre elas. Binário `oz-design-juncao` (teste de junção por linha de comando). | VectorCraft, DesignCraft, DeckCraft e FigCraft (`*-engine`), `deckcraft-model`, `designcraft-render` |

Os motores entram como dependências Git presas a um commit (`Cargo.toml` da raiz; versões em `docs/decisoes.md`).
Os quatro usam Rust 1.95, egui 0.36 e `vello_cpu`, como o resto do Studio.

## O app (Fase 1, aba Vetor)

- **Documento** (`oz-design/src/documento.rs`): a `Session` do VectorCraft. Toda mudança é um comando
  (`Session::execute`), que entra no desfazer. Camadas e seleção vêm de `document.inspect`, relidas só
  quando a revisão do documento muda.
- **Ferramentas:** são as do VectorCraft (`Session::select_tool`, `pointer`, `tool_key`, `tool_text`,
  `overlays`, `cursor`). O app só traduz o mouse para coordenadas do documento e desenha o que o motor
  devolve. A Mão (H, Espaço, botão do meio) é nossa.
- **Seleção no visor** (`visor::desenhar_selecao`): o VectorCraft desenha isso na interface dele, não
  no motor; fizemos a nossa versão (contorno na cor da camada, pontos, alças das curvas na Seleção
  direta, caixa com 8 alças pela `Session::transform_box`).
- **Desenho do documento** (`visor::Desenhista`): numa thread própria (`vectorcraft_render::Renderer`,
  que já divide o trabalho em várias threads). A tela mostra o último quadro pronto encaixado na vista
  atual; só o pedido mais novo é desenhado. A tela nunca espera o desenho.
- **Passo único do desfazer** para arrastes no painel (números, cor, opacidade):
  `edit.undoGroup.begin` no primeiro valor, `edit.undoGroup.end` quando o botão do mouse solta.
- **Arquivo `.ozdesign`** (`arquivo.rs`): zip com `ozdesign.json` (`{"ozDesign": 1, "abas": {"vetor":
  "vetor.vectorcraft"}}`) e o documento no formato nativo do VectorCraft. Grava num arquivo ao lado e
  troca no fim. Versão maior que a do app não abre (avisa para atualizar).
- **Testes:** 20 no app (unidade e tela com egui_kittest) e 3 no núcleo. Para ver a janela na nuvem: Xvfb + Mesa
  (lavapipe), `xvfb-run oz-design --exemplo` e `import -window root`.

## Bibliotecas de PDF compartilhadas

Os motores prendem a `krilla` e o `hayro` (pacote craft-libs do ArtCraft) em commits diferentes: `c348732`
(DeckCraft), `89dcbb3` (DesignCraft) e `ca50d63` (VectorCraft e EffectCraft). O `[patch.crates-io]` da raiz
põe todos no `ca50d63`, que é o mais novo e contém os outros dois. Efeito no OZ Vídeo: a `hayro-jbig2` (imagens
JBIG2 dentro de PDF, usada pelo `effectcraft-pdf`) passou da versão do crates.io para a do craft-libs, mesma
versão 0.3.0; `effectcraft-pdf` compila e os 56 testes do `oz-ponte` passam.

A troca de `winit` que o DesignCraft faz (na interface dele) não foi copiada: não usamos a interface dos motores.

## Tudo por comando

Cada motor tem `Session::new()` e `Session::execute(id, params JSON) -> JSON`, o mesmo caminho dos botões e
menus deles. A ponte só usa isso, com duas exceções marcadas abaixo.

| Aba | Comandos usados |
| --- | --- |
| Vetor (VectorCraft) | `file.new {width, height}`, `shape.ellipse {x,y,width,height}`, `shape.star {cx,cy,radius1,radius2}`, `paint.setFill {color, ids}`, `document.export {format: svg/png/pdf/emf} → dataBase64` |
| Páginas (DesignCraft) | `file.new {pages}`, `file.place {path, x, y, width, link: true} → {id, asset}`, `links.update {asset}`, `links.list`, `file.exportPdf → base64` |
| Apresentação (DeckCraft) | `file.new {blank, size}`, `slide.new {layout: blank}`, `insert.picture {data, name, rect} → id`, `file.saveBytes {format: pptx} → data`, `file.export {path, format: png, slide}` |
| Telas (FigCraft) | `file.new`, `frame.create {x,y,width,height,name}`, `file.import {data, name, x, y} → id`, `node.reparent {ids, parent}`, `edit.delete {ids}`, `file.export {ids, format, scale} → data` |

## Smart Object (Fase 0)

A peça é o documento inteiro do Vetor. `Documento::atualizar` grava a peça de novo e troca em todo lugar onde foi
colocada, no mesmo lugar e tamanho:

- **Páginas:** a peça é um arquivo SVG vinculado (`<pasta>/peca.svg`), no painel de vínculos do DesignCraft.
  Atualizar = gravar o SVG e `links.update`. No PDF continua vetor (nenhuma imagem dentro).
- **Apresentação:** a peça vai em **EMF** (vetor que o PowerPoint lê bem), porque o DeckCraft ainda não desenha SVG
  (lacuna 4 do `docs/gaps.md` deles). O `insert.picture` dele recusa EMF, então a ponte insere a peça em PNG para
  criar a imagem no lugar e **troca a mídia por EMF direto no modelo** (`Session::edit` + `Presentation::add_media`;
  primeira exceção ao "tudo por comando"). O `.pptx` sai só com o EMF (`ppt/media/image1.emf`).
- **Telas:** o FigCraft importa SVG como camadas de vetor editáveis, sem vínculo. A ponte guarda onde colocou e,
  ao atualizar, apaga a versão velha e importa a nova no mesmo lugar, dentro do frame.

Para conferir pixels, as Páginas viram PNG a partir do próprio PDF (`designcraft_render::pdf_page_png`; segunda
exceção, só leitura).

## Medidas (23/10, nuvem Linux, 4 núcleos, build de desenvolvimento)

Abrir os quatro motores 2 ms · colocar a peça nas três abas ~20 ms · mudar e atualizar as três 1,5 ms · exportar
tudo (PDF, `.pptx`, 4 PNG) ~100 ms (o primeiro PNG do slide leva ~0,6 s: carrega as fontes) · total 0,8 s ·
memória de pico 110 MB. Falta medir no PC do dono (Windows, release).

## Espaço em disco

Compilar os quatro motores em modo de desenvolvimento ocupa ~13 GB em `target/` (quase tudo informação de
depuração); trocar o commit de um motor gera outra cópia. Se o disco apertar: apagar `target/` ou compilar com
`CARGO_PROFILE_DEV_DEBUG=line-tables-only` (menos informação de depuração, só nessa máquina).

## Limites conhecidos (para as próximas fases)

- O documento `.ozdesign` (salvar e abrir as quatro abas juntas) ainda não existe.
- A peça é o documento inteiro do Vetor; falta escolher uma prancheta ou um grupo como peça.
- Nas Telas a peça não fica vinculada no motor; quem lembra é a ponte (se a pessoa editar a peça dentro da tela,
  atualizar perde a edição). Vai precisar de decisão: travar a peça nas Telas, ou virar componente do FigCraft.
- Nas Páginas e na Apresentação não existe ainda a imagem em cache para a tela (hoje os motores redesenham o vetor
  a cada quadro, o que é rápido para peças simples).
