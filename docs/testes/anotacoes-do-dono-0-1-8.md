# Anotações do dono testando a 0.1.8

Lista do que o dono for falando enquanto testa. Itens marcados [x] foram feitos em 14/11 (falta conferir no app real).

## Texto
- [x] **Opções de estilo do texto** que faltam: TUDO EM MAIÚSCULAS (sem reescrever o texto, como o "All Caps" do After/Illustrator), versalete, sublinhado, tachado, itálico (quando a fonte não tiver itálico, inclinar), sobrescrito/subscrito. Valer para o texto inteiro e por palavra. **Feito:** linha de ícones (TT, Tt, T sublinhado, T tachado, T itálico, T¹, T₁) no cartão TEXTO e no cartão da palavra; sublinhado/tachado são uma camada fina amarrada ao texto (o motor não desenha).

## Timeline
- [x] **Barra de rolagem vertical nas camadas/linhas** da timeline (principal e do motion) quando não cabem.
- [x] **Marcador ("pin") de anotação** na barra de ferramentas da timeline: marcar um instante com um texto/nota (como os marcadores com comentário do After/Premiere), com cor, lista e navegação. Hoje o botão de marcador existe, mas sem nota.
- [x] A régua mostra tempos negativos (−30f…−5f) antes do começo do motion: rever (print do dono).

## Painéis e UI
- [x] **Revisar a UI do painel Configurações do projeto** (proporção, resolução, tamanho, FPS): visual ainda cru, botões soltos (print do dono).
- [x] **Opções de efeito em ícones** (ex.: "Entrada pronta": Subir, Escala, Deslizar, Aparecer, Revelar, Glitch como botões com ícone/desenho do movimento, não só texto). **Feito:** entradas prontas, efeitos e ordem do "animar por parte" e modos de máscara em grade de ícones desenhados.
- [x] **Legendas automáticas: a prévia ao passar o mouse fica escondida** pelo tamanho do cartão (a animação corta: ver cartão "Pop"). Prévia maior/fora do cartão.

## Motion — conferir o que pode estar quebrado
- [x] **Máscara em "Desenhar"**: o dono não sabe se funciona direito. Testar à mão e corrigir. **Estava errado:** a máscara caía deslocada em texto animado (BUG-0015), corrigido.
- [x] **Modo de mesclagem da camada** parece não funcionar. **Causa:** o motion se mistura só por dentro; agora o clipe recebe o modo para misturar com o vídeo (BUG-0012).
- [x] **Pai e Recortar por outro elemento** parecem não funcionar. **Causas:** nulo não clicável no visor e arraste do filho fora do espaço do pai (BUG-0013); o molde do recorte não era escondido (BUG-0014). Corrigidos.

## Perguntas do dono
- Transições: onde estão e o que temos? (respondido na conversa: cartão TRANSIÇÃO do clipe, 7 tipos; falta galeria/arrastar entre clipes) **→ VIROU FUNCIONALIDADE:** aba "Transições" (painel da esquerda e botão no trilho) com 15 tipos e prévia animada ao passar o mouse; arrastar para o corte aplica centrada no corte (com destaque), dois cliques aplicam no corte mais perto do cursor; bloquinho na timeline clicável (tipo/duração no inspetor) e Delete tira.
- Ajustes de cor, LUT e color grading: o que temos? (respondido na conversa: cartão COR do clipe + 8 visuais prontos + pack OZ Looks; LUT só como efeito dentro do motion) **→ VIROU FUNCIONALIDADE:** COR do clipe com Look pronto, Básico (10 controles), Rodas de cor (sombras/meios-tons/realces + luminância), Curvas (RGB/R/G/B com pontos), HSL por faixa de cor (8 cores), LUT .cube (carregar, intensidade, lista de %APPDATA%/oz-video/luts) e Antes/depois (segurar). Conta-gotas no visor ficou para depois.

## Cores
- [x] **HEXA em todo seletor de cor**: campo "Hex" para digitar (#RRGGBB, RRGGBB, #RGB e #RRGGBBAA onde há transparência); Enter aplica e vira um passo do Ctrl+Z.
- [x] **Copiar e colar a cor**: botões pequenos com ícone e Ctrl+C / Ctrl+V com o seletor aberto; colar acha o hex no texto da área de transferência.
- [x] **Conta-gotas**: botão no seletor (e no HSL do painel COR, para escolher a faixa); o próximo clique no visor pega a cor do pixel do quadro mostrado, com lupa seguindo o cursor; Esc cancela.
