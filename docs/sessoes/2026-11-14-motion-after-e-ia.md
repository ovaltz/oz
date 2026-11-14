# 2026-11-14 — Motion na lógica do After Effects e "Criar com IA"

**Onde:** Claude Code no PC do dono.

## O que foi feito
- `oz-ponte/src/efeitos.rs`: catálogo em português, adicionar/remover/ligar/reordenar/duplicar/restaurar efeito, ler/escrever/animar qualquer parâmetro no tempo do vídeo.
- `oz-ponte/src/camadas.rs`: modo de mesclagem, pai, recorte por outra camada, chaves, sólido, camada de ajuste, nulo, duplicar, configurações do motion.
- `oz-ponte/src/roteiro_motion.rs`: formato, instruções e aplicação do roteiro de motion da IA.
- `oz-video/src/app/painel_motion.rs`: painéis Elementos · Efeitos e Propriedades · Efeitos · Camada, menu "+ Novo elemento", janela "Criar com IA".
- Roteiro manual: `docs/testes/roteiro-motion-after.md`. Decisões em `docs/decisoes.md`.

## Por quê
O dono pediu para adiantar ao máximo a base "After Effects + IA": o motor já tinha tudo isso; faltava a interface.

## Bugs
- Achado no teste visual, corrigido com teste: elemento com pai saía da tela (a posição é no espaço do pai). `camadas::escrever` agora refaz posição, rotação e escala ao trocar de pai (`trocar_de_pai_mantem_o_elemento_no_lugar`).

## Próximo passo
Dono seguir o roteiro e dizer o que mudar nos painéis. Depois: máscaras, editor de curvas, aparar camadas na timeline do motion. Testar "Criar com IA" com o Claude de verdade.
