# Revisão do motion designer — antes da 0.1.16 (15/11/2026)

Testado no build de debug (`--exemplo` e `--exemplo --abrir-motion --abrir-camada`), janela 1440×900, prints só da janela. Escopo: o que entrou desde o 56c7f35. Nenhum código foi alterado.

## 1. O que está bom
- **Timeline do motion com cara de After**: setinha da camada abre Transformar/Camada, valores ao lado do nome, Mesclagem e Pai na própria linha. Quem vem do After se acha na hora.
- **Lado esquerdo em categorias com ícone** (Mídia, Camadas, Texto, Presets, Looks, Transições, Legendas): leitura rápida, igual ao CapCut.
- **Aparência · Efeitos · Global** separa bem "o que é a camada" de "o que vai por cima de tudo".
- **Entradas prontas** (Subir, Escala, Deslizar, Aparecer, Revelar, Glitch) com ícone: atalho certo para quem só quer animar rápido.
- **Palavras do texto como botões** (Texto inteiro / Built / with / EffectCraft): ótimo caminho para animar por palavra.
- **Miniaturas na timeline** e **botões de olho/mudo/cadeado** nas trilhas: a timeline principal ficou legível.
- **Fade de áudio no próprio clipe** (sem mexer no vizinho), copiar/colar efeitos e cor, cor automática, Ctrl+B: fluxo de editor profissional.
- **Script universal** num passo só do Ctrl+Z e **pasta do projeto** com cópia da mídia: segurança de projeto que o Premiere não dá de graça.

## 2. Problemas, do mais grave ao mais leve

1. **Visor pequeno demais (grave).** Nos dois modos, a prévia ocupa uma faixa de ~300×150 px no meio da coluna da direita, com muito espaço vazio em cima e embaixo. Para motion é o painel mais importante. *Sugestão:* o espaço de trabalho padrão "Motion" deveria dar ao visor a maior área (como o After: visor no centro, propriedades na lateral); e o visor deve preencher a altura do painel dele.
2. **Controles do visor cortados à direita (grave, visual).** Na barra de tempo do visor (embaixo à direita) o último item sai da janela ("00:00:26:18" e um ícone cortado). Também acontece na faixa "16:9 · principal / +9:16 / +1:1". *Sugestão:* quebrar em 2 linhas como já foi feito no visor estreito, ou esconder itens menos usados num "…".
3. **Sem editor de curvas / easing visível (grave para motion).** Os keyframes são losangos iguais; não dá para ver nem mudar a curva (linear, ease, bezier) direto na timeline. *Sugestão:* ícone do keyframe muda conforme a curva (losango = linear, ampulheta = easy ease, como o After), F9 = Easy Ease, e um editor de velocidade/valor simples ao clicar duas vezes no keyframe.
4. **Keyframes do texto aparecem na linha da camada e na Opacidade, mas Posição/Escala/Rotação não mostram cronômetro ligado.** Fica difícil saber o que está animado. *Sugestão:* tecla U (mostrar só propriedades animadas) e cronômetro aceso/apagado como no After.
5. **Timeline estreita ainda sobrepõe a barra de cima** (já anotado como pendente). Com o visor maior isso vai aparecer mais. Resolver junto com o item 1.
6. **Painel de propriedades vazio no modo normal mostra só "Selecione um clipe."** Ocupa meia tela sem uso. *Sugestão:* sem seleção, mostrar as configurações do projeto (formato, FPS, cor de fundo) ou dicas de atalho.
7. **Nome dos clipes de vídeo só aparece ao parar o mouse.** Bom para limpeza, mas o motion "Tarja.ozmo…" e áudios continuam com nome cortado; falta consistência. *Sugestão:* uma opção "Mostrar nomes" no menu da timeline.
8. **Camada > 3D / Desf. / Ajuste / Guia** como botões soltos: as abreviações ("Desf.") confundem. *Sugestão:* ícones com nome no hover, ou as chaves completas como no After (Desfoque de movimento).
9. **Painéis da esquerda ainda grandes e fixos** (pendente na lista do dono): separar Mídia/Presets/Cor em painéis próprios e salvar espaço de trabalho do usuário.

## 3. Ferramentas que faltam para um motion designer
- Editor de curvas (gráfico de velocidade e de valor) e easing por keyframe.
- Máscaras com pena e trilha fosca (track matte) — já anotado como pendente.
- Animador de texto por caractere/palavra com intervalo (range selector) e deslocamento (stagger).
- Trim paths / traçado animado em formas, e repetidor.
- Expressões simples ou "Wiggle" pronto (tremor), e "loop" de keyframes.
- Motion blur por camada com ângulo do obturador.
- Pré-composição (agrupar camadas num motion dentro do motion).
- Atalhos do After: P/S/R/T/U, J/K (keyframe anterior/próximo), Alt+[ e Alt+] (cortar camada no cursor).
- "Salvar como look" (cor) e "Salvar como preset" a partir de uma camada animada.

## 4. Prioridades antes de publicar a 0.1.16 (máx. 5)
1. Visor ocupando a área principal no espaço "Motion" e preenchendo a altura do painel.
2. Barra de controles do visor sem cortar à direita (quebra em 2 linhas).
3. Barra de cima da timeline estreita em 2 linhas (mesma correção do visor).
4. Ícone de keyframe diferente para easy ease + F9, mesmo sem editor de curvas ainda.
5. Painel de propriedades sem seleção mostrando as configurações do projeto em vez de vazio.
