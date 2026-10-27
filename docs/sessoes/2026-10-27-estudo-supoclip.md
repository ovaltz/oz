# 2026-10-27 — Estudo do SupoClip

**Onde:** Claude Code na nuvem, conversa com o dono.

## O que foi feito
- Agentes juntados ao ramo principal (pedido do dono).
- Pesquisa e leitura do código do SupoClip (concorrente de código aberto do OpusClip), porque o dono quer o OZ Studio misturando OZ Clips e OZ Vídeo.
- Estudo escrito em `docs/estudos/supoclip.md`: o caminho do vídeo longo até os cortes, como a IA escolhe e dá nota, acerto das bordas, enquadramento 9:16 (rosto, fundo desfocado, empilhado, quem fala), comparação com o OZ e 7 ideias.

- Agente `ux-ui` ganhou a linha estilo Apple (sofisticado, intuitivo, minimalista, limpo), pedida pelo dono; decisão em `docs/decisoes.md`.
- Ideia do dono de um app de cortes alimentado pelo relatório do OZ Live anotada em `docs/ideias/app-de-cortes.md` (em debate).
- Agente `designer` também na linha Apple; design do dia a dia passa a ser da IA (dono revisa e muda quando quiser). Regra no `AGENTS.md`.

## Por quê
Entender como um produto pronto resolve "achar os cortes" antes de desenhar isso no OZ.

## Cuidados
- Licença AGPL-3.0: só ideias, nenhum código copiado. O detector de rosto YuNet que ele usa é MIT (pode ser usado).
- Conflitos com decisões atuais (sem nota de viralidade; OZ Vídeo como editor livre) anotados como dúvida para o dono.

## Bugs
Nenhum.

## Próximo passo
Dono escolher quais ideias seguem. A mais simples e útil para já: trocar o detector de rosto pelo YuNet.
