# Roteiro de teste manual — Fase 1 · painel

## Como abrir (no PC, uma vez)

1. Instale o Node.js 22 (nodejs.org, botão "LTS").
2. Abra o terminal na pasta `analytics/app` do repositório e rode `npm install` (só na primeira vez).
3. Rode `npm run dev` e abra http://localhost:3000 no navegador.

## O que conferir

| Passo | Resultado esperado |
| --- | --- |
| Abrir a página inicial | Frase "N clientes precisam de atenção", 3 cartões (clientes, dentro da meta, investido) e a lista de clientes. |
| Olhar a ordem da lista | Clínica Sorriso (fora da meta, laranja) em primeiro; quem está "Tudo certo" no fim. |
| Clicar em Loja Verão | Abre o painel: resumo no topo, número grande (ROAS) com "Dentro da meta", lucro, 3 números de apoio, gráfico por dia com a meta tracejada, "O que fazer agora" e ranking. |
| Passar o mouse no "?" ao lado de ROAS | Aparece a explicação em uma frase. |
| Clicar em Clínica Sorriso | Número principal é o custo por contato, com selo "Fora da meta"; o resumo começa com "Atenção". |
| Abrir no celular (ou estreitar a janela) | Tudo empilha em uma coluna, sem rolagem para o lado. |
| "← Clientes" | Volta para a lista. |

Os clientes são inventados (selo "Exemplo · dados inventados" no topo).
