# OZ Vídeo — Plano

> Versão de 2026-10-20. O documento editável e o protótipo estão em `docs/referencias.md`.
> Mudou uma decisão? Atualize aqui e registre em `docs/decisoes.md`.

## Visão

O OZ Vídeo é um editor de vídeo livre para Windows que mistura a liberdade do After Effects com a agilidade do CapCut. É o primeiro app do **OZ Suite Studio**, ao lado do OZ Design e do OZ Photo.

- **Para quem:** criadores e streamers que chegam com o corte pronto (highlights do OZ Live, cortes do OZ Clips) e quem edita vídeos longos com motion.
- **O que o usuário faz:** legenda, efeitos, tratamento de cor, música, vinheta, corte refinado, animação de logo e motions.
- **Diferencial:** presets prontos, como CapCut e Animation Composer, que nunca ficam travados. Tudo é editável.
- **Plataforma:** só Windows.

## Princípio de interação: o feeling do Illustrator

Todos os apps do OZ Suite Studio seguem a edição por objeto do Illustrator: clicar seleciona, as alças aparecem na hora, cada elemento tem seu lugar na ordem.

- **Canvas (preview):** legenda, texto, logo, imagem e vídeo são objetos. Clique, arraste, redimensione e gire direto na tela.
- **Timeline:** o objeto selecionado no canvas fica destacado na timeline e vice-versa.
- **Camadas:** cada objeto em sua linha, de cima para baixo, com grupos.
- **Propriedades:** um painel só com o que importa para o objeto selecionado.

A lógica é do Illustrator; a aparência é do OZ. Copiar layout, ícones e aparência da Adobe traz risco jurídico; copiar a lógica de interação, não.

### Roda de ferramentas

- Segura um atalho, a roda abre em volta do cursor, aponta e solta.
- **Sempre 8 posições** (4 direções + 4 diagonais), cada ferramenta numa posição fixa para criar memória muscular. O usuário escolhe o que vai em cada uma.
- **Contextual:** muda conforme o app e o objeto selecionado (legenda: estilos e animação; clipe: corte, velocidade, cor; keyframe: curvas de animação).
- **Curvas na roda:** com keyframes selecionados, mostra 8 curvas (Linear, Ease in, Ease out, Ease in-out, Overshoot, Bounce, Elastic, Hold), cada uma com o desenho da curva.
- Pode ser aberta por uma tecla física do OZ Keys.
- Se um contexto precisar de mais de 8 ferramentas, uma posição abre uma segunda roda.

### Identidade visual

- Interface **monocromática**: fundo preto, painéis cinza escuro, branco como destaque (seleção, botão principal, ferramenta ativa). Em app de vídeo e foto isso também é técnico: interface colorida altera a percepção de cor.
- Mais próximo da loja do OZ Suite do que dos apps de live (que são coloridos).
- Do OZ: cantos arredondados, botões em pílula, ícones finos, rótulos pequenos em monoespaçada maiúscula.
- Fonte larga só nas telas de entrada (novo projeto, loja de packs).
- **Cor só nos clipes da timeline**, por tipo (vídeo, áudio, legenda, motion, música), trocável pelo usuário. Fora isso, cor só para status (erro, aviso, gravando).

## Base técnica

Os motores do **FilmCraft** e do **EffectCraft** (ArtCraft, Rust, MIT/Apache-2.0) entram como bibliotecas. A interface do OZ Vídeo é construída do zero. Os dois somam cerca de 800 mil linhas e separam o motor da interface.

| Peça | Vem de | Uso no OZ Vídeo |
| --- | --- | --- |
| Timeline e operações de corte | FilmCraft | Base da edição |
| Codecs e exportação | FilmCraft + EffectCraft | H.264, HEVC, AV1, ProRes, sem FFmpeg |
| Transcrição (Whisper local) | FilmCraft | Legenda automática por palavra |
| Legendas e burn-in | FilmCraft | SRT e outros formatos |
| Edição por texto | FilmCraft | Apagar frase corta a timeline |
| Medidores de loudness | FilmCraft | Base da análise de áudio |
| Keyframes, easing, expressões, Graph Editor | EffectCraft | Motion e presets |
| 306 efeitos, texto animado, shape layers, máscaras, 3D | EffectCraft | Motion completo |
| Rastreamento de rosto e Roto Brush | EffectCraft | Crop automático 9:16 |

**É nosso:** a interface, a junção dos dois motores num app só, o auto-reframe, os presets editáveis, a análise de qualidade, o formato duplo, o pacote para o After e a integração com OZ Live e OZ Clips.

## Funcionalidades

### Edição
Timeline com trilhas de vídeo, áudio, texto e legenda, corte refinado, velocidade e tratamento de cor.

