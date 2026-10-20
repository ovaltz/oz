# 2026-10-20 — Fase 1: junção dos motores e primeira interface

**Onde:** Claude Code no PC do dono (dono fora de casa, acompanhando pelo celular).

## O que foi feito
- Estudo do código: ponto de encaixe é o `MediaSource` do FilmCraft; os dois motores usam as mesmas versões de wgpu e egui e a mesma unidade de tempo.
- Crate `oz-ponte`: motion do EffectCraft como fonte de mídia do FilmCraft (`.ozmotion`), conversão de cor, conta de tempo da timeline de motion.
- Crate `oz-motor`: liga placa de vídeo, Media Foundation/NVENC e o abridor de motion.
- Teste de junção passou; vídeo de prova exportado.
- Medição de exportação: NVENC 3,5× mais rápido que o tempo real com vídeo real.
- Crate `oz-video`: primeira interface (timeline de edição, visor, timeline de motion como o dono pediu).

## Decisões
Em `docs/decisoes.md`, bloco "Fase 1: junção dos motores e primeira interface".

## Problemas encontrados e resolvidos
- `craft-pdf` não compilava: faltava repetir o `[patch]` do `hayro-syntax` e usar o `Cargo.lock` do EffectCraft.
- Placa de vídeo não era usada na exportação: faltava registrar o hardware (agora em `oz_motor::ligar_hardware`).
- Miniaturas invadiam a coluna dos nomes das trilhas: desenho limitado à área de clipes.

## Bugs abertos
Nenhum.

## Próximo passo
Ver `docs/estado.md`.

## Continuação: faixa de áudio e edição básica
- Timeline de motion ganhou a faixa de áudio (onda do som mixado, calculada numa thread).
- Edição básica na timeline principal (mover, aparar, navalha, apagar, desfazer, ímã) e arrastar keyframes no motion, gravando o `.ozmotion`.
- Testes de tela com mouse e teclado simulados (egui_kittest). 29 testes no total.
- Problema resolvido: `timeline.move` exige a trilha de destino mesmo sem trocar de trilha.
- Roteiro de teste manual: `docs/testes/roteiro-edicao-basica.md`.

## Continuação: painel de propriedades e exportação
- `oz_ponte::propriedades`: ler/escrever Posição, Escala, Rotação e Opacidade no tempo do vídeo, cronômetro, keyframe no cursor, suavização. 6 testes.
- Painel da direita editável no motion; escolher elemento pela lista ou pela timeline.
- Exportação em segundo plano com janela, progresso, cancelar e "Mostrar na pasta" (`exportar.rs`, testado exportando um trecho de verdade).
- 40 testes no total, 8 de tela. Roteiro manual ampliado para 21 passos.

## Continuação: projeto, texto, transformação, legendas e alças (dono fora, por celular)
- Projeto: tela de entrada, novo (16:9 / 9:16 / 1:1), abrir, salvar `.ozvideo`, motions na pasta do projeto. BUG-0001 encontrado por teste e corrigido.
- Texto do zero (tecla T) com entrada/saída animadas.
- Transformação dos clipes comuns no painel.
- Legendas automáticas: Whisper no PC (modelo baixado só com confirmação), palavra por palavra, estilo rápido. Testado com transcritor de teste; o modelo real ainda não foi baixado.
- Alças no visor para clipes.
- 71 testes. Roteiro manual com 43 passos.
