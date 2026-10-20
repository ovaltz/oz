# 2026-10-20 (tarde e noite) — Do editor básico ao pacote para o After

**Onde:** Claude Code no PC do dono; dono fora, acompanhando pelo celular ("adiantar o máximo, mandando prints").

## O que foi feito (na ordem)
1. Projeto: tela de entrada, novo (16:9 / 9:16 / 1:1), abrir, salvar `.ozvideo`, recentes; motions na pasta do projeto.
2. Texto do zero (tecla T) com entrada e saída; entradas prontas (Subir, Escala, Deslizar, Aparecer).
3. Transformação dos clipes comuns no painel.
4. Legendas automáticas: Whisper no PC (modelo baixado só com confirmação), palavra por palavra, presets "Essenciais", trocar estilo depois.
5. Alças no visor (clipes e camadas do motion).
6. Som no play (testado na placa de verdade).
7. Análise de qualidade com correções.
8. Roda de ferramentas (Q provisório).
9. Formato duplo (9:16 / 1:1 com o mesmo conteúdo, janela, avisos).
10. Pacote para o After Effects (.jsx + relatório).

## Bugs
- BUG-0001 a BUG-0004, todos encontrados por teste ou por print e corrigidos (ver `docs/bugs/`).

## Pendências que dependem do dono
- Autorizar o download do modelo Whisper (Equilibrado, 291 MB, Hugging Face/OpenAI) para testar legendas de verdade.
- Crop automático seguindo o rosto: precisa de modelo de rastreamento (download a autorizar).
- Atalho da roda (hoje Q) e posições.
- Rodar o roteiro `docs/testes/roteiro-edicao-basica.md`.

## Números
110 testes automáticos (18 de tela com mouse/teclado simulados, 1 manual na placa de som).