### Como o motion é editado
- **Clipe de motion** (precomp) na timeline principal. Presets de legenda, títulos e vinhetas também são clipes de motion.
- **Painel de propriedades:** cada propriedade do elemento selecionado tem uma mini timeline com seus keyframes. Animar um elemento sozinho se resolve aqui.
- **Timeline de motion separada:** para animar vários elementos juntos, quadro a quadro, uma linha por elemento.
- **Preview único** para vídeo e motion, com a opção "vídeo completo" ou "só motion".
- **Play sempre manual.** Ao editar um clipe de motion, o buffer de render é só do trecho desse clipe.
- **Clipe reutilizável:** o mesmo clipe usado em vários pontos atualiza junto (como símbolo do Illustrator), com opção de desvincular.
- Ferramentas base do After disponíveis: quadro a quadro, camada a camada, parenting, nulls, precomps, máscaras animáveis com modos, track matte, blend modes, motion blur, animadores de texto, shape layers.

### Presets editáveis em dois níveis
Legendas animadas, títulos, vinhetas, transições e animação de logo.
- **Nível rápido:** só os controles principais (fonte, cores, tamanho, cor do destaque, posição).
- **Nível motion:** camadas e keyframes de verdade. Nada fica travado.

### Legenda automática
Transcrição local com Whisper, palavra por palavra, pronta para os presets animados.

### Áudio
Música com abaixamento automático na fala, normalização de volume, medidores de loudness.

### Análise de qualidade
Nota por categoria, sem nota de viralidade:
- **Áudio:** picos estourados, volume fora do padrão, música brigando com a voz, saltos de volume.
- **Falas vazias:** silêncios, respirações, começo lento, vícios de linguagem.
- **Ritmo:** tempo sem mudança na tela, demora até a primeira fala ou ação.
- **Legendas:** fala sem legenda, legenda rápida demais, legenda em cima do rosto.

O usuário escolhe o destino (Shorts/Reels/TikTok ou vídeo longo) e a régua muda. Cada problema tem botão de correção. Tudo roda no PC.

### Formato duplo
- Um projeto, vários formatos (16:9 principal, 9:16, 1:1, +).
- O 9:16 aparece como janela sobre o 16:9, com a área de fora escurecida, oculta ou visível.
- Avisos automáticos (ex.: webcam fora do 9:16, legenda passando da largura) com botão de ajuste.
- **Conteúdo compartilhado, ajustes por formato:** posição e tamanho são de cada formato; texto e cor valem para todos.

### Crop automático 9:16
Rastreia o rosto de quem fala e move a janela 9:16, com ajuste manual por cima.

### Pacote para o After Effects
Não salva em .aep (formato fechado). Exporta um pacote:
- projeto OZ;
- assets com caminhos relativos;
- fontes livres incluídas, comerciais só listadas;
- script `.jsx` que recria a composição no After (camadas, keyframes, curvas, máscaras, textos, precomps);
- cada precomp separada: script editável + render ProRes 4444 com transparência;
- relatório de compatibilidade (o que não tem equivalente e como foi resolvido).

## Packs e monetização
- **Lançamento só com packs gratuitos** (decidido em 2026-10-20). Os packs são criados **dentro do OZ Vídeo**, então a ferramenta precisa funcionar primeiro.
- **Grátis:** o app inteiro, a análise e os packs de lançamento.
- **Depois (em debate, não decidido):** packs pagos de legendas, títulos, vinhetas, transições e logos numa loja dentro do app, possivelmente incluídos numa assinatura única da suíte (OZ Suite Pro). Ideias registradas em `docs/decisoes.md`.
- Presets criados do zero pela OZ.

## Fases

1. **Base do editor:** timeline, player, importar e exportar, interface própria. Teste inicial da junção timeline + motion (maior risco).
2. **Legendas:** Whisper palavra por palavra, primeiros presets no nível rápido.
3. **Motion:** clipe de motion, timeline de motion, nível motion dos presets.
4. **Acabamento e análise:** música, cor, vinhetas, logo, análise de qualidade.
5. **Crop 9:16 e packs:** rastreamento de rosto, formato duplo completo, packs gratuitos de lançamento.

Estimativa: fases 1–2 em 4 a 8 semanas de trabalho ativo; fases 1–5 em 3 a 6 meses. Refazer depois do teste da Fase 1.

## Riscos
- Junção dos dois motores (testar primeiro).
- Código jovem do ArtCraft: alpha, muitos bugs abertos; testar cada peça com vídeos reais.
- Atualizações do ArtCraft mudam todo dia: definir de quanto em quanto tempo puxar.
- Vícios de linguagem: o Whisper pode não transcrever os "ééé".
- Desempenho: definir configuração mínima.
- Patentes de codec: a licença MIT/Apache cobre o código, não as patentes de H.264 e HEVC. Na Fase 1, avaliar exportar por encoder do Windows (Media Foundation) ou da placa de vídeo (NVENC/AMF), que já vêm licenciados. AV1 não tem esse problema.
