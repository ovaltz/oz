# 2026-10-23 — OZ Design: pedidos do dono depois do primeiro teste

O dono abriu o instalador 0.1.0 e pediu uma rodada de ajustes na aba Vetor. Tudo feito, com
teste automático e passo no roteiro manual (`docs/testes/roteiro-design-fase-1.md`, passos 40–46).

## O que foi feito

- **Abrir arquivos de fora:** `.ai`, SVG, PDF e EPS abrem editáveis (Ctrl+O e arrastar).
- **Texto:** Ctrl+A escolhe todo o texto em edição; copiar, recortar e colar; dois cliques na
  bolinha ao lado da caixa trocam texto de linha ↔ caixa de texto (como no Illustrator).
- **Cantos das formas:** seção Cantos (raio; Redondo, Invertido, Chanfrado) e as bolinhas dentro
  dos cantos no visor.
- **Editor de cor:** clicar na amostra de Preenchimento/Contorno abre seletor próprio, HEX,
  RGB e CMYK. CMYK fica guardado como tinta de verdade.
- **Novo documento:** formatos de tela (px) e de gráfica (mm); RGB ou CMYK; sangria (linha
  vermelha; entra no PDF com marcas de corte); margens (guias da prancheta). O topo mostra RGB/CMYK.
- **Respiro:** janela Exportar refeita (formatos em cartões), painéis com linha fina entre seções,
  margens maiores e itens mais altos.
- **Painéis móveis:** mesmo sistema do OZ Vídeo (`egui_dock`): arrastar, juntar em abas,
  redimensionar, layout salvo, restaurar padrão.
- Instalador 0.2.0 gerado para o dono testar (publicação no OZ Suite é feita por ele).

## Decisões

Registradas em `docs/decisoes.md` (23/10, "pedidos do dono depois do primeiro teste").

## Bugs

Nenhum novo. Nos testes de tela, o painel de propriedades ficou mais comprido e alguns botões
saíram da área visível; o helper `apertar` rola até o botão e espera a rolagem animada terminar.

## Testes

55 testes no app (`cargo test -p oz-design`), 3 no núcleo.
