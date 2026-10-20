# Estado do projeto

> Atualizado em: 2026-10-20 · por: Claude Code (conversa sobre monetização)

## Onde estamos

Planejamento do **OZ Vídeo** concluído na primeira versão. Nenhum código escrito ainda.
Repositório privado criado e enviado: `https://github.com/ovaltz/oz`.

## Pronto

- Plano do OZ Vídeo (`docs/plano.md`), também como documento editável (link em `docs/referencias.md`).
- Protótipo visual da interface com 4 telas (link em `docs/referencias.md`).
- Decisões de produto registradas (`docs/decisoes.md`), incluindo a monetização (lançar só com packs gratuitos).
- Estrutura de documentação e regras (`AGENTS.md`).
- Código do FilmCraft e do EffectCraft analisado (resumo em `docs/plano.md`, seção Base técnica).
- Git iniciado e primeiro push feito.
- Ambiente do PC conferido: Rust 1.97, Visual Studio Build Tools 2026, Windows SDK 10.0.26100, GPU RTX 3060. Nada precisou ser instalado.
- FilmCraft e EffectCraft clonados em `Downloads\oz-studio\referencias\` e compilados (release, sem erros nem avisos): FilmCraft em 7 min, EffectCraft em 9 min 35 s.
- Teste sem interface (linha de comando), os dois funcionando:
  - EffectCraft renderizou a demo (10 s, 1080p, H.264) em 13,9 s.
  - FilmCraft exportou a demo (26,8 s, 1080p, H.264 + AAC) em 56 s, a 11,4 quadros/s, mais lento que o tempo real. Exportação por encoder de software; vale medir com o encoder da placa (NVENC) na Fase 1.

## Em andamento

Nada.

## Próximo passo

1. Com o dono na frente do PC: abrir as janelas do FilmCraft e do EffectCraft (`cargo run --release -p filmcraft` e `-p effectcraft -- --demo`) e confirmar que abrem.
2. Começar a **Fase 1**: o teste de junção entre timeline (FilmCraft) e motion (EffectCraft), que é o maior risco técnico. Na mesma fase, decidir o caminho de exportação (ver risco de patentes em `docs/plano.md`).

## Dúvidas abertas para o dono

- Nome e conteúdo da terceira suíte (OZ Aim, OZ Music, OZ Link) e onde entra o OZ Boost.
- Monetização depois do lançamento (OZ Suite Pro, packs pagos): ideias em `docs/decisoes.md`, nada decidido.
- Configuração mínima de PC.
- Atalho que abre a roda de ferramentas.
- Qual fonte larga a identidade OZ usa de fato (o protótipo usou Unbounded).
- Como o arquivo do corte chega do OZ Clips (abrir direto no OZ Vídeo?).
- Pasta local onde ficam os vídeos de teste.
