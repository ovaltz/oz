# Estudo: Mister Horse / Animation Composer (14/11/2026)

Referência para os presets editáveis do OZ Vídeo. Só a **lógica** serve; conteúdo, presets e marca deles não.
O aescripts e a central de ajuda da Mister Horse bloquearam a leitura automática: o que não deu para confirmar está marcado.

## Modelo de negócio
Hoje é **uma assinatura que libera tudo**, com plano grátis; os pacotes avulsos foram descontinuados e as licenças antigas seguem valendo ([preços](https://misterhorse.com/pricing)).

| Plano | Preço | O que tem |
|---|---|---|
| Grátis | US$ 0 | Plugin + 1.000+ itens + 4 ferramentas; uso comercial; biblioteca própria até 500 itens |
| Mensal | US$ 19,90 | 6.000+ itens + 4 ferramentas; biblioteca própria ilimitada |
| Anual | US$ 198 (16,50/mês) | Igual ao mensal |
| Equipe | US$ 19,90 por usuário ativo/mês | — |

## Catálogo
- After Effects: Motion Presets, Text Presets, Animation Presets, Filmmaker's Transitions. AE + Premiere: Essential Typography, Animated Fonts, 3D Titles, 2D Special Effects, Shape Elements, Scale Titles. Premiere: Text Presets, Transitions, Automatic Captions ([produtos](https://misterhorse.com/products)).
- **Motion Presets:** 1.892 itens = Effects (82) + 2D Transitions (792) + 3D Transitions (1.018) ([página](https://misterhorse.com/products/motion-presets/43)).
- **Text Presets** (antigo, entrou no Motion Presets): 570, organizados **pela propriedade animada**: Posição (40), Posição+Rotação (146), Posição+Rotação+Escala (120), Posição+Escala (40), Rotação (134), Rotação+Escala (90).
- A versão 4 (jul/2025) deu de graça transições, timers, listas, títulos e callouts, e criou um pacote de Social Media (curtir/inscrever) ([novidades](https://misterhorse.com/what-s-new/animation-composer-4-is-here)).
- Tipos de conteúdo: presets, títulos, transições, overlays, shape elements, fundos, texturas, ilustrações animadas, fontes animadas, efeitos sonoros.

## Organização no plugin
- Pastas com etiqueta de cor, filtro por cor e "modo foco" (mostra só uma pasta). Prévias em grade. Biblioteca própria (o usuário sobe os seus).
- **Não confirmado:** favoritos, busca por texto, tags, prévia ao passar o mouse.

## Como se aplica e edita
- Botões **IN** e **OUT** separados. "Transitions" = entrar/sair; "Effects" = duram o clipe inteiro (ex.: wiggle).
- Aba **Edit** com os controles próprios de cada preset, agrupados, com seletor de fonte; menu do preset (copiar, colar, remover); "Reveal" mostra onde está.
- Presets **não destrutivos**: convivem com os keyframes do usuário.
- Premiere: trocar só a entrada ou só a saída com "Replace" e desmarcar "Animation In/Out"; títulos entram como MOGRT (painel Essential Graphics, não confirmado).
- **Transition Shifter:** Shift (move entradas/saídas/marcadores), Stagger (escalona camadas em ordem crescente, decrescente ou aleatória), Align (alinha inícios e fins) ([página](https://misterhorse.com/transition-shifter)).
- Não confirmado: "Duration Control" com esse nome, "Smart presets", som sincronizado sozinho.

## Ferramentas grátis
Keyframe Wingman (easing em um clique), Keyframe Actions (copiar/colar easing e valores, espelhar, inverter, deslocar, clonar, randomizar, alinhar keyframes), Anchor Point Mover, Transition Shifter.

## O que reclamam
Login e licença que somem, instalador próprio obrigatório (Product Manager), ativação presa à conta, travamentos do After. Poucas avaliações públicas (G2: 3, positivas).

## Ideias para o OZ Vídeo (lógica)
1. Cada elemento com **três vagas**: entrada, saída e efeito contínuo.
2. **Preset como camada por cima** das propriedades: tirar o preset devolve a animação original.
3. Ações do preset: trocar mantendo a duração, copiar/colar entre elementos, remover, "onde está".
4. **Duração da entrada e da saída como alças no clipe**: esticar o clipe não deforma a animação.
5. **Escalonar** entradas de vários elementos (crescente, decrescente, aleatório) e alinhar inícios/fins: ótimo para texto palavra por palavra.
6. **Painel do preset gerado por um arquivo de definição** (parâmetros, grupos, tipos cor/fonte/número): criar preset editável sem programar tela.
7. Catálogo classificado por **tipo** (entrada/saída/efeito) e por **propriedade animada**; pastas com cor e modo foco.
8. Prévia em grade carregada sob demanda; biblioteca própria para salvar e importar.
9. Ferramentas de keyframe: easing em um clique, espelhar, inverter, randomizar, colar só o easing.
10. Sem login nem instalador à parte para usar o que já está no PC (offline-first, como a suíte).
